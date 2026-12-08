//! Audio and output engine modules.
//!
//! Contains the real-time audio pipeline and the unified output engine:
//! - [`audio_engine::AudioEngine`]: top-level audio coordinator
//! - [`output_engine::OutputEngine`]: unified libmpv output for video and image (Win32 window)
//! - [`device_manager::DeviceManager`]: OS device enumeration + Output Patches
//! - [`voice::Voice`]: a single playing audio stream
//! - [`ring_command`]: command/status types for lock-free RT communication
//! - [`mpv_sys`]: runtime-loaded libmpv FFI symbols

pub mod audition;
pub mod audio_engine;
pub mod audio_host;
pub mod audio_input;
pub mod camera_enum;
pub(crate) mod cue_effects;
pub mod ladspa;
#[cfg(target_os = "macos")]
pub(crate) mod audio_unit;
mod patch_effects;
pub mod device_manager;
pub mod timecode_types;
pub mod timecode_receiver;
pub mod timecode_generator;
pub mod ltc;

pub use timecode_types::{TcPosition, TcRate, TcTrigger, TcEvent,
                         CueListTcConfig, TcOnStop};
pub use timecode_receiver::TcSource;
pub mod dmx_engine;
pub mod dmx_sink;
pub mod engine_traits;
pub mod fixture;
pub mod midi_file;
pub mod midi_trigger;
pub(crate) mod midi_transport;
pub mod mpv_sys;
pub mod net_interface;
pub mod osc_feedback;
pub mod osc_patch;
pub mod osc_server;
pub mod pitch;
pub mod web_remote;
pub mod osc_broadcast;
pub mod osc_updates;
pub mod msc_broadcast;
pub mod overrides;
pub mod output_engine;
mod output_meter;
mod output_trim;
pub mod ring_command;
pub mod thumbnails;
pub mod patch_fader;
pub mod rate_fader;
pub mod voice;

pub use audio_engine::AudioEngine;
pub use dmx_engine::DmxEngine;
pub use engine_traits::{AudioEngineApi, DmxEngineApi, OutputEngineApi};
pub use osc_patch::OscPatch;
pub use osc_server::OscServer;
pub use output_engine::OutputEngine;

/// Cross-platform facade for the Audio Unit picker command: on macOS it
/// delegates to the native host, elsewhere it reports an empty list (the cue
/// picker then offers LADSPA plug-ins instead).
pub mod audio_unit_list {
    #[cfg(target_os = "macos")]
    pub use super::audio_unit::{list_audio_units as list, AudioUnitInfo, AudioUnitParameter};

    #[cfg(not(target_os = "macos"))]
    mod imp {
        #[derive(Debug, Clone, serde::Serialize)]
        pub struct AudioUnitParameter {
            pub id: u32,
            pub name: String,
            pub min: f32,
            pub max: f32,
            pub default: f32,
        }
        #[derive(Debug, Clone, serde::Serialize)]
        pub struct AudioUnitInfo {
            pub id: String,
            pub name: String,
            pub version: String,
            pub manufacturer: String,
            pub parameters: Vec<AudioUnitParameter>,
        }
        pub fn list() -> Vec<AudioUnitInfo> {
            Vec::new()
        }
    }
    #[cfg(not(target_os = "macos"))]
    pub use imp::*;
}

/// True when a cue's `library` string names an Audio Unit (`au:…`) rather than a
/// LADSPA library path.
pub(crate) fn is_external_audio_unit(library: &str) -> bool {
    #[cfg(target_os = "macos")]
    {
        audio_unit::is_audio_unit(library)
    }
    #[cfg(not(target_os = "macos"))]
    {
        library.starts_with("au:")
    }
}

/// Load the shared external plug-in instance for a cue `External` insert.
/// `au:…` ids route to the native Audio Unit host on macOS (and fail with a
/// clear message elsewhere); anything else is a LADSPA library path.
pub(crate) fn external_instance_for(library: &str, label: &str, sample_rate: u32, channels: usize) -> Result<(), String> {
    if is_external_audio_unit(library) {
        #[cfg(target_os = "macos")]
        {
            return audio_unit::instance_for(library, label, sample_rate, channels);
        }
        #[cfg(not(target_os = "macos"))]
        {
            return Err("Audio Units are macOS-only — use a LADSPA plug-in on this platform".into());
        }
    }
    let _ = channels;
    ladspa::instance_for(library, label, sample_rate)
}

/// Run the shared external plug-in instance over an interleaved frame.
pub(crate) fn external_run_shared(library: &str, label: &str, controls: &[f32], frame: &mut [f32], channels: usize) -> Result<(), String> {
    if is_external_audio_unit(library) {
        #[cfg(target_os = "macos")]
        {
            return audio_unit::run_shared(library, label, controls, frame, channels);
        }
        #[cfg(not(target_os = "macos"))]
        {
            return Err("Audio Units are macOS-only".into());
        }
    }
    ladspa::run_shared(library, label, controls, frame, channels)
}
