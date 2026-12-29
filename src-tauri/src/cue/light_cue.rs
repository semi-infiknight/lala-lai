//! [`LightCue`] — fades patched DMX fixtures to a target look.
//!
//! A Light Cue stores only the parameters it *changes* (a list of
//! [`ParamTarget`]); every other channel keeps its current value (tracking),
//! and the latest fade on a channel wins (LTP).  This mirrors a lighting
//! console / QLab and is enforced by the [`DmxEngine`](crate::engine::DmxEngine).
//!
//! At GO the cue resolves each target's `(universe, channel, width)` from the
//! workspace fixture patch and submits a timed fade to the engine.  The fade
//! itself runs on the engine's ~40 Hz thread; the cue stays
//! [`Running`](CueState::Running) for the fade duration so it shows a progress
//! bar and drives Auto-Continue / Auto-Follow, then the event loop completes it.

use std::time::{Duration, Instant};

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::engine::dmx_engine::{ChaseDirection, DmxChannelLevel, EffectKind, EffectSpec};
use crate::engine::fixture::{FixtureColorModel, ParamKind};
use crate::engine::ring_command::FadeCurve as EngineFadeCurve;

use super::{
    context::{CueContext, CueEvent},
    traits::{Cue, CueFactory},
    types::{ContinueMode, CueColor, CueId, CueState, CueType, FadeCurve, FadeSpec},
};

/// One thing a Light Cue drives to a target value.
///
/// Either a specific parameter of one fixture, or — by *kind* — every matching
/// parameter of every member of a group (so one colour control fans out to a
/// whole wash).  IDs are stored as strings so a half-configured row never
/// poisons deserialisation of the whole list, and are parsed at GO time.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ParamTarget {
    /// One parameter (`parameters[param_index]`) of one fixture.
    Fixture {
        fixture_id: String,
        param_index: usize,
        value: f64,
    },
    /// Every parameter of `param_kind` on every member of a group.
    Group {
        group_id: String,
        param_kind: ParamKind,
        value: f64,
    },
    /// A full native color mix for a compatible group. An unapplied editor
    /// has no levels and submits no physical targets.
    GroupColor {
        group_id: String,
        model: FixtureColorModel,
        levels: Option<[f64; 3]>,
    },
}

/// The animated effect a Light Cue can run instead of a plain fade
/// (QLab's Light cue effects: strobe / pulse / chase / random).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LightEffectKind {
    Strobe,
    Pulse { min: f64, max: f64 },
    /// Chase across the cue's resolved target channels, one per step.
    Chase { direction: ChaseDirection },
    Random { min: f64, max: f64 },
}

/// Effect parameters stored on the cue. Channels are resolved from
/// `targets` at GO time, so the effect follows the patch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LightEffect {
    #[serde(flatten)]
    pub kind: LightEffectKind,
    /// Effect periods per second.
    pub rate_hz: f64,
    /// `None` = the effect runs until the cue is stopped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
}

/// Build the engine effect for a GO: the cue's resolved target channels
/// become the effect's owned channels; a chase gets one step per channel
/// (that channel at its target level, all others at zero).
fn build_effect_spec(effect: &LightEffect, targets: &[DmxChannelLevel]) -> EffectSpec {
    let channels: Vec<_> = targets.iter().map(|(address, _)| *address).collect();
    let kind = match &effect.kind {
        LightEffectKind::Strobe => EffectKind::Strobe,
        LightEffectKind::Pulse { min, max } => EffectKind::Pulse { min: *min, max: *max },
        LightEffectKind::Random { min, max } => EffectKind::Random { min: *min, max: *max },
        LightEffectKind::Chase { direction } => {
            let steps = targets
                .iter()
                .enumerate()
                .map(|(i, (_, value))| {
                    targets
                        .iter()
                        .enumerate()
                        .map(|(j, (address, _))| (*address, if i == j { *value } else { 0.0 }))
                        .collect()
                })
                .collect();
            EffectKind::Chase { steps, direction: *direction }
        }
    };
    EffectSpec {
        id: Uuid::new_v4(),
        kind,
        channels,
        rate_hz: effect.rate_hz.max(0.01),
        duration: effect.duration_ms.map(Duration::from_millis),
    }
}

