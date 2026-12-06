//! License-free third-party audio plug-in hosting via LADSPA.
//!
//! LADSPA (the Linux Audio Developer's Simple Plugin API) is an open,
//! royalty-free standard: plug-ins are ordinary shared libraries
//! (`.so` / `.dll` / `.dylib`) exporting `ladspa_descriptor`, so the same
//! plug-in file family loads on Linux, macOS and Windows. This is Lala Lai's
//! cross-platform answer to Audio Unit (macOS-only) and VST3/CLAP (Steinberg
//! click-through SDK license): any LADSPA plug-in works on every platform
//! Lala Lai runs on, with no license to accept.
//!
//! The host is deliberately small: enumerate, instantiate, connect ports,
//! activate, run, deactivate, cleanup. Instances are process-global (one per
//! library+label) and serialized behind a mutex, because a LADSPA `run` call
//! is not thread-safe.

use std::collections::HashMap;
use std::ffi::{c_char, c_void, CStr};
use std::sync::{Mutex, OnceLock};

use libloading::Library;

// LADSPA port descriptor flags.
const PORT_INPUT: i32 = 0x1;
const PORT_OUTPUT: i32 = 0x2;
const PORT_CONTROL: i32 = 0x4;
const PORT_AUDIO: i32 = 0x8;

#[repr(C)]
struct PortRangeHint {
    hint_descriptor: f32,
    lower_bound: f32,
    upper_bound: f32,
}

type InstantiateFn = extern "C" fn(*const LadspaDescriptor, u32) -> *mut c_void;
type ConnectPortFn = extern "C" fn(*mut c_void, u32, *mut f32);
type SimpleFn = extern "C" fn(*mut c_void);
type RunFn = extern "C" fn(*mut c_void, u32);

#[repr(C)]
struct LadspaDescriptor {
    unique_id: u32,
    label: *const c_char,
    properties: i32,
    name: *const c_char,
    maker: *const c_char,
    copyright: *const c_char,
    port_count: u32,
    port_descriptors: *const i32,
    port_names: *const *const c_char,
    port_range_hints: *const PortRangeHint,
    implementation_data: *mut c_void,
    instantiate: Option<InstantiateFn>,
    connect_port: Option<ConnectPortFn>,
    activate: Option<SimpleFn>,
    run: Option<RunFn>,
    run_adding: Option<RunFn>,
    set_run_adding_gain: Option<extern "C" fn(*mut c_void, f32)>,
    deactivate: Option<SimpleFn>,
    cleanup: Option<SimpleFn>,
}

unsafe fn cstr(ptr: *const c_char) -> String {
    if ptr.is_null() {
        String::new()
    } else {
        CStr::from_ptr(ptr).to_string_lossy().into_owned()
    }
}

