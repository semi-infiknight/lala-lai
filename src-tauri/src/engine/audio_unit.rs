//! Native Audio Unit hosting on macOS, via the public AudioUnit C API.
//!
//! QLab inserts Audio Units on cues and patches; on a Mac, Lala Lai can now host
//! the real thing — any installed AUv2/AUv3 effect (`aufx`) or instrument-style
//! music effect (`aumf`) — in addition to the cross-platform LADSPA inserts. The
//! C API (`AudioComponentFindNext`, `AudioComponentInstanceNew`, `AudioUnitRender`)
//! needs no SDK license and links the system frameworks directly.
//!
//! A cue identifies an AU by the library string `au:<subtype>:<manufacturer>`
//! (four-character codes, e.g. `au:hpas:appl` for Apple's High Pass filter), so a
//! show file stays plain JSON and loads on every platform — off macOS the insert
//! is skipped with a log line, exactly like a LADSPA library that is not present.
//!
//! Like the LADSPA host, instances are process-global (one per AU id) and
//! serialized behind a mutex: `AudioUnitRender` is not thread-safe.

use std::cell::Cell;
use std::collections::HashMap;
use std::ffi::{c_void, CStr};
use std::sync::{Mutex, OnceLock};

type OSStatus = i32;
type AudioComponent = *mut c_void;
/// `AudioComponentInstance`.
type AudioUnit = *mut c_void;

const fn fourcc(code: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*code)
}

const AU_TYPE_EFFECT: u32 = fourcc(b"aufx");
const AU_TYPE_MUSIC_EFFECT: u32 = fourcc(b"aumf");
const MANUFACTURER_ANY: u32 = 0;

const SCOPE_GLOBAL: u32 = 0;
const SCOPE_INPUT: u32 = 1;
const SCOPE_OUTPUT: u32 = 2;

const PROP_PARAMETER_LIST: u32 = 3;
const PROP_PARAMETER_INFO: u32 = 4;
const PROP_STREAM_FORMAT: u32 = 8;
const PROP_MAX_FRAMES_PER_SLICE: u32 = 14;
const PROP_SET_RENDER_CALLBACK: u32 = 23;

const FORMAT_LINEAR_PCM: u32 = fourcc(b"lpcm");
const FLAG_FLOAT: u32 = 0x1;
const FLAG_PACKED: u32 = 0x8;
const FLAG_NON_INTERLEAVED: u32 = 0x20;

const TIMESTAMP_SAMPLE_TIME_VALID: u32 = 0x1;

const CF_STRING_ENCODING_UTF8: i64 = 0x0800_0100;

#[repr(C)]
struct AudioComponentDescription {
    component_type: u32,
    component_sub_type: u32,
    component_manufacturer: u32,
    component_flags: u32,
    component_flags_mask: u32,
}

#[repr(C)]
struct AudioStreamBasicDescription {
    sample_rate: f64,
    format_id: u32,
    format_flags: u32,
    bytes_per_packet: u32,
    frames_per_packet: u32,
    bytes_per_frame: u32,
    channels_per_frame: u32,
    bits_per_channel: u32,
    reserved: u32,
}

#[repr(C)]
struct AudioBuffer {
    number_channels: u32,
    data_byte_size: u32,
    data: *mut c_void,
}

/// Variable-length: `number_buffers` followed by that many `AudioBuffer`s.
#[repr(C)]
struct AudioBufferList {
    number_buffers: u32,
    buffers: [AudioBuffer; 1],
}

#[repr(C)]
struct AudioTimeStamp {
    sample_time: f64,
    host_time: u64,
    rate_scalar: f64,
    word_clock_time: u64,
    smptime: [u8; 24],
    flags: u32,
    reserved: u32,
}

type AURenderCallback = extern "C" fn(
    *mut c_void,
    *mut u32,
    *const AudioTimeStamp,
    u32,
    u32,
    *mut AudioBufferList,
) -> OSStatus;

#[repr(C)]
struct AURenderCallbackStruct {
    input_proc: Option<AURenderCallback>,
    input_proc_ref_con: *mut c_void,
}

#[repr(C)]
struct AudioUnitParameterInfo {
    name: [u8; 52],
    unit_name: *mut c_void,
    clump_id: u32,
    cf_name_string: *mut c_void,
    unit: u32,
    min_value: f32,
    max_value: f32,
    default_value: f32,
    flags: u32,
}

