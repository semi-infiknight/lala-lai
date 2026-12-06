//! Persistence for machine-level configs in `%APPDATA%\Lala Lai\`.
//!
//! These files are intentionally separate from the workspace (`.lalalai`)
//! because hardware settings are machine-specific — the workspace travels
//! with the show while these stay on the machine.

use std::path::{Path, PathBuf};

use anyhow::Context;

use crate::{
    preferences::{MachineAudioConfig, NetworkInterfaceConfig, OscReceiveConfig},
    engine::timecode_receiver::TcReceiverConfig,
};

/// Per-OS base directory for machine-level config files.
///
/// Falls back to the current directory only if the platform's expected
/// environment variable is unset — this must never resolve into the source
/// tree (`src-tauri/`), or writes during `tauri dev` retrigger its file
/// watcher and restart the whole app.
pub(crate) fn config_base_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        std::env::var("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("."))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var("HOME")
            .map(|h| PathBuf::from(h).join("Library/Application Support"))
            .unwrap_or_else(|_| PathBuf::from("."))
    }
    #[cfg(target_os = "linux")]
    {
        std::env::var("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".config")))
            .unwrap_or_else(|_| PathBuf::from("."))
    }
}

/// One saved entry in the machine's template library.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct TemplateLibraryEntry {
    pub name: String,
    pub path: PathBuf,
}

#[derive(serde::Deserialize, serde::Serialize)]
struct WorkspaceTemplateConfig {
    default_template: Option<PathBuf>,
    #[serde(default)]
    library: Vec<TemplateLibraryEntry>,
}

fn workspace_templates_path() -> PathBuf {
    config_base_dir().join("LalaLai").join("workspace-templates.json")
}

/// The file to use for ordinary New Workspace on this machine.
pub(crate) fn load_default_workspace_template() -> anyhow::Result<Option<PathBuf>> {
    read_workspace_template_config(&workspace_templates_path())
}

fn read_workspace_template_config_full(path: &Path) -> anyhow::Result<WorkspaceTemplateConfig> {
    let json = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(WorkspaceTemplateConfig { default_template: None, library: Vec::new() })
        }
        Err(error) => return Err(error).context("Could not read the default workspace template setting"),
    };
    serde_json::from_str(&json).context("The workspace template settings could not be read")
}

fn read_workspace_template_config(path: &Path) -> anyhow::Result<Option<PathBuf>> {
    read_workspace_template_config_full(path).map(|settings| settings.default_template)
}

/// The machine's template library: every saved template, default or not.
pub(crate) fn load_template_library() -> anyhow::Result<Vec<TemplateLibraryEntry>> {
    read_workspace_template_config_full(&workspace_templates_path()).map(|settings| settings.library)
}

/// Persist the default and the library together.
pub(crate) fn save_template_library(
    default_template: Option<PathBuf>,
    library: Vec<TemplateLibraryEntry>,
) -> anyhow::Result<()> {
    write_workspace_template_config_full(&workspace_templates_path(), default_template, library)
}

/// Persist a reference without copying, moving or deleting the template file.
pub(crate) fn save_default_workspace_template(default_template: Option<PathBuf>) -> anyhow::Result<()> {
    write_workspace_template_config(&workspace_templates_path(), default_template)
}

fn write_workspace_template_config(path: &Path, default_template: Option<PathBuf>) -> anyhow::Result<()> {
    // Changing only the default keeps the library intact.
    let library = read_workspace_template_config_full(path).map(|settings| settings.library).unwrap_or_default();
    write_workspace_template_config_full(path, default_template, library)
}

fn write_workspace_template_config_full(
    path: &Path,
    default_template: Option<PathBuf>,
    library: Vec<TemplateLibraryEntry>,
) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).context("Could not create the Lala Lai settings folder")?;
    }
    let bytes = serde_json::to_vec_pretty(&WorkspaceTemplateConfig { default_template, library })?;
    crate::recovery::write_document(path, &bytes).context("Could not save the workspace template settings")
}