/// One plug-in's advertised metadata (ports included).
#[derive(Debug, Clone, serde::Serialize)]
pub struct PluginInfo {
    pub unique_id: u32,
    pub label: String,
    pub name: String,
    pub maker: String,
    pub ports: Vec<PluginPort>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct PluginPort {
    pub name: String,
    pub is_input: bool,
    pub is_output: bool,
    pub is_control: bool,
    pub is_audio: bool,
    pub lower: f32,
    pub upper: f32,
}

fn descriptor_at(lib: &Library, index: usize) -> Option<*const LadspaDescriptor> {
    let sym: libloading::Symbol<extern "C" fn(u32) -> *const LadspaDescriptor> =
        unsafe { lib.get(b"ladspa_descriptor").ok()? };
    let ptr = unsafe { sym(index as u32) };
    if ptr.is_null() { None } else { Some(ptr) }
}

/// Enumerate every plug-in exported by a shared library.
pub fn list_plugins(path: &str) -> Result<Vec<PluginInfo>, String> {
    let lib = unsafe { Library::new(path) }.map_err(|e| format!("Cannot load {path}: {e}"))?;
    let mut out = Vec::new();
    for index in 0.. {
        let Some(desc) = descriptor_at(&lib, index) else { break };
        let d = unsafe { &*desc };
        let mut ports = Vec::with_capacity(d.port_count as usize);
        for port in 0..d.port_count {
            let flags = unsafe { *d.port_descriptors.add(port as usize) };
            let name = unsafe { cstr(*d.port_names.add(port as usize)) };
            let hint = unsafe { &*d.port_range_hints.add(port as usize) };
            ports.push(PluginPort {
                name,
                is_input: flags & PORT_INPUT != 0,
                is_output: flags & PORT_OUTPUT != 0,
                is_control: flags & PORT_CONTROL != 0,
                is_audio: flags & PORT_AUDIO != 0,
                lower: hint.lower_bound,
                upper: hint.upper_bound,
            });
        }
        out.push(PluginInfo {
            unique_id: d.unique_id,
            label: unsafe { cstr(d.label) },
            name: unsafe { cstr(d.name) },
            maker: unsafe { cstr(d.maker) },
            ports,
        });
    }
    Ok(out)
}

/// A live plug-in instance with its ports connected to host buffers.
pub struct LadspaInstance {
    // Keep the library alive for as long as the instance exists.
    _lib: Library,
    descriptor: *const LadspaDescriptor,
    handle: *mut c_void,
    port_count: usize,
    audio_inputs: Vec<usize>,
    audio_outputs: Vec<usize>,
    control_inputs: Vec<usize>,
    control_values: Vec<f32>,
    buffers: Vec<f32>,
}

unsafe impl Send for LadspaInstance {}

impl LadspaInstance {
    pub fn new(path: &str, label: &str, sample_rate: u32) -> Result<Self, String> {
        let lib = unsafe { Library::new(path) }.map_err(|e| format!("Cannot load {path}: {e}"))?;
        let mut found = None;
        for index in 0.. {
            let Some(desc) = descriptor_at(&lib, index) else { break };
            if unsafe { cstr((*desc).label) } == label {
                found = Some(desc);
                break;
            }
        }
        let descriptor = found.ok_or_else(|| format!("No LADSPA plug-in labelled {label:?} in {path}"))?;
        let d = unsafe { &*descriptor };
        let instantiate = d.instantiate.ok_or("Plug-in has no instantiate function")?;
        let connect_port = d.connect_port.ok_or("Plug-in has no connect_port function")?;
        let handle = unsafe { instantiate(descriptor, sample_rate) };
        if handle.is_null() {
            return Err(format!("Plug-in {label:?} refused to instantiate at {sample_rate} Hz"));
        }
        let port_count = d.port_count as usize;
        let mut audio_inputs = Vec::new();
        let mut audio_outputs = Vec::new();
        let mut control_inputs = Vec::new();
        let mut buffers = vec![0.0f32; port_count];
        for port in 0..port_count {
            let flags = unsafe { *d.port_descriptors.add(port) };
            if flags & PORT_AUDIO != 0 && flags & PORT_INPUT != 0 {
                audio_inputs.push(port);
            } else if flags & PORT_AUDIO != 0 && flags & PORT_OUTPUT != 0 {
                audio_outputs.push(port);
            } else if flags & PORT_CONTROL != 0 && flags & PORT_INPUT != 0 {
                control_inputs.push(port);
            }
        }
        let control_values = control_inputs.iter().map(|&port| {
            let hint = unsafe { &*d.port_range_hints.add(port) };
            hint.lower_bound.max(0.0)
        }).collect();
        let mut instance = Self {
            _lib: lib,
            descriptor,
            handle,
            port_count,
            audio_inputs,
            audio_outputs,
            control_inputs,
            control_values,
            buffers,
        };
        for port in 0..port_count {
            unsafe { connect_port(handle, port as u32, instance.buffers.as_mut_ptr().add(port)) };
        }
        if let Some(activate) = d.activate {
            unsafe { activate(handle) };
        }
        Ok(instance)
    }

    /// Set a control input by port index (clamped to the advertised range).
    pub fn set_control(&mut self, port: usize, value: f32) {
        if self.control_inputs.contains(&port) {
            self.buffers[port] = value;
            if let Some(idx) = self.control_inputs.iter().position(|&p| p == port) {
                self.control_values[idx] = value;
            }
        }
    }

    pub fn control_values(&self) -> &[f32] {
        &self.control_values
    }

    pub fn audio_input_count(&self) -> usize {
        self.audio_inputs.len()
    }

    pub fn audio_output_count(&self) -> usize {
        self.audio_outputs.len()
    }

