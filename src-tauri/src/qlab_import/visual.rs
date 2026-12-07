//! Transfer the visual settings both desktops can represent directly.
use serde_json::{json, Map, Value};

use super::archive::checkbox;
use super::outputs::VideoOutputs;

pub fn apply(cue: &Value, fields: &mut Map<String, Value>, outputs: &VideoOutputs) {
    fields.insert("output_id".into(), json!(outputs.output_of(cue)));
    let kind = fields.get("cue_type").and_then(Value::as_str).unwrap_or("");
    let opacity = cue.get("opacity").and_then(Value::as_f64).unwrap_or(1.0);
    let layer = cue.get("layer").and_then(Value::as_f64);
    let mut review = Vec::new();

    if let Some(stage) = outputs.review(cue) {
        review.push(stage.to_owned());
    }
    // QLab's ordered effect chain. Color Controls entries migrate onto the
    // native layer color controls (last entry wins per parameter, matching the
    // single-effect paste); every other effect type stays a review note.
    let mut color_controls: Option<Map<String, Value>> = None;
    let mut other_effects: Vec<String> = Vec::new();
    if let Some(entries) = cue.pointer("/videoEffects/effectEntries").and_then(Value::as_array) {
        for entry in entries {
            let kind = entry.get("type").and_then(Value::as_str).unwrap_or("").to_owned();
            let params = entry.get("parameters").and_then(Value::as_object);
            if kind.eq_ignore_ascii_case("colorcontrols")
                || params.is_some_and(|p| p.contains_key("inputBrightness") || p.contains_key("inputSaturation"))
            {
                let merged = color_controls.get_or_insert_with(Map::new);
                if let Some(params) = params {
                    for (key, value) in params {
                        merged.insert(key.clone(), value.clone());
                    }
                }
            } else if !kind.is_empty() {
                other_effects.push(kind);
            } else {
                other_effects.push("unnamed effect".to_owned());
            }
        }
    } else if cue.get("doEffect").and_then(Value::as_bool) == Some(true) {
        review.push("Recreate the QLab video effect and its parameters".to_owned());
    }
    if !other_effects.is_empty() {
        review.push(format!(
            "Recreate the QLab video effect chain ({})",
            other_effects.join(", ")
        ));
    }
    if kind == "text" {
        // The text overlay uses a separate rendering path.
        if opacity != 1.0 || layer.is_some_and(|n| n != 1000.0) {
            let layer = layer.map(|n| n.to_string()).unwrap_or_else(|| "automatic".into());
            review.push(format!(
                "Check title compositing (QLab opacity {opacity}, layer {layer})"
            ));
        }
    } else {
        let native_layer = layer.filter(|n| (0.0..=1000.0).contains(n) && n.fract() == 0.0);
        if native_layer != layer || !(0.0..=1.0).contains(&opacity) {
            review.push("Check the original layer and opacity range".to_owned());
        }
        let blend = cue
            .pointer("/blendMode/index")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        if blend != 0 {
            review.push(format!(
                "Select the corresponding blend mode (QLab index {blend})"
            ));
        }
        if kind == "video" {
            if let Some(hold) = cue.get("holdLastFrame").and_then(Value::as_bool) {
                fields.insert("hold_last_frame".into(), json!(hold));
            }
        }
        let mut layer_style = json!({
            "layer": native_layer.map(|n| n as u32),
            "opacity": opacity.clamp(0.0, 1.0), "blend_mode": "normal",
        });
        if let Some(controls) = &color_controls {
            // Same ranges the Layer inspector's QLab Color Controls paste enforces.
            let take = |key: &str, min: f64, max: f64| {
                controls.get(key).and_then(Value::as_f64).filter(|v| (min..=max).contains(v))
            };
            if let Some(v) = take("inputBrightness", -1.0, 1.0) {
                layer_style["picture_brightness"] = json!(v);
            }
            if let Some(v) = take("inputContrast", 0.25, 4.0) {
                layer_style["contrast"] = json!(v);
            }
            if let Some(v) = take("inputAngle", -180.0, 180.0) {
                layer_style["hue_degrees"] = json!(v);
            }
            if let Some(v) = take("inputSaturation", 0.0, 2.0) {
                layer_style["saturation"] = json!(v);
            }
        }
        fields.insert("layer_style".into(), layer_style);
        let full_screen = cue.get("fullScreen").and_then(checkbox);
        if full_screen == Some(true) {
            let mode = full_screen_fit(cue, &mut review);
            fields.insert("geometry".into(), json!({"fit_mode": mode}));
        } else if full_screen == Some(false) {
            // Migrate QLab's custom geometry onto the native one. Translation
            // is in stage pixels, so the archive's stage bounds convert it to
            // the normalised pan; a pure-Z quaternion becomes the 2D angle.
            let scalar = |key, default| cue.get(key).and_then(Value::as_f64).unwrap_or(default);
            let mut geometry = fields.get("geometry").cloned().unwrap_or_else(|| json!({}));
            let mut needs_review = false;
            let tx = scalar("translationX", 0.0);
            let ty = scalar("translationY", 0.0);
            if tx != 0.0 || ty != 0.0 {
                match outputs.stage_size(cue) {
                    Some((w, h)) => {
                        geometry["pan_x"] = json!((tx / (w / 2.0)).clamp(-1.0, 1.0));
                        geometry["pan_y"] = json!((ty / (h / 2.0)).clamp(-1.0, 1.0));
                    }
                    None => needs_review = true,
                }
            }
            let sx = scalar("scaleX", 1.0);
            let sy = scalar("scaleY", 1.0);
            if (sx - sy).abs() < 1e-6 {
                if (sx - 1.0).abs() > 1e-9 {
                    // QLab scales relative to native pixels; Lala Lai relative
                    // to the fitted frame — set the value and ask for a check.
                    geometry["scale"] = json!(sx);
                    review.push(format!("Verify the imported scale {sx} against the stage raster (QLab scale is relative to native pixels)"));
                }
            } else {
                needs_review = true;
            }
            let rotation = cue.get("rotation").and_then(Value::as_f64)
                .or_else(|| cue.get("quaternion").filter(|v| !v.is_null()).and_then(super::cues::quaternion_yaw_degrees));
            match rotation {
                Some(angle) => {
                    geometry["rotation"] = json!(((angle.round() as i64).rem_euclid(360)) as u32);
                    geometry["source_rotation_degrees"] = json!(angle);
                }
                None => {
                    if cue.get("quaternion").filter(|v| !v.is_null()).is_some() {
                        needs_review = true;
                    }
                }
            }
            if geometry != json!({}) {
                fields.insert("geometry".into(), geometry);
            }
            if needs_review {
                review.push(format!("Set custom geometry against the stage (QLab position {tx}, {ty} pixels, scale {sx} × {sy}, origin {}, {})",
                    scalar("originX", 0.0), scalar("originY", 0.0)));
            }
        }
        let crop = ["cropLeft", "cropRight", "cropTop", "cropBottom"]
            .map(|k| cue.get(k).and_then(Value::as_f64).unwrap_or(0.0));
        if crop.iter().any(|v| *v != 0.0) {
            review.push(format!("Set source crop in the geometry inspector (QLab left/right/top/bottom {}/{}/{}/{} pixels)",
                crop[0], crop[1], crop[2], crop[3]));
        }
    }

    if !review.is_empty() {
        super::cues::add_note(fields, &review.join(". "));
    }
}