/// A cue that fades fixtures to a target look on GO.
pub struct LightCue {
    id: CueId,
    name: String,
    number: Option<String>,
    notes: String,
    color: CueColor,
    state: CueState,
    auto_continue_fired: bool,
    continue_mode: ContinueMode,
    pre_wait: Duration,
    post_wait: Duration,
    is_disabled: bool,
    started_at: Option<Instant>,
    /// The fixture parameter targets to drive on GO.
    pub targets: Vec<ParamTarget>,
    /// Original QLab data available for offline remapping in the inspector.
    qlab_light_source: Option<Value>,
    /// Fade time + curve applied to every target.
    pub fade: FadeSpec,
    /// Optional animated effect run instead of the plain fade on GO.
    pub effect: Option<LightEffect>,
    /// Engine effect id while the cue is running an effect (not serialised).
    active_effect_id: Option<Uuid>,
}

impl LightCue {
    /// Create a new Light cue with a fresh UUID, no targets, and a 3 s fade.
    pub fn new() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: String::from("Light"),
            number: None,
            notes: String::new(),
            color: CueColor::Yellow,
            state: CueState::Standby,
            auto_continue_fired: false,
            continue_mode: ContinueMode::DoNotContinue,
            pre_wait: Duration::ZERO,
            post_wait: Duration::ZERO,
            is_disabled: false,
            started_at: None,
            targets: Vec::new(),
            qlab_light_source: None,
            fade: FadeSpec::new(3000),
            effect: None,
            active_effect_id: None,
        }
    }

    /// Convert a [`FadeCurve`] from the cue layer to the engine layer.
    fn engine_curve(c: FadeCurve) -> EngineFadeCurve {
        match c {
            FadeCurve::Linear => EngineFadeCurve::Linear,
            FadeCurve::SCurve => EngineFadeCurve::SCurve,
            FadeCurve::Exponential => EngineFadeCurve::Exponential,
        }
    }

    /// Resolve every target to physical `(channel, level)` writes.
    fn resolve_targets(&self, context: &CueContext) -> Result<Vec<DmxChannelLevel>> {
        let mut channels = Vec::with_capacity(self.targets.len());
        for target in &self.targets {
            match target {
                ParamTarget::Fixture { fixture_id, param_index, value } => {
                    // An empty / unparseable id is an unconfigured row — skip
                    // silently; only warn when a real id no longer resolves.
                    let Ok(id) = fixture_id.parse::<Uuid>() else { continue };
                    let Some(fixture) = context.resolve_fixture(id) else {
                        log::warn!("LightCue {}: fixture {fixture_id} not patched", self.id);
                        continue;
                    };
                    if let Some(address) = fixture.resolve_channel(*param_index) {
                        channels.push((address, *value));
                    }
                }
                ParamTarget::Group { group_id, param_kind, value } => {
                    let Ok(id) = group_id.parse::<Uuid>() else { continue };
                    let Some(group) = context.resolve_group(id) else {
                        log::warn!("LightCue {}: group {group_id} not found", self.id);
                        continue;
                    };
                    for member_id in &group.fixture_ids {
                        let Some(fixture) = context.resolve_fixture(*member_id) else { continue };
                        for (i, p) in fixture.fixture_type.parameters.iter().enumerate() {
                            if p.kind == *param_kind {
                                if let Some(address) = fixture.resolve_channel(i) {
                                    channels.push((address, *value));
                                }
                            }
                        }
                    }
                }
                ParamTarget::GroupColor { group_id, model, levels: Some(levels) } => {
                    let id = group_id.parse::<Uuid>().map_err(|_| anyhow!("Invalid color group ID"))?;
                    let group = context.resolve_group(id)
                        .ok_or_else(|| anyhow!("The color fixture group is no longer in the patch"))?;
                    if levels.iter().any(|value| !(0.0..=1.0).contains(value)) {
                        return Err(anyhow!("{} color levels are outside the normalized range", group.label));
                    }
                    let mapped = group.color_channels(&context.fixtures, *model)
                        .map_err(|error| anyhow!("{}: {error}", group.label))?;
                    for member in mapped {
                        channels.extend(member.channels.into_iter().zip(*levels));
                    }
                }
                ParamTarget::GroupColor { levels: None, .. } => {}
            }
        }
        Ok(channels)
    }

    /// Submit the complete look before the DMX engine can publish a frame.
    fn submit_targets(&self, context: &CueContext) -> Result<()> {
        let dur = self.fade.duration();
        let curve = Self::engine_curve(self.fade.curve);
        let channels = self.resolve_targets(context)?;
        if !channels.is_empty() {
            context.dmx_engine.submit_fade_batch(channels, dur, curve)?;
        }
        Ok(())
    }

    /// Stop the engine effect this cue started, if any (leaves the last
    /// written levels in place — tracking).
    fn stop_active_effect(&mut self, context: &CueContext) {
        if let Some(id) = self.active_effect_id.take() {
            context.dmx_engine.stop_effect(id);
        }
    }
}

