//! Each resolved patch shares one gain across all of its voices, including future starts.
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Default)]
pub struct PatchFaders(Mutex<HashMap<Uuid, Arc<PatchFader>>>);

/// Per-patch mute/solo state (QLab's output mute & solo buttons). Muted
/// patches render silence; while any patch is soloed, only soloed patches
/// sound. Shared process-wide so the RT mix callback can read it lock-free.
pub struct PatchMuteSolo {
    pub muted: AtomicBool,
    pub soloed: AtomicBool,
}

static MUTE_SOLO: Mutex<Option<HashMap<Uuid, Arc<PatchMuteSolo>>>> = Mutex::new(None);
static SOLO_COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

pub fn set_mute_solo(id: Uuid, muted: bool, soloed: bool) {
    let mut guard = MUTE_SOLO.lock().unwrap_or_else(|e| e.into_inner());
    let map = guard.get_or_insert_with(HashMap::new);
    let entry = map.entry(id).or_insert_with(|| Arc::new(PatchMuteSolo {
        muted: AtomicBool::new(false),
        soloed: AtomicBool::new(false),
    }));
    if entry.soloed.swap(soloed, Ordering::SeqCst) != soloed {
        if soloed {
            SOLO_COUNT.fetch_add(1, Ordering::SeqCst);
        } else {
            SOLO_COUNT.fetch_sub(1, Ordering::SeqCst);
        }
    }
    entry.muted.store(muted, Ordering::SeqCst);
}

/// Pure mute/solo gain rule, kept separate from the globals so tests don't
/// touch process-wide state.
fn mute_solo_rule(muted: bool, soloed: bool, solo_count: usize) -> f32 {
    if muted {
        0.0
    } else if solo_count > 0 && !soloed {
        0.0
    } else {
        1.0
    }
}

/// Gain factor for one patch under the current mute/solo state.
pub fn mute_solo_factor(id: Option<Uuid>) -> f32 {
    let Some(id) = id else { return 1.0 };
    let guard = MUTE_SOLO.lock().unwrap_or_else(|e| e.into_inner());
    let Some(entry) = guard.as_ref().and_then(|m| m.get(&id)) else { return 1.0 };
    mute_solo_rule(
        entry.muted.load(Ordering::Relaxed),
        entry.soloed.load(Ordering::Relaxed),
        SOLO_COUNT.load(Ordering::Relaxed),
    )
}

impl PatchFaders {
    pub fn resolve(&self, id: Uuid, saved_gain: f32) -> Arc<PatchFader> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entry(id)
            .or_insert_with(|| {
                Arc::new(PatchFader {
                    value: AtomicU32::new(saved_gain.to_bits()),
                    retired: AtomicBool::new(false),
                    owner: Mutex::new(None),
                })
            })
            .clone()
    }

    pub fn remove(&self, id: Uuid) {
        if let Some(fader) = self.0.lock().unwrap_or_else(|e| e.into_inner()).remove(&id) {
            fader.release();
        }
    }

    /// Existing tails keep their last level. The next start resolves the saved mixer baseline.
    pub fn clear(&self) {
        for (_, fader) in self.0.lock().unwrap_or_else(|e| e.into_inner()).drain() {
            fader.release();
        }
    }
}

#[derive(Debug)]
pub struct PatchFader {
    value: AtomicU32,
    retired: AtomicBool,
    owner: Mutex<Option<Uuid>>,
}

impl PatchFader {
    /// The only operation used by the real-time audio callback.
    pub fn gain(&self) -> f32 {
        f32::from_bits(self.value.load(Ordering::Relaxed))
    }

    fn release(&self) {
        let mut owner = self.owner.lock().unwrap_or_else(|e| e.into_inner());
        self.retired.store(true, Ordering::Relaxed);
        *owner = None;
    }

    pub fn manual(&self, gain: f32) {
        let mut owner = self.owner.lock().unwrap_or_else(|e| e.into_inner());
        *owner = None;
        self.value.store(gain.to_bits(), Ordering::Relaxed);
    }

    pub fn begin(self: &Arc<Self>, target: f32) -> Option<PatchFade> {
        let token = Uuid::new_v4();
        let mut owner = self.owner.lock().unwrap_or_else(|e| e.into_inner());
        if self.retired.load(Ordering::Relaxed) {
            return None;
        }
        let start = self.gain();
        *owner = Some(token);
        Some(PatchFade {
            fader: Arc::clone(self),
            token,
            start,
            target,
        })
    }
}

#[derive(Clone, Debug)]
pub struct PatchFade {
    fader: Arc<PatchFader>,
    token: Uuid,
    start: f32,
    target: f32,
}

impl PatchFade {
    pub fn update(&self, rising: f32, falling: f32) {
        let owner = self.fader.owner.lock().unwrap_or_else(|e| e.into_inner());
        if *owner == Some(self.token) {
            let t = if self.target >= self.start {
                rising
            } else {
                falling
            };
            let gain = self.start + (self.target - self.start) * t;
            self.fader.value.store(gain.to_bits(), Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latest_action_owns_the_patch_and_retiring_preserves_old_audio_levels() {
        let faders = PatchFaders::default();
        let id = Uuid::new_v4();
        let earlier_voice = faders.resolve(id, 1.0);
        let down = earlier_voice.begin(0.0).unwrap();
        down.update(0.25, 0.5);
        let later_voice = faders.resolve(id, 1.0);
        assert_eq!(later_voice.gain(), 0.5);
        let up = later_voice.begin(1.0).unwrap();
        down.update(1.0, 1.0);
        up.update(0.5, 0.25);
        assert_eq!(earlier_voice.gain(), 0.75);
        earlier_voice.manual(0.125);
        up.update(1.0, 1.0);
        assert_eq!(later_voice.gain(), 0.125);
        faders.clear();
        assert!(earlier_voice.begin(1.0).is_none());
        assert_eq!(faders.resolve(id, 1.0).gain(), 1.0);
        assert_eq!(earlier_voice.gain(), 0.125);
    }

    #[test]
    fn mute_silences_only_the_muted_patch_and_solo_limits_to_soloed() {
        // Exercises the pure rule directly; the process-global MUTE_SOLO map
        // must stay untouched so parallel tests keep their patches audible.
        assert_eq!(mute_solo_rule(true, false, 0), 0.0);
        assert_eq!(mute_solo_rule(false, false, 0), 1.0);
        assert_eq!(mute_solo_factor(None), 1.0);

        assert_eq!(mute_solo_rule(true, false, 1), 0.0, "muted stays silent under solo");
        assert_eq!(mute_solo_rule(false, false, 1), 0.0, "non-soloed silenced while a solo is active");
        assert_eq!(mute_solo_rule(false, true, 1), 1.0);

        assert_eq!(mute_solo_rule(false, false, 0), 1.0, "clearing the solo restores the others");
        assert_eq!(mute_solo_rule(true, true, 1), 0.0, "mute wins over solo");
    }
}