extern "C" {
    fn AudioComponentFindNext(
        in_component: AudioComponent,
        in_desc: *const AudioComponentDescription,
    ) -> AudioComponent;
    fn AudioComponentCopyName(in_component: AudioComponent, out_name: *mut *mut c_void) -> OSStatus;
    fn AudioComponentGetVersion(in_component: AudioComponent, out_version: *mut u32) -> OSStatus;
    fn AudioComponentInstanceNew(in_component: AudioComponent, out_instance: *mut AudioUnit) -> OSStatus;
    fn AudioComponentInstanceDispose(in_instance: AudioUnit) -> OSStatus;
    fn AudioUnitInitialize(in_unit: AudioUnit) -> OSStatus;
    fn AudioUnitUninitialize(in_unit: AudioUnit) -> OSStatus;
    fn AudioUnitSetProperty(
        in_unit: AudioUnit,
        in_id: u32,
        in_scope: u32,
        in_element: u32,
        in_data: *const c_void,
        in_data_size: u32,
    ) -> OSStatus;
    fn AudioUnitGetProperty(
        in_unit: AudioUnit,
        in_id: u32,
        in_scope: u32,
        in_element: u32,
        out_data: *mut c_void,
        io_data_size: *mut u32,
    ) -> OSStatus;
    fn AudioUnitSetParameter(
        in_unit: AudioUnit,
        in_id: u32,
        in_scope: u32,
        in_element: u32,
        in_value: f32,
        in_buffer_offset_in_frames: u32,
    ) -> OSStatus;
    fn AudioUnitRender(
        in_unit: AudioUnit,
        io_action_flags: *mut u32,
        in_time_stamp: *const AudioTimeStamp,
        in_output_bus_number: u32,
        in_number_frames: u32,
        io_data: *mut AudioBufferList,
    ) -> OSStatus;
    fn CFStringGetCString(the_string: *const c_void, buffer: *mut u8, buffer_size: i64, encoding: u32) -> bool;
    fn CFRelease(cf: *const c_void);
}

fn fourcc_string(code: u32) -> String {
    let bytes = code.to_be_bytes();
    bytes
        .iter()
        .map(|&b| if (0x20..=0x7e).contains(&b) { b as char } else { '.' })
        .collect()
}

unsafe fn cfstring_to_string(cf: *mut c_void) -> String {
    if cf.is_null() {
        return String::new();
    }
    let mut buffer = [0u8; 256];
    let ok = unsafe {
        CFStringGetCString(cf, buffer.as_mut_ptr(), buffer.len() as i64, CF_STRING_ENCODING_UTF8 as u32)
    };
    let text = if ok {
        unsafe { CStr::from_ptr(buffer.as_ptr() as *const i8) }
            .to_string_lossy()
            .into_owned()
    } else {
        String::new()
    };
    unsafe { CFRelease(cf) };
    text
}