impl Default for LightCue {
    fn default() -> Self {
        Self::new()
    }
}

impl Cue for LightCue {
    inherit_playback_fields!(state, auto_continue_fired, started_at);

    fn id(&self) -> CueId { self.id }
    fn cue_type(&self) -> CueType { CueType::Light }
    fn name(&self) -> &str { &self.name }
    fn set_name(&mut self, name: String) { self.name = name; }
    fn number(&self) -> Option<&str> { self.number.as_deref() }
    fn set_number(&mut self, number: Option<String>) { self.number = number; }
    fn notes(&self) -> &str { &self.notes }
    fn set_notes(&mut self, notes: String) { self.notes = notes; }
    fn color(&self) -> CueColor { self.color }
    fn set_color(&mut self, color: CueColor) { self.color = color; }
    fn is_disabled(&self) -> bool { self.is_disabled }
    fn set_disabled(&mut self, d: bool) { self.is_disabled = d; }
    fn state(&self) -> CueState { self.state }

    fn load(&mut self, _context: &CueContext) -> Result<()> { Ok(()) }

    fn go(&mut self, context: &CueContext) -> Result<()> {
        if let Some(effect) = &self.effect {
            // An effect drives the resolved channels itself; no plain fade.
            let targets = self.resolve_targets(context)?;
            let spec = build_effect_spec(effect, &targets);
            let id = spec.id;
            context.dmx_engine.start_effect(spec);
            self.active_effect_id = Some(id);
        } else {
            self.submit_targets(context)?;
        }
        self.auto_continue_fired = false;
        self.state = CueState::Running;
        self.started_at = Some(Instant::now());
        context.announce_action_started(self.id);
        Ok(())
    }

    fn stop(&mut self, context: &CueContext) -> Result<()> {
        // Stopping a Light Cue stops a running effect but leaves the lights
        // where they are (tracking) — the cue just releases to Standby.
        self.stop_active_effect(context);
        self.auto_continue_fired = false;
        self.state = CueState::Standby;
        self.started_at = None;
        context.emit(CueEvent::Stopped { cue_id: self.id });
        Ok(())
    }

    // A DMX fade runs on the engine clock and cannot be paused mid-flight, so
    // pause / resume are no-ops: the cue keeps running and the fade completes.
    fn pause(&mut self, _context: &CueContext) -> Result<()> { Ok(()) }
    fn resume(&mut self, _context: &CueContext) -> Result<()> { Ok(()) }

    fn hard_stop(&mut self, context: &CueContext) -> Result<()> {
        self.stop(context)
    }

    fn reset(&mut self) -> Result<()> {
        // Reset needs the context to stop the engine effect; the trait's
        // reset has none, so the event loop calls stop() first when running.
        self.active_effect_id = None;
        self.auto_continue_fired = false;
        self.state = CueState::Standby;
        self.started_at = None;
        Ok(())
    }

    fn pre_wait(&self) -> Duration { self.pre_wait }
    fn set_pre_wait(&mut self, d: Duration) { self.pre_wait = d; }
    fn post_wait(&self) -> Duration { self.post_wait }
    fn set_post_wait(&mut self, d: Duration) { self.post_wait = d; }