#[cfg(test)]
mod workspace_template_config_tests {
    use super::*;

    #[test]
    fn selecting_and_clearing_the_default_changes_only_the_local_reference() {
        let directory = tempfile::tempdir().unwrap();
        let config = directory.path().join("LalaLai").join("workspace-templates.json");
        let starter = directory.path().join("House start.lalalai-template");
        std::fs::write(&starter, b"template contents").unwrap();

        assert_eq!(read_workspace_template_config(&config).unwrap(), None);
        write_workspace_template_config(&config, Some(starter.clone())).unwrap();
        assert_eq!(read_workspace_template_config(&config).unwrap(), Some(starter.clone()));
        assert_eq!(std::fs::read(&starter).unwrap(), b"template contents");

        std::fs::write(&config, b"invalid").unwrap();
        assert!(read_workspace_template_config(&config).is_err());
        write_workspace_template_config(&config, None).unwrap();
        assert_eq!(read_workspace_template_config(&config).unwrap(), None);
        assert_eq!(std::fs::read(&starter).unwrap(), b"template contents");
    }

    #[test]
    fn the_library_survives_default_changes_and_stays_backward_compatible() {
        let directory = tempfile::tempdir().unwrap();
        let config = directory.path().join("LalaLai").join("workspace-templates.json");
        let a = directory.path().join("House.lalalai-template");
        let b = directory.path().join("Tour.lalalai-template");
        std::fs::write(&a, b"a").unwrap();
        std::fs::write(&b, b"b").unwrap();
        std::fs::create_dir_all(config.parent().unwrap()).unwrap();

        // An old config without a library key still reads.
        std::fs::write(&config, br#"{"default_template":null}"#).unwrap();
        assert!(load_template_library_from(&config).unwrap().is_empty());

        // Saving default + library round-trips both.
        let library = vec![
            TemplateLibraryEntry { name: "House".into(), path: a.clone() },
            TemplateLibraryEntry { name: "Tour".into(), path: b.clone() },
        ];
        write_workspace_template_config_full(&config, Some(a.clone()), library.clone()).unwrap();
        let full = read_workspace_template_config_full(&config).unwrap();
        assert_eq!(full.default_template, Some(a.clone()));
        assert_eq!(full.library.len(), 2);
        // Changing only the default keeps the library.
        write_workspace_template_config(&config, Some(b.clone())).unwrap();
        let full = read_workspace_template_config_full(&config).unwrap();
        assert_eq!(full.default_template, Some(b.clone()));
        assert_eq!(full.library.len(), 2, "default-only writes must not wipe the library");
    }

    fn load_template_library_from(path: &Path) -> anyhow::Result<Vec<TemplateLibraryEntry>> {
        read_workspace_template_config_full(path).map(|settings| settings.library)
    }
}

/// Absolute path to the machine audio config file.
fn config_path() -> PathBuf {
    config_base_dir().join("LalaLai").join("audio.json")
}

/// Load the machine audio config from disk.  Returns [`MachineAudioConfig::default`]
/// on first run or if the file cannot be read/parsed.
pub fn load() -> MachineAudioConfig {
    let path = config_path();
    let mut config: MachineAudioConfig = std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    // Normalise here, not in the Preferences command: the engine reads this
    // same function at startup, and a backend from another OS would otherwise
    // reach the audio log and the stream builder unchanged.
    config.backend = config.backend.for_this_platform();
    config
}

/// Persist the machine audio config to disk, creating `%APPDATA%\Lala Lai\` if needed.
pub fn save(config: &MachineAudioConfig) -> anyhow::Result<()> {
    let path = config_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let json = serde_json::to_string_pretty(config)?;
    std::fs::write(&path, json)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// OSC receive config
// ---------------------------------------------------------------------------

fn osc_config_path() -> PathBuf {
    config_base_dir().join("LalaLai").join("osc.json")
}

/// Load the OSC receive config from disk.  Returns the default config on first
/// run or when the file cannot be read/parsed.
pub fn load_osc() -> OscReceiveConfig {
    let path = osc_config_path();
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// Web remote config
// ---------------------------------------------------------------------------

fn web_remote_config_path() -> PathBuf {
    config_base_dir().join("LalaLai").join("web-remote.json")
}

/// Load the web remote config from disk; defaults on first run or bad file.
pub fn load_web_remote() -> crate::engine::web_remote::WebRemoteConfig {
    let path = web_remote_config_path();
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// Persist the web remote config to disk, creating the config dir if needed.
pub fn save_web_remote(config: &crate::engine::web_remote::WebRemoteConfig) -> anyhow::Result<()> {
    let path = web_remote_config_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, serde_json::to_string_pretty(config)?)?;
    Ok(())
}

/// Persist the OSC receive config to disk, creating `%APPDATA%\Lala Lai\` if needed.
pub fn save_osc(config: &OscReceiveConfig) -> anyhow::Result<()> {
    let path = osc_config_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let json = serde_json::to_string_pretty(config)?;
    std::fs::write(&path, json)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Network interface config
// ---------------------------------------------------------------------------

fn network_config_path() -> PathBuf {
    config_base_dir().join("LalaLai").join("network.json")
}

/// Load the network interface config from disk.  Returns the default
/// (Automatic — all interfaces) on first run or when the file cannot be
/// read/parsed.
pub fn load_network() -> NetworkInterfaceConfig {
    let path = network_config_path();
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// Persist the network interface config to disk.
pub fn save_network(config: &NetworkInterfaceConfig) -> anyhow::Result<()> {
    let path = network_config_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let json = serde_json::to_string_pretty(config)?;
    std::fs::write(&path, json)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// TC machine config
// ---------------------------------------------------------------------------

/// Persisted TC machine config (receiver enabled/disabled + source/port).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[derive(Default)]
pub struct TcMachineConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub receiver_config: TcReceiverConfig,
}


// ---------------------------------------------------------------------------
// MIDI trigger machine config
// ---------------------------------------------------------------------------

/// Which MIDI input drives per-cue triggers on **this machine**.
///
/// Machine config, not workspace config: the port name belongs to the hardware
/// in front of the operator, so a show file carried to another rig keeps its
/// triggers but picks up that rig's input.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MidiTriggerMachineConfig {
    #[serde(default)]
    pub enabled: bool,
    /// MIDI input port name. `None` = the first available port.
    #[serde(default)]
    pub port: Option<String>,
    /// Individual or group destination. Also receives the standard all-call
    /// address when deliberately enabled on a named input.
    #[serde(default)]
    pub msc_device_id: Option<u8>,
}

impl MidiTriggerMachineConfig {
    pub(crate) fn msc_destination(&self) -> Option<u8> {
        self.port.as_deref().filter(|name| !name.trim().is_empty())?;
        self.msc_device_id.filter(|&id| id <= 126)
    }
}

fn midi_trigger_config_path() -> std::path::PathBuf {
    config_base_dir().join("LalaLai").join("midi_triggers.json")
}

pub fn load_midi_trigger_config() -> MidiTriggerMachineConfig {
    std::fs::read_to_string(midi_trigger_config_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_midi_trigger_config(config: &MidiTriggerMachineConfig) -> anyhow::Result<()> {
    let path = midi_trigger_config_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, serde_json::to_string_pretty(config)?)?;
    Ok(())
}

fn tc_config_path() -> std::path::PathBuf {
    config_base_dir().join("LalaLai").join("timecode.json")
}

pub fn load_tc_config() -> TcMachineConfig {
    let path = tc_config_path();
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_tc_config(config: &TcMachineConfig) -> anyhow::Result<()> {
    let path = tc_config_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let json = serde_json::to_string_pretty(config)?;
    std::fs::write(&path, json)?;
    Ok(())
}