fn full_screen_fit(cue: &Value, review: &mut Vec<String>) -> &'static str {
    // QLab 5's Fill Stage style takes precedence over the legacy checkbox.
    match cue.get("fillStyle").and_then(Value::as_i64) {
        Some(0) => return "fit",
        Some(1) => return "fill",
        Some(2) => return "stretch",
        _ => {}
    }

    if cue.get("fillStyle").is_some_and(|value| !value.is_null()) {
        review.push("Check automatic sizing (unrecognized QLab fill style)".into());
    }
    match cue.get("preserveAspectRatio").filter(|value| !value.is_null()) {
        None => "fit",
        Some(value) => match checkbox(value) {
            Some(false) => "stretch",
            Some(true) => "fit",
            None => {
                review.push("Check automatic sizing (unrecognized QLab Preserve Aspect Ratio setting)".into());
                "fit"
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picture_properties_match_archived_qlab_video_fields() {
        let mut fields = json!({"cue_type":"video"});
        apply(
            &json!({"fullScreen":true, "preserveAspectRatio":false, "opacity":0.0,
                      "layer":500.0, "holdLastFrame":true}),
            fields.as_object_mut().unwrap(),
            &VideoOutputs::default(),
        );
        assert_eq!(fields["geometry"]["fit_mode"], "stretch");
        assert_eq!(fields["layer_style"]["opacity"], 0.0);
        assert_eq!(fields["layer_style"]["layer"], 500);
        assert_eq!(fields["hold_last_frame"], true);
        assert!(fields.get("_conversion_note").is_none());
    }

    #[test]
    fn qlab4_full_surface_accepts_the_archived_integer_checkbox() {
        for (preserve, mode) in [(0, "stretch"), (1, "fit")] {
            let mut fields = json!({"cue_type":"video"});
            let source = json!({"fullScreen":true, "preserveAspectRatio":preserve});
            apply(&source, fields.as_object_mut().unwrap(), &VideoOutputs::default());
            assert_eq!(fields["geometry"]["fit_mode"], mode);
            assert!(fields.get("_conversion_note").is_none());
        }
    }

    #[test]
    fn qlab5_fill_stage_maps_the_three_known_styles_ahead_of_the_old_checkbox() {
        for (fill, preserve, mode) in [(0, false, "fit"), (1, true, "fill"), (2, true, "stretch")] {
            let mut fields = json!({"cue_type":"camera"});
            let source = json!({"fullScreen":true, "fillStyle":fill, "preserveAspectRatio":preserve});
            apply(&source, fields.as_object_mut().unwrap(), &VideoOutputs::default());
            assert_eq!(fields["geometry"]["fit_mode"], mode);
            assert!(fields.get("_conversion_note").is_none());
        }
    }

    #[test]
    fn unknown_sizing_is_reported_and_custom_geometry_does_not_inherit_fill_stage() {
        let mut fields = json!({"cue_type":"video"});
        apply(
            &json!({"fullScreen":true, "fillStyle":99, "preserveAspectRatio":0}),
            fields.as_object_mut().unwrap(),
            &VideoOutputs::default(),
        );
        assert_eq!(fields["geometry"]["fit_mode"], "stretch");
        assert!(fields["_conversion_note"].as_str().unwrap().contains("unrecognized QLab fill style"));

        let mut fields = json!({"cue_type":"video"});
        apply(
            &json!({"fullScreen":true, "preserveAspectRatio":"false"}),
            fields.as_object_mut().unwrap(),
            &VideoOutputs::default(),
        );
        assert_eq!(fields["geometry"]["fit_mode"], "fit");
        assert!(fields["_conversion_note"].as_str().unwrap().contains("unrecognized QLab Preserve Aspect Ratio"));

        let mut fields = json!({"cue_type":"video"});
        apply(
            &json!({"fullScreen":false, "fillStyle":1, "translationX":125}),
            fields.as_object_mut().unwrap(),
            &VideoOutputs::default(),
        );
        assert!(fields.get("geometry").is_none());
        assert!(fields["_conversion_note"].as_str().unwrap().contains("125"));
    }

    #[test]
    fn qlab4_absolute_opacity_fade_preserves_target_level_duration_and_stop() {
        let mapped = super::super::cues::fade(&json!({
            "doOpacity":true,"opacity":0.75,"duration":5.0,"stopTargetWhenDone":true,
            "geoFade":{"fadeType":"absolute"}
        }), &Default::default());
        assert_eq!(mapped["target_brightness_pct"], 75.0);
        assert_eq!(mapped["fade_duration_ms"], 5000);
        assert_eq!(mapped["fade_brightness"], true);
        assert_eq!(mapped["stop_at_end"], true);
        assert!(mapped.get("_conversion_note").is_none());
    }

    #[test]
    fn silent_video_soundtrack_and_embedded_routes_survive_the_cue_factory() {
        use crate::cue::{traits::CueFactory, video_cue::VideoCueFactory};
        let source = json!({"audioCue": {"levels": {"rows": 3, "columns": 4, "entries": [
            {"row":0,"column":0,"initialLevel":0.0,"trimLevel":1.0},
            {"row":1,"column":3,"initialLevel":0.25,"trimLevel":1.0}
        ]}}});
        let imported = super::super::cues::video(&source);
        let saved = VideoCueFactory.from_json(imported).unwrap().serialize();
        assert_eq!(saved["volume_db"], -60.0);
        assert_eq!(saved["matrix_mirror_mono"], false);
        let routed = saved["level_matrix"][0][2].as_f64().unwrap();
        assert!((routed - 20.0 * 0.25_f64.log10()).abs() < 0.001);
        assert_eq!(saved["level_matrix"][0][0], -60.0);
        let legacy = VideoCueFactory.from_json(json!({})).unwrap().serialize();
        assert_eq!(legacy["matrix_mirror_mono"], true);
    }

    #[test]
    fn qlab_color_controls_effect_migrates_onto_the_layer_style() {
        let mut fields = json!({"cue_type":"video"});
        apply(
            &json!({"videoEffects":{"effectEntries":[
                {"type":"ColorControls","parameters":{"inputBrightness":0.2,"inputContrast":1.5,"inputAngle":-30,"inputSaturation":0.5}},
                {"type":"Blur","parameters":{"inputRadius":8}},
                {"type":"ColorControls","parameters":{"inputSaturation":1.25}}
            ]}}),
            fields.as_object_mut().unwrap(),
            &VideoOutputs::default(),
        );
        // Last Color Controls entry wins per parameter; the blur stays a note.
        assert_eq!(fields["layer_style"]["picture_brightness"], json!(0.2));
        assert_eq!(fields["layer_style"]["contrast"], json!(1.5));
        assert_eq!(fields["layer_style"]["hue_degrees"], json!(-30.0));
        assert_eq!(fields["layer_style"]["saturation"], json!(1.25));
        let note = fields["_conversion_note"].as_str().unwrap();
        assert!(note.contains("Blur") && !note.contains("ColorControls"), "note was: {note}");
    }

    #[test]
    fn out_of_range_color_control_values_are_dropped() {
        let mut fields = json!({"cue_type":"video"});
        apply(
            &json!({"videoEffects":{"effectEntries":[
                {"type":"ColorControls","parameters":{"inputBrightness":9.0,"inputSaturation":0.75}}
            ]}}),
            fields.as_object_mut().unwrap(),
            &VideoOutputs::default(),
        );
        assert!(fields["layer_style"].get("picture_brightness").is_none());
        assert_eq!(fields["layer_style"]["saturation"], json!(0.75));
    }

    #[test]
    fn audio_only_and_relative_fades_leave_visual_brightness_unchanged() {
        let audio_only = super::super::cues::fade(&json!({"doOpacity": false}), &Default::default());
        assert_eq!(audio_only["fade_brightness"], false);
        let relative = super::super::cues::fade(&json!({
            "doOpacity": true, "opacity": 0.5, "geoFade": {"fadeType": "relative"}
        }), &Default::default());
        assert_eq!(relative["fade_brightness"], false);
        assert!(relative["_conversion_note"]
            .as_str()
            .unwrap()
            .contains("relative"));
    }

    #[test]
    fn custom_geometry_and_prior_warnings_survive_in_the_review() {
        let mut fields = json!({"cue_type":"camera", "notes":"Director's note"});
        super::super::cues::add_note(fields.as_object_mut().unwrap(), "Reconnect camera");
        apply(
            &json!({"fullScreen":false, "scaleX":1.5, "scaleY":2.0, "translationY":76,
                      "cropTop":20, "videoEffects":{"effectEntries":[{}]}}),
            fields.as_object_mut().unwrap(),
            &VideoOutputs::default(),
        );
        let note = fields["_conversion_note"].as_str().unwrap();
        assert!(
            note.contains("76 pixels")
                && note.contains("1.5 × 2")
                && note.contains("Reconnect camera")
                && note.contains("video effect chain")
        );
        assert!(fields["notes"]
            .as_str()
            .unwrap()
            .contains("Director's note"));
    }
}