    /// Run one block over an interleaved `frame` of `channels` channels.
    /// Audio input port `i` receives channel `i % channels`, and audio output
    /// port `i` drives channel `i % channels`.
    pub fn run_block(&mut self, frame: &mut [f32], channels: usize) {
        let channels = channels.max(1);
        let frames = frame.len() / channels;
        if frames == 0 || self.audio_inputs.is_empty() {
            return;
        }
        let descriptor = self.descriptor;
        let run = unsafe { (*descriptor).run };
        let Some(run) = run else { return };
        let connect_port = unsafe { (*descriptor).connect_port }.expect("descriptor checked at load");
        // A mono plug-in (one audio in, one audio out) processes every channel
        // through the same instance, one channel per block.
        if self.audio_inputs.len() == 1 && self.audio_outputs.len() == 1 {
            let in_port = self.audio_inputs[0];
            let out_port = self.audio_outputs[0];
            let mut buf_in = vec![0.0f32; frames];
            let mut buf_out = vec![0.0f32; frames];
            unsafe {
                connect_port(self.handle, in_port as u32, buf_in.as_mut_ptr());
                connect_port(self.handle, out_port as u32, buf_out.as_mut_ptr());
            }
            for channel in 0..channels {
                for sample in 0..frames {
                    buf_in[sample] = frame[sample * channels + channel];
                }
                unsafe { run(self.handle, frames as u32) };
                for sample in 0..frames {
                    frame[sample * channels + channel] = buf_out[sample];
                }
            }
            return;
        }
        let mut ins: Vec<Vec<f32>> = self.audio_inputs.iter().map(|_| vec![0.0; frames]).collect();
        let mut outs: Vec<Vec<f32>> = self.audio_outputs.iter().map(|_| vec![0.0; frames]).collect();
        for sample in 0..frames {
            for (pos, buf) in ins.iter_mut().enumerate() {
                buf[sample] = frame[sample * channels + (pos % channels)];
            }
        }
        for (pos, &port) in self.audio_inputs.iter().enumerate() {
            unsafe { connect_port(self.handle, port as u32, ins[pos].as_mut_ptr()) };
        }
        for (pos, &port) in self.audio_outputs.iter().enumerate() {
            unsafe { connect_port(self.handle, port as u32, outs[pos].as_mut_ptr()) };
        }
        unsafe { run(self.handle, frames as u32) };
        for sample in 0..frames {
            for (pos, buf) in outs.iter().enumerate() {
                frame[sample * channels + (pos % channels)] = buf[sample];
            }
        }
    }
}

impl Drop for LadspaInstance {
    fn drop(&mut self) {
        unsafe {
            let d = &*self.descriptor;
            if let Some(deactivate) = d.deactivate {
                deactivate(self.handle);
            }
            if let Some(cleanup) = d.cleanup {
                cleanup(self.handle);
            }
        }
    }
}

fn cache() -> &'static Mutex<HashMap<(String, String), LadspaInstance>> {
    static CACHE: OnceLock<Mutex<HashMap<(String, String), LadspaInstance>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Get (or create) the shared instance for a library+label at `sample_rate`.
pub fn instance_for(path: &str, label: &str, sample_rate: u32) -> Result<(), String> {
    let mut guard = cache().lock().map_err(|_| "Plug-in cache poisoned")?;
    if !guard.contains_key(&(path.to_string(), label.to_string())) {
        let instance = LadspaInstance::new(path, label, sample_rate)?;
        guard.insert((path.to_string(), label.to_string()), instance);
    }
    Ok(())
}

/// Run the shared instance for `library`+`label` over an interleaved frame.
pub fn run_shared(path: &str, label: &str, controls: &[f32], frame: &mut [f32], channels: usize) -> Result<(), String> {
    let mut guard = cache().lock().map_err(|_| "Plug-in cache poisoned")?;
    let key = (path.to_string(), label.to_string());
    let instance = guard.get_mut(&key).ok_or("Plug-in instance is not loaded")?;
    for (index, value) in controls.iter().enumerate() {
        let port = instance.control_inputs.get(index).copied();
        if let Some(port) = port {
            instance.set_control(port, *value);
        }
    }
    instance.run_block(frame, channels);
    Ok(())
}

/// Build the mock plug-in (a tiny Rust cdylib) and return its library path.
#[cfg(test)]
pub(crate) fn build_mock_plugin() -> String {
        let manifest = concat!(env!("CARGO_MANIFEST_DIR"), "/../crates/ladspa-mock/Cargo.toml");
        let target = std::env::temp_dir().join("lala-lai-ladspa-mock-target");
        let status = std::process::Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
            .args(["build", "--locked", "--manifest-path", manifest, "--release"])
            .env("CARGO_TARGET_DIR", &target)
            .status()
            .expect("cargo must be available to build the mock plug-in");
        assert!(status.success(), "mock plug-in build failed");
        let file = if cfg!(windows) { "ladspa_mock.dll" } else if cfg!(target_os = "macos") { "libladspa_mock.dylib" } else { "libladspa_mock.so" };
        target.join("release").join(file).to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_and_runs_a_license_free_ladspa_plugin() {
        let path = build_mock_plugin();
        let plugins = list_plugins(&path).unwrap();
        assert_eq!(plugins.len(), 1);
        let plugin = &plugins[0];
        assert_eq!(plugin.label, "mock_gain");
        assert_eq!(plugin.ports.len(), 3, "audio in, audio out, gain control");
        assert!(plugin.ports[0].is_audio && plugin.ports[0].is_input);
        assert!(plugin.ports[1].is_audio && plugin.ports[1].is_output);
        assert!(plugin.ports[2].is_control && plugin.ports[2].is_input);

        // A 0.5-gain plug-in halves the signal.
        let mut instance = LadspaInstance::new(&path, "mock_gain", 48_000).unwrap();
        assert_eq!(instance.audio_input_count(), 1);
        instance.set_control(2, 0.5);
        let mut frame = vec![1.0f32, -1.0, 0.5, -0.5];
        instance.run_block(&mut frame, 2);
        assert!((frame[0] - 0.5).abs() < 1e-6 && (frame[1] + 0.5).abs() < 1e-6, "{frame:?}");
        assert!((frame[2] - 0.25).abs() < 1e-6 && (frame[3] + 0.25).abs() < 1e-6);

        // The shared cache path used by the cue chain.
        instance_for(&path, "mock_gain", 48_000).unwrap();
        let mut frame = vec![1.0f32, 1.0];
        run_shared(&path, "mock_gain", &[0.25], &mut frame, 2).unwrap();
        assert!((frame[0] - 0.25).abs() < 1e-6);
    }
}