    /// The action duration — used by the event loop for completion detection.
    /// An effect with its own duration overrides the fade time; an effect
    /// without one runs until the cue is stopped (`None`).
    fn duration(&self) -> Option<Duration> {
        match &self.effect {
            Some(effect) => match effect.duration_ms {
                Some(ms) => Some(Duration::from_millis(ms).max(self.fade.duration())),
                None => None,
            },
            None => Some(self.fade.duration()),
        }
    }

    fn elapsed(&self) -> Duration {
        match self.state {
            CueState::Running => self.started_at.map(|t| t.elapsed()).unwrap_or(Duration::ZERO),
            _ => Duration::ZERO,
        }
    }

    fn action_elapsed(&self) -> Duration {
        self.elapsed()
    }

    fn continue_mode(&self) -> ContinueMode { self.continue_mode }
    fn set_continue_mode(&mut self, mode: ContinueMode) { self.continue_mode = mode; }

    fn is_auto_continue_fired(&self) -> bool { self.auto_continue_fired }
    fn mark_auto_continue_fired(&mut self) { self.auto_continue_fired = true; }
    fn clear_auto_continue_fired(&mut self) { self.auto_continue_fired = false; }

    fn validate_programming(
        &self,
        ctx: &crate::cue::validation::ValidationContext,
    ) -> Vec<crate::cue::validation::CueIssue> {
        use crate::cue::validation::CueIssue;
        let mut issues = Vec::new();
        if self.targets.iter().all(|target| matches!(target, ParamTarget::GroupColor { levels: None, .. })) {
            issues.push(CueIssue::warning("No light target"));
            if self.effect.is_some() {
                issues.push(CueIssue::warning("Effect has no target channels to drive"));
            }
        }
        for target in &self.targets {
            match target {
                ParamTarget::Fixture { fixture_id, .. } => match fixture_id.parse::<Uuid>() {
                    Ok(id) if !ctx.fixture_ids.contains(&id) => {
                        issues.push(CueIssue::warning("Target fixture not patched"));
                    }
                    Err(_) => issues.push(CueIssue::warning("Target fixture not configured")),
                    _ => {}
                },
                ParamTarget::Group { group_id, .. } | ParamTarget::GroupColor { group_id, .. } => match group_id.parse::<Uuid>() {
                    Ok(id) if !ctx.fixture_group_ids.contains(&id) => {
                        issues.push(CueIssue::warning("Fixture group not found"));
                    }
                    Err(_) => issues.push(CueIssue::warning("Target group not configured")),
                    _ => {}
                },
            }
        }
        issues
    }

    fn serialize(&self) -> Value {
        json!({
            "type": "light",
            "cue_type": "light",
            "id": self.id,
            "number": self.number,
            "name": self.name,
            "notes": self.notes,
            "color": self.color,
            "pre_wait_ms": self.pre_wait.as_millis() as u64,
            "post_wait_ms": self.post_wait.as_millis() as u64,
            "continue_mode": self.continue_mode,
            "targets": self.targets,
            "qlab_light_source": self.qlab_light_source,
            "fade": self.fade,
            "effect": self.effect,
            "is_disabled": self.is_disabled,
        })
    }
}

// ---------------------------------------------------------------------------
// Factory
// ---------------------------------------------------------------------------

/// Deserialise one target, upgrading the pre-group flat form
/// `{ fixture_id, param_index, value }` (no `kind`) to a `Fixture` target.
fn deserialize_target(v: &Value) -> Option<ParamTarget> {
    if v.get("kind").is_some() {
        return serde_json::from_value::<ParamTarget>(v.clone()).ok();
    }
    let fixture_id = v.get("fixture_id")?.as_str()?.to_string();
    let param_index = v.get("param_index")?.as_u64()? as usize;
    let value = v.get("value").and_then(|x| x.as_f64()).unwrap_or(0.0);
    Some(ParamTarget::Fixture { fixture_id, param_index, value })
}

/// Factory for [`LightCue`].
pub struct LightCueFactory;

impl CueFactory for LightCueFactory {
    fn create(&self) -> Box<dyn Cue> {
        Box::new(LightCue::new())
    }