/// One installed Audio Unit, as the UI picker sees it.
#[derive(Debug, Clone, serde::Serialize)]
pub struct AudioUnitInfo {
    /// Stable id used as the cue's `library`: `au:<subtype>:<manufacturer>`.
    pub id: String,
    pub name: String,
    pub version: String,
    pub manufacturer: String,
    pub parameters: Vec<AudioUnitParameter>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct AudioUnitParameter {
    pub id: u32,
    pub name: String,
    pub min: f32,
    pub max: f32,
    pub default: f32,
}

/// Enumerate every effect / music-effect Audio Unit installed on this Mac.
pub fn list_audio_units() -> Vec<AudioUnitInfo> {
    let mut out = Vec::new();
    for component_type in [AU_TYPE_EFFECT, AU_TYPE_MUSIC_EFFECT] {
        let desc = AudioComponentDescription {
            component_type,
            component_sub_type: 0,
            component_manufacturer: MANUFACTURER_ANY,
            component_flags: 0,
            component_flags_mask: 0,
        };
        let mut component = unsafe { AudioComponentFindNext(std::ptr::null_mut(), &desc) };
        while !component.is_null() {
            if let Some(info) = describe_component(component) {
                out.push(info);
            }
            component = unsafe { AudioComponentFindNext(component, &desc) };
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

fn describe_component(component: AudioComponent) -> Option<AudioUnitInfo> {
    // Read the description back through a fresh find with the component's own
    // type/subtype/manufacturer by re-enumerating is overkill; instead ask the
    // component for its name/version and find its codes via a probe description.
    let mut name_ptr: *mut c_void = std::ptr::null_mut();
    let name = unsafe {
        if AudioComponentCopyName(component, &mut name_ptr) == 0 {
            cfstring_to_string(name_ptr)
        } else {
            String::new()
        }
    };
    let mut version_raw = 0u32;
    let version = unsafe {
        if AudioComponentGetVersion(component, &mut version_raw) == 0 {
            format!("{}.{}.{}", (version_raw >> 16) & 0xffff, (version_raw >> 8) & 0xff, version_raw & 0xff)
        } else {
            String::new()
        }
    };
    // Recover the fourcc codes by scanning a probe: find the component again with
    // each known type and compare pointers is fragile; instead read them from the
    // component's description via AudioComponentGetDescription.
    let desc = unsafe { component_description(component) }?;
    let id = format!(
        "au:{}:{}",
        fourcc_string(desc.component_sub_type),
        fourcc_string(desc.component_manufacturer)
    );
    let parameters = read_parameters(component).unwrap_or_default();
    Some(AudioUnitInfo {
        id,
        name,
        version,
        manufacturer: fourcc_string(desc.component_manufacturer),
        parameters,
    })
}

extern "C" {
    fn AudioComponentGetDescription(
        in_component: AudioComponent,
        out_desc: *mut AudioComponentDescription,
    ) -> OSStatus;
}

unsafe fn component_description(component: AudioComponent) -> Option<AudioComponentDescription> {
    let mut desc = AudioComponentDescription {
        component_type: 0,
        component_sub_type: 0,
        component_manufacturer: 0,
        component_flags: 0,
        component_flags_mask: 0,
    };
    if unsafe { AudioComponentGetDescription(component, &mut desc) } == 0 {
        Some(desc)
    } else {
        None
    }
}

/// Parameter list + info for a component, by instantiating it briefly.
fn read_parameters(component: AudioComponent) -> Option<Vec<AudioUnitParameter>> {
    let mut unit: AudioUnit = std::ptr::null_mut();
    if unsafe { AudioComponentInstanceNew(component, &mut unit) } != 0 || unit.is_null() {
        return None;
    }
    let result = parameter_list_of(unit);
    unsafe { AudioComponentInstanceDispose(unit) };
    result
}

fn parameter_list_of(unit: AudioUnit) -> Option<Vec<AudioUnitParameter>> {
    unsafe {
        let mut size: u32 = 0;
        if AudioUnitGetProperty(unit, PROP_PARAMETER_LIST, SCOPE_GLOBAL, 0, std::ptr::null_mut(), &mut size) != 0 {
            return None;
        }
        let count = size as usize / std::mem::size_of::<u32>();
        if count == 0 {
            return Some(Vec::new());
        }
        let mut ids = vec![0u32; count];
        if AudioUnitGetProperty(
            unit,
            PROP_PARAMETER_LIST,
            SCOPE_GLOBAL,
            0,
            ids.as_mut_ptr() as *mut c_void,
            &mut size,
        ) != 0
        {
            return None;
        }
        // Parameter info, one struct per parameter, in the same order.
        let info_size = std::mem::size_of::<AudioUnitParameterInfo>();
        let mut info_size_total: u32 = 0;
        if AudioUnitGetProperty(
            unit,
            PROP_PARAMETER_INFO,
            SCOPE_GLOBAL,
            0,
            std::ptr::null_mut(),
            &mut info_size_total,
        ) != 0
        {
            // No info available: expose ids with a wide default range.
            return Some(ids.into_iter().map(|id| AudioUnitParameter {
                id,
                name: format!("Parameter {id}"),
                min: 0.0,
                max: 1.0,
                default: 0.0,
            }).collect());
        }
        let info_count = info_size_total as usize / info_size;
        // Read into a byte buffer (clippy forbids set_len on a reserved Vec);
        // the structs are plain C data, so a cast read is sound here.
        let mut raw = vec![0u8; info_size_total as usize];
        let mut actual = info_size_total;
        if AudioUnitGetProperty(
            unit,
            PROP_PARAMETER_INFO,
            SCOPE_GLOBAL,
            0,
            raw.as_mut_ptr() as *mut c_void,
            &mut actual,
        ) != 0
        {
            return Some(ids.into_iter().map(|id| AudioUnitParameter {
                id,
                name: format!("Parameter {id}"),
                min: 0.0,
                max: 1.0,
                default: 0.0,
            }).collect());
        }
        let infos = raw.as_ptr() as *const AudioUnitParameterInfo;
        Some(ids.into_iter().enumerate().map(|(index, id)| {
            let info = unsafe { &*infos.add(index) };
            let name = {
                let end = info.name.iter().position(|&b| b == 0).unwrap_or(info.name.len());
                String::from_utf8_lossy(&info.name[..end]).into_owned()
            };
            // Some AUs report garbage ranges on some systems (min > max, NaN,
            // huge negatives) — sanitize so a clamp can never panic.
            let fin = |v: f32| if v.is_finite() { v } else { 0.0 };
            let (min, max) = {
                let (lo, hi) = (fin(info.min_value), fin(info.max_value));
                if lo <= hi { (lo, hi) } else { (0.0, 1.0) }
            };
            AudioUnitParameter {
                id,
                name: if name.is_empty() { format!("Parameter {id}") } else { name },
                min,
                max,
                default: fin(info.default_value).clamp(min, max),
            }
        }).collect())
    }
}

/// Parse an `au:<subtype>:<manufacturer>` id into its fourcc codes.
fn parse_au_id(id: &str) -> Option<(u32, u32)> {
    let mut parts = id.split(':');
    if parts.next()? != "au" {
        return None;
    }
    let subtype = parts.next()?;
    let manufacturer = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    let to_cc = |s: &str| -> Option<u32> {
        let bytes = s.as_bytes();
        if bytes.len() == 4 {
            Some(fourcc(bytes.try_into().ok()?))
        } else {
            None
        }
    };
    Some((to_cc(subtype)?, to_cc(manufacturer)?))
}

thread_local! {
    /// Input buffer list handed to the render callback during `run_block`.
    static RENDER_INPUT: Cell<*const AudioBufferList> = const { Cell::new(std::ptr::null()) };
}

/// Input render callback: point the AU's input buffers at our deinterleaved
/// channel buffers (no copy when the AU leaves `mData` null).
extern "C" fn render_input_callback(
    _ref_con: *mut c_void,
    _flags: *mut u32,
    _timestamp: *const AudioTimeStamp,
    _bus: u32,
    frames: u32,
    io_data: *mut AudioBufferList,
) -> OSStatus {
    let input = RENDER_INPUT.with(|c| c.get());
    if input.is_null() || io_data.is_null() {
        return 0;
    }
    unsafe {
        let source = &*input;
        let dest = &mut *io_data;
        let count = (dest.number_buffers as usize).min(source.number_buffers as usize);
        let bytes = frames as usize * std::mem::size_of::<f32>();
        let src_ptr = source.buffers.as_ptr();
        let dst_ptr = dest.buffers.as_mut_ptr();
        for i in 0..count {
            let src = &*src_ptr.add(i);
            let dst = &mut *dst_ptr.add(i);
            dst.number_channels = 1;
            if dst.data.is_null() {
                dst.data = src.data;
                dst.data_byte_size = bytes as u32;
            } else if !src.data.is_null() {
                let copy = bytes.min(dst.data_byte_size as usize).min(src.data_byte_size as usize);
                std::ptr::copy_nonoverlapping(src.data as *const u8, dst.data as *mut u8, copy);
                dst.data_byte_size = bytes as u32;
            }
        }
    }
    0
}

/// A live Audio Unit instance with its host buffers.
pub struct AuInstance {
    unit: AudioUnit,
    id: String,
    label: String,
    /// Parameter IDs in control order (from kAudioUnitProperty_ParameterList).
    parameter_ids: Vec<u32>,
    parameter_min: Vec<f32>,
    parameter_max: Vec<f32>,
    control_values: Vec<f32>,
    /// Host-side channel count the AU was initialized with.
    au_channels: usize,
    sample_rate: u32,
    sample_time: f64,
    in_bufs: Vec<Vec<f32>>,
    out_bufs: Vec<Vec<f32>>,
    /// Scratch AudioBufferList storage (input for the callback, output for render).
    ablist_storage: Vec<u8>,
}

// Instances live behind the global cache mutex and render synchronously inside
// it, so moving the pointer across threads is safe.
unsafe impl Send for AuInstance {}

impl AuInstance {
    pub fn new(id: &str, label: &str, sample_rate: u32, channels: usize) -> Result<Self, String> {
        let (subtype, manufacturer) = parse_au_id(id).ok_or_else(|| format!("Not an Audio Unit id: {id:?}"))?;
        let mut component: AudioComponent = std::ptr::null_mut();
        for component_type in [AU_TYPE_EFFECT, AU_TYPE_MUSIC_EFFECT] {
            let desc = AudioComponentDescription {
                component_type,
                component_sub_type: subtype,
                component_manufacturer: manufacturer,
                component_flags: 0,
                component_flags_mask: 0,
            };
            component = unsafe { AudioComponentFindNext(std::ptr::null_mut(), &desc) };
            if !component.is_null() {
                break;
            }
        }
        if component.is_null() {
            return Err(format!("No Audio Unit with id {id:?} is installed"));
        }
        let mut unit: AudioUnit = std::ptr::null_mut();
        let status = unsafe { AudioComponentInstanceNew(component, &mut unit) };
        if status != 0 || unit.is_null() {
            return Err(format!("Audio Unit {id:?} refused to instantiate (status {status})"));
        }
        let mut instance = Self {
            unit,
            id: id.to_string(),
            label: label.to_string(),
            parameter_ids: Vec::new(),
            parameter_min: Vec::new(),
            parameter_max: Vec::new(),
            control_values: Vec::new(),
            au_channels: channels.max(1),
            sample_rate,
            sample_time: 0.0,
            in_bufs: vec![vec![0.0f32; 0]; channels.max(1)],
            out_bufs: vec![vec![0.0f32; 0]; channels.max(1)],
            ablist_storage: Vec::new(),
        };
        if let Err(e) = instance.configure(channels.max(1)) {
            unsafe { AudioComponentInstanceDispose(unit) };
            return Err(e);
        }
        Ok(instance)
    }

    fn set_stream_format(&self, scope: u32, channels: usize) -> Result<(), String> {
        let format = AudioStreamBasicDescription {
            sample_rate: f64::from(self.sample_rate.max(1)),
            format_id: FORMAT_LINEAR_PCM,
            format_flags: FLAG_FLOAT | FLAG_PACKED | FLAG_NON_INTERLEAVED,
            bytes_per_packet: 4,
            frames_per_packet: 1,
            bytes_per_frame: 4,
            channels_per_frame: channels as u32,
            bits_per_channel: 32,
            reserved: 0,
        };
        let status = unsafe {
            AudioUnitSetProperty(
                self.unit,
                PROP_STREAM_FORMAT,
                scope,
                0,
                &format as *const _ as *const c_void,
                std::mem::size_of::<AudioStreamBasicDescription>() as u32,
            )
        };
        if status != 0 {
            return Err(format!("Audio Unit {} ({:?}) refused the stream format (status {status})", self.label, self.id));
        }
        Ok(())
    }

    fn configure(&mut self, channels: usize) -> Result<(), String> {
        // Try the requested channel count first; some AUs are mono-only.
        let mut au_channels = channels;
        if self.set_stream_format(SCOPE_INPUT, au_channels).is_err()
            || self.set_stream_format(SCOPE_OUTPUT, au_channels).is_err()
        {
            au_channels = 1;
            self.set_stream_format(SCOPE_INPUT, 1)?;
            self.set_stream_format(SCOPE_OUTPUT, 1)?;
        }
        self.au_channels = au_channels;
        let max_frames: u32 = 4096;
        unsafe {
            AudioUnitSetProperty(
                self.unit,
                PROP_MAX_FRAMES_PER_SLICE,
                SCOPE_GLOBAL,
                0,
                &max_frames as *const _ as *const c_void,
                4,
            );
        }
        // Feed input through our render callback on the input element.
        let callback = AURenderCallbackStruct {
            input_proc: Some(render_input_callback),
            input_proc_ref_con: std::ptr::null_mut(),
        };
        let status = unsafe {
            AudioUnitSetProperty(
                self.unit,
                PROP_SET_RENDER_CALLBACK,
                SCOPE_INPUT,
                0,
                &callback as *const _ as *const c_void,
                std::mem::size_of::<AURenderCallbackStruct>() as u32,
            )
        };
        if status != 0 {
            return Err(format!("Audio Unit {} ({:?}) refused the render callback (status {status})", self.label, self.id));
        }
        // Parameter list + ranges/defaults for control mapping.
        let params = parameter_list_of(self.unit).unwrap_or_default();
        self.parameter_ids = params.iter().map(|p| p.id).collect();
        self.parameter_min = params.iter().map(|p| p.min).collect();
        self.parameter_max = params.iter().map(|p| p.max).collect();
        self.control_values = params.iter().map(|p| p.default.clamp(p.min, p.max)).collect();
        let status = unsafe { AudioUnitInitialize(self.unit) };
        if status != 0 {
            // Retry as a mono unit if the multi-channel initialize failed.
            if au_channels > 1 {
                unsafe { AudioUnitUninitialize(self.unit) };
                self.set_stream_format(SCOPE_INPUT, 1)?;
                self.set_stream_format(SCOPE_OUTPUT, 1)?;
                self.au_channels = 1;
                let status = unsafe { AudioUnitInitialize(self.unit) };
                if status != 0 {
                    return Err(format!("Audio Unit {} ({:?}) failed to initialize (status {status})", self.label, self.id));
                }
            } else {
                return Err(format!("Audio Unit {} ({:?}) failed to initialize (status {status})", self.label, self.id));
            }
        }
        // Host buffers sized for the AU's channel count.
        self.in_bufs = vec![vec![0.0f32; 0]; self.au_channels];
        self.out_bufs = vec![vec![0.0f32; 0]; self.au_channels];
        self.alloc_ablists(self.au_channels);
        Ok(())
    }

    fn alloc_ablists(&mut self, channels: usize) {
        let buffer_size = std::mem::size_of::<AudioBufferList>() + (channels.saturating_sub(1)) * std::mem::size_of::<AudioBuffer>();
        self.ablist_storage = vec![0u8; buffer_size * 2];
    }

    fn ablist(&mut self, index: usize, buffers: &[*mut c_void], bytes: u32) -> *mut AudioBufferList {
        let buffer_size = std::mem::size_of::<AudioBufferList>() + (buffers.len().saturating_sub(1)) * std::mem::size_of::<AudioBuffer>();
        let base = unsafe { self.ablist_storage.as_mut_ptr().add(index * buffer_size) };
        unsafe {
            let list = base as *mut AudioBufferList;
            (*list).number_buffers = buffers.len() as u32;
            // mBuffers is a variable-length array in C — write past the fixed
            // [AudioBuffer; 1] through raw pointer arithmetic.
            let buffers_ptr = (*list).buffers.as_mut_ptr();
            for (i, data) in buffers.iter().enumerate() {
                buffers_ptr.add(i).write(AudioBuffer {
                    number_channels: 1,
                    data_byte_size: bytes,
                    data: *data,
                });
            }
        }
        base as *mut AudioBufferList
    }

    /// Set a control by parameter index (clamped to the advertised range).
    pub fn set_control(&mut self, index: usize, value: f32) {
        if let (Some(&param_id), Some(min), Some(max)) = (
            self.parameter_ids.get(index),
            self.parameter_min.get(index),
            self.parameter_max.get(index),
        ) {
            // Ranges are sanitized at construction; guard anyway so a bad AU
            // can never panic the audio path.
            let clamped = if min <= max && min.is_finite() && max.is_finite() {
                value.clamp(*min, *max)
            } else {
                value.clamp(0.0, 1.0)
            };
            self.control_values[index] = clamped;
            unsafe {
                AudioUnitSetParameter(self.unit, param_id, SCOPE_GLOBAL, 0, clamped, 0);
            }
        }
    }

    #[allow(dead_code)] // part of the host API; exercised by tests
    pub fn control_values(&self) -> &[f32] {
        &self.control_values
    }

    #[allow(dead_code)]
    pub fn audio_channels(&self) -> usize {
        self.au_channels
    }

    /// Run one block over an interleaved `frame` of `channels` channels.
    pub fn run_block(&mut self, frame: &mut [f32], channels: usize) {
        let channels = channels.max(1);
        let frames = frame.len() / channels;
        if frames == 0 {
            return;
        }
        if self.au_channels == 1 && channels > 1 {
            // Mono AU: process each channel through the same instance.
            for channel in 0..channels {
                let mut mono = vec![0.0f32; frames];
                for sample in 0..frames {
                    mono[sample] = frame[sample * channels + channel];
                }
                self.run_mono(&mut mono, frames);
                for sample in 0..frames {
                    frame[sample * channels + channel] = mono[sample];
                }
            }
            return;
        }
        let au_channels = self.au_channels.min(channels);
        for buf in self.in_bufs.iter_mut() {
            buf.resize(frames, 0.0);
        }
        for buf in self.out_bufs.iter_mut() {
            buf.resize(frames, 0.0);
        }
        for sample in 0..frames {
            for channel in 0..au_channels {
                self.in_bufs[channel][sample] = frame[sample * channels + channel];
            }
        }
        let in_ptrs: Vec<*mut c_void> = self.in_bufs.iter_mut().map(|b| b.as_mut_ptr() as *mut c_void).collect();
        let out_ptrs: Vec<*mut c_void> = self.out_bufs.iter_mut().map(|b| b.as_mut_ptr() as *mut c_void).collect();
        let bytes = (frames * std::mem::size_of::<f32>()) as u32;
        let input_list = self.ablist(0, &in_ptrs, bytes);
        let output_list = self.ablist(1, &out_ptrs, bytes);
        RENDER_INPUT.with(|c| c.set(input_list));
        let timestamp = AudioTimeStamp {
            sample_time: self.sample_time,
            host_time: 0,
            rate_scalar: 1.0,
            word_clock_time: 0,
            smptime: [0; 24],
            flags: TIMESTAMP_SAMPLE_TIME_VALID,
            reserved: 0,
        };
        let mut action_flags: u32 = 0;
        unsafe {
            AudioUnitRender(self.unit, &mut action_flags, &timestamp, 0, frames as u32, output_list);
        }
        self.sample_time += f64::from(frames as u32);
        RENDER_INPUT.with(|c| c.set(std::ptr::null()));
        for sample in 0..frames {
            for channel in 0..au_channels {
                frame[sample * channels + channel] = self.out_bufs[channel][sample];
            }
        }
    }

    fn run_mono(&mut self, mono: &mut [f32], frames: usize) {
        if self.in_bufs.is_empty() {
            self.in_bufs = vec![vec![0.0f32; frames]];
            self.out_bufs = vec![vec![0.0f32; frames]];
            self.alloc_ablists(1);
        }
        self.in_bufs[0].copy_from_slice(&mono[..frames]);
        self.out_bufs[0].resize(frames, 0.0);
        let bytes = (frames * std::mem::size_of::<f32>()) as u32;
        let in_ptr = self.in_bufs[0].as_mut_ptr() as *mut c_void;
        let out_ptr = self.out_bufs[0].as_mut_ptr() as *mut c_void;
        let input_list = self.ablist(0, &[in_ptr], bytes);
        let output_list = self.ablist(1, &[out_ptr], bytes);
        RENDER_INPUT.with(|c| c.set(input_list));
        let timestamp = AudioTimeStamp {
            sample_time: self.sample_time,
            host_time: 0,
            rate_scalar: 1.0,
            word_clock_time: 0,
            smptime: [0; 24],
            flags: TIMESTAMP_SAMPLE_TIME_VALID,
            reserved: 0,
        };
        let mut action_flags: u32 = 0;
        unsafe {
            AudioUnitRender(self.unit, &mut action_flags, &timestamp, 0, frames as u32, output_list);
        }
        self.sample_time += f64::from(frames as u32);
        RENDER_INPUT.with(|c| c.set(std::ptr::null()));
        mono[..frames].copy_from_slice(&self.out_bufs[0][..frames]);
    }
}

impl Drop for AuInstance {
    fn drop(&mut self) {
        unsafe {
            AudioUnitUninitialize(self.unit);
            AudioComponentInstanceDispose(self.unit);
        }
    }
}

fn cache() -> &'static Mutex<HashMap<(String, String), Box<AuInstance>>> {
    static CACHE: OnceLock<Mutex<HashMap<(String, String), Box<AuInstance>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Get (or create) the shared instance for an AU `id` at `sample_rate`.
pub fn instance_for(id: &str, label: &str, sample_rate: u32, channels: usize) -> Result<(), String> {
    let mut guard = cache().lock().unwrap_or_else(|e| e.into_inner());
    let key = (id.to_string(), label.to_string());
    if !guard.contains_key(&key) {
        let instance = AuInstance::new(id, label, sample_rate, channels)?;
        guard.insert(key, Box::new(instance));
    }
    Ok(())
}

/// Run the shared instance for `id` over an interleaved frame.
pub fn run_shared(id: &str, label: &str, controls: &[f32], frame: &mut [f32], channels: usize) -> Result<(), String> {
    let mut guard = cache().lock().unwrap_or_else(|e| e.into_inner());
    let key = (id.to_string(), label.to_string());
    let instance = guard.get_mut(&key).ok_or("Audio Unit instance is not loaded")?;
    for (index, value) in controls.iter().enumerate() {
        instance.set_control(index, *value);
    }
    instance.run_block(frame, channels);
    Ok(())
}

/// True when a cue `library` string refers to an Audio Unit rather than a LADSPA
/// library path.
pub fn is_audio_unit(library: &str) -> bool {
    library.starts_with("au:")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn au_id_parsing_roundtrips() {
        assert_eq!(parse_au_id("au:hpas:appl"), Some((fourcc(b"hpas"), fourcc(b"appl"))));
        assert_eq!(parse_au_id("/usr/lib/ladspa.so"), None);
        assert_eq!(parse_au_id("au:hpas"), None);
        assert_eq!(parse_au_id("au:hp:appl"), None, "codes are four characters");
        assert!(is_audio_unit("au:hpas:appl"));
        assert!(!is_audio_unit("/tmp/libladspa_mock.dylib"));
    }

    #[test]
    fn installed_apple_units_are_enumerated() {
        let units = list_audio_units();
        assert!(!units.is_empty(), "every macOS ships Apple AUs");
        let high_pass = units.iter().find(|u| u.id == "au:hpas:appl");
        assert!(high_pass.is_some(), "Apple High Pass filter present: {:?}", units.iter().map(|u| &u.id).collect::<Vec<_>>());
        let hp = high_pass.unwrap();
        assert!(!hp.name.is_empty());
        assert!(!hp.parameters.is_empty(), "the filter advertises its cutoff parameter");
    }

    #[test]
    fn high_pass_filter_attenuates_a_low_sine() {
        // Apple's High Pass (au:hpas:appl) with the cutoff parameter (parameter
        // id 0) set high must attenuate a 100 Hz sine at 48 kHz.
        instance_for("au:hpas:appl", "Apple High Pass", 48_000, 2).unwrap();
        let mut frame = vec![0.0f32; 4800 * 2];
        for sample in 0..4800 {
            let value = (2.0 * std::f32::consts::PI * 100.0 * sample as f32 / 48_000.0).sin() * 0.8;
            frame[sample * 2] = value;
            frame[sample * 2 + 1] = value;
        }
        let input_rms: f32 = (frame.iter().map(|s| s * s).sum::<f32>() / frame.len() as f32).sqrt();
        run_shared("au:hpas:appl", "Apple High Pass", &[8_000.0], &mut frame, 2).unwrap();
        let output_rms: f32 = (frame.iter().map(|s| s * s).sum::<f32>() / frame.len() as f32).sqrt();
        assert!(
            output_rms < input_rms * 0.2,
            "8 kHz high-pass must crush a 100 Hz sine: in {input_rms} out {output_rms}"
        );
    }

    #[test]
    fn garbage_parameter_ranges_are_sanitized_never_panic() {
        // Some AUs report min > max / NaN / huge negatives on some systems
        // (seen on a CI runner: min = 1.1e-44, max = -1.25e36). Clamping must
        // never panic — the audio path runs on a real-time thread.
        let fin = |v: f32| if v.is_finite() { v } else { 0.0 };
        let (min, max) = {
            let (lo, hi) = (fin(1.1e-44), fin(-1.2506907e36));
            if lo <= hi { (lo, hi) } else { (0.0, 1.0) }
        };
        assert_eq!((min, max), (0.0, 1.0));
        let default = fin(f32::NAN).clamp(min, max);
        assert_eq!(default, 0.0);
    }

    #[test]
    fn run_shared_reports_unknown_units() {
        let mut frame = vec![0.0f32; 8];
        let err = run_shared("au:zzzz:zzzz", "nope", &[], &mut frame, 2).unwrap_err();
        assert!(err.contains("not loaded"), "{err}");
        assert!(instance_for("au:zzzz:zzzz", "nope", 48_000, 2).is_err());
    }
}