    fn from_json(&self, value: Value) -> anyhow::Result<Box<dyn Cue>> {
        let mut cue = LightCue::new();
        cue.qlab_light_source = value.get("qlab_light_source").filter(|v| v.is_object()).cloned();

        if let Some(s) = value.get("id").and_then(|v| v.as_str()) {
            cue.id = s.parse().unwrap_or_else(|_| Uuid::new_v4());
        }
        if let Some(s) = value.get("name").and_then(|v| v.as_str()) {
            cue.name = s.to_string();
        }
        if let Some(s) = value.get("number").and_then(|v| v.as_str()) {
            cue.number = Some(s.to_string());
        }
        if let Some(s) = value.get("notes").and_then(|v| v.as_str()) {
            cue.notes = s.to_string();
        }
        if let Some(ms) = value.get("pre_wait_ms").and_then(|v| v.as_u64()) {
            cue.pre_wait = Duration::from_millis(ms);
        }
        if let Some(ms) = value.get("post_wait_ms").and_then(|v| v.as_u64()) {
            cue.post_wait = Duration::from_millis(ms);
        }
        if let Some(cm) = value.get("continue_mode") {
            if let Ok(mode) = serde_json::from_value(cm.clone()) {
                cue.continue_mode = mode;
            }
        }
        if let Some(col) = value.get("color") {
            if let Ok(color) = serde_json::from_value(col.clone()) {
                cue.color = color;
            }
        }
        if let Some(serde_json::Value::Array(arr)) = value.get("targets") {
            for item in arr {
                match deserialize_target(item) {
                    Some(t) => cue.targets.push(t),
                    None => log::warn!("LightCue: skipping invalid target in JSON"),
                }
            }
        }
        if let Some(fade) = value.get("fade") {
            if let Ok(spec) = serde_json::from_value::<FadeSpec>(fade.clone()) {
                cue.fade = spec;
            }
        }
        if let Some(effect) = value.get("effect") {
            if effect.is_null() {
                cue.effect = None;
            } else if let Ok(spec) = serde_json::from_value::<LightEffect>(effect.clone()) {
                cue.effect = Some(spec);
            }
        }
        if let Some(b) = value.get("is_disabled").and_then(|v| v.as_bool()) {
            cue.is_disabled = b;
        }

        Ok(Box::new(cue))
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_cue_serialize_roundtrip() {
        let mut cue = LightCue::new();
        cue.set_name("Look 1".to_string());
        cue.set_number(Some("10".to_string()));
        cue.fade = FadeSpec { duration_ms: 1500, curve: FadeCurve::Exponential };
        cue.targets.push(ParamTarget::Fixture {
            fixture_id: Uuid::nil().to_string(),
            param_index: 2,
            value: 0.75,
        });

        let json = cue.serialize();
        let back = LightCueFactory.from_json(json).unwrap();

        assert_eq!(back.name(), "Look 1");
        assert_eq!(back.number(), Some("10"));
        assert_eq!(back.cue_type(), CueType::Light);
        assert_eq!(back.duration(), Some(Duration::from_millis(1500)));

        let reserialized = back.serialize();
        let targets = reserialized.get("targets").and_then(|v| v.as_array()).unwrap();
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0]["kind"], "fixture");
        assert_eq!(targets[0]["param_index"], 2);
    }

    #[test]
    fn duration_tracks_fade_time() {
        let mut cue = LightCue::new();
        cue.fade = FadeSpec::new(0);
        assert_eq!(cue.duration(), Some(Duration::ZERO));
    }

    #[test]
    fn unconfigured_target_survives_roundtrip() {
        // A target whose fixture has not been picked yet (empty id) must not
        // poison deserialisation of the whole list (regression).
        let mut cue = LightCue::new();
        cue.targets.push(ParamTarget::Fixture { fixture_id: String::new(), param_index: 0, value: 1.0 });
        cue.targets.push(ParamTarget::Fixture {
            fixture_id: Uuid::new_v4().to_string(),
            param_index: 1,
            value: 0.5,
        });

        let back = LightCueFactory.from_json(cue.serialize()).unwrap();
        let targets = back.serialize();
        let arr = targets.get("targets").and_then(|v| v.as_array()).unwrap();
        assert_eq!(arr.len(), 2, "both targets must survive, including the empty one");
    }

    #[test]
    fn group_target_roundtrip() {
        let mut cue = LightCue::new();
        cue.targets.push(ParamTarget::Group {
            group_id: Uuid::new_v4().to_string(),
            param_kind: ParamKind::Red,
            value: 0.8,
        });
        let back = LightCueFactory.from_json(cue.serialize()).unwrap();
        let arr = back.serialize();
        let targets = arr.get("targets").and_then(|v| v.as_array()).unwrap();
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0]["kind"], "group");
        assert_eq!(targets[0]["param_kind"], "red");
        assert_eq!(targets[0]["value"], 0.8);
    }

    #[test]
    fn effect_serializes_and_roundtrips() {
        let mut cue = LightCue::new();
        cue.effect = Some(LightEffect {
            kind: LightEffectKind::Chase { direction: ChaseDirection::Bounce },
            rate_hz: 4.0,
            duration_ms: Some(8000),
        });
        let back = LightCueFactory.from_json(cue.serialize()).unwrap();
        let json = back.serialize();
        let effect = &json["effect"];
        assert_eq!(effect["kind"], "chase");
        assert_eq!(effect["direction"], "bounce");
        assert_eq!(effect["rate_hz"], 4.0);
        assert_eq!(effect["duration_ms"], 8000);

        // null clears the effect
        let mut cleared = LightCueFactory.from_json(json!({
            "type": "light", "effect": serde_json::Value::Null,
        })).unwrap();
        assert!(cleared.serialize()["effect"].is_null());
        cleared.set_name("x".into());
    }

    #[test]
    fn effect_duration_drives_cue_completion() {
        let mut cue = LightCue::new();
        cue.fade = FadeSpec::new(1000);
        assert_eq!(cue.duration(), Some(Duration::from_millis(1000)));
        cue.effect = Some(LightEffect {
            kind: LightEffectKind::Strobe,
            rate_hz: 2.0,
            duration_ms: Some(5000),
        });
        assert_eq!(cue.duration(), Some(Duration::from_millis(5000)));
        cue.effect.as_mut().unwrap().duration_ms = None;
        assert_eq!(cue.duration(), None, "run-until-stopped effect never auto-completes");
    }

    #[test]
    fn chase_builds_one_step_per_target_channel() {
        let targets: Vec<DmxChannelLevel> = (0..3)
            .map(|i| {
                (
                    crate::engine::dmx_engine::PatchedChannel::adjacent(1, i, crate::engine::dmx_engine::ChannelWidth::Bit8),
                    0.5 + 0.1 * i as f64,
                )
            })
            .collect();
        let effect = LightEffect {
            kind: LightEffectKind::Chase { direction: ChaseDirection::Forward },
            rate_hz: 2.0,
            duration_ms: None,
        };
        let spec = build_effect_spec(&effect, &targets);
        assert_eq!(spec.channels.len(), 3);
        assert_eq!(spec.rate_hz, 2.0);
        assert_eq!(spec.duration, None);
        let EffectKind::Chase { steps, direction } = spec.kind else { panic!("chase") };
        assert_eq!(direction, ChaseDirection::Forward);
        assert_eq!(steps.len(), 3);
        for (i, step) in steps.iter().enumerate() {
            assert_eq!(step.len(), 3, "each step assigns every channel");
            for (j, &(address, level)) in step.iter().enumerate() {
                assert_eq!(address.channel, j as u16);
                if i == j {
                    assert!((level - targets[i].1).abs() < 1e-9, "lit step keeps the target level");
                } else {
                    assert_eq!(level, 0.0, "other channels dark in step {i}");
                }
            }
        }
    }

    #[test]
    fn legacy_flat_target_upgrades_to_fixture() {
        // A pre-group cue (flat target, no "kind") must still load.
        let json = json!({
            "type": "light",
            "id": Uuid::new_v4().to_string(),
            "name": "Old",
            "fade": { "duration_ms": 1000, "curve": "s_curve" },
            "targets": [ { "fixture_id": Uuid::nil().to_string(), "param_index": 1, "value": 0.5 } ],
        });
        let back = LightCueFactory.from_json(json).unwrap();
        let targets = back.serialize();
        let arr = targets.get("targets").and_then(|v| v.as_array()).unwrap();
        assert_eq!(arr.len(), 1);
        assert_eq!(arr[0]["kind"], "fixture");
        assert_eq!(arr[0]["param_index"], 1);
    }
}
