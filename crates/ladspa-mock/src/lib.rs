//! A minimal LADSPA plug-in for testing the host: `mock_gain` with one audio
//! input, one audio output and one gain control — output = input * gain.

use std::ffi::{c_char, c_void};

const PORT_INPUT: i32 = 0x1;
const PORT_OUTPUT: i32 = 0x2;
const PORT_CONTROL: i32 = 0x4;
const PORT_AUDIO: i32 = 0x8;

/// Raw pointers in statics are not `Sync`; the descriptor table is immutable.
struct SyncStatic<T>(T);
unsafe impl<T> Sync for SyncStatic<T> {}

#[repr(C)]
struct PortRangeHint {
    hint_descriptor: f32,
    lower_bound: f32,
    upper_bound: f32,
}

type InstantiateFn = extern "C" fn(*const Descriptor, u32) -> *mut c_void;
type ConnectPortFn = extern "C" fn(*mut c_void, u32, *mut f32);
type SimpleFn = extern "C" fn(*mut c_void);
type RunFn = extern "C" fn(*mut c_void, u32);

#[repr(C)]
struct Descriptor {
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

struct Instance {
    ports: [*mut f32; 3],
}

extern "C" fn instantiate(_desc: *const Descriptor, _sample_rate: u32) -> *mut c_void {
    Box::into_raw(Box::new(Instance {
        ports: [std::ptr::null_mut(); 3],
    })) as *mut c_void
}

extern "C" fn connect_port(handle: *mut c_void, port: u32, data: *mut f32) {
    let instance = unsafe { &mut *(handle as *mut Instance) };
    if (port as usize) < 3 {
        instance.ports[port as usize] = data;
    }
}

extern "C" fn run(handle: *mut c_void, frames: u32) {
    let instance = unsafe { &mut *(handle as *mut Instance) };
    let (input, output, gain) = (instance.ports[0], instance.ports[1], instance.ports[2]);
    if input.is_null() || output.is_null() || gain.is_null() {
        return;
    }
    let gain = unsafe { *gain };
    let (input, output) = (input, output);
    for i in 0..frames as usize {
        unsafe { *output.add(i) = *input.add(i) * gain };
    }
}

extern "C" fn cleanup(handle: *mut c_void) {
    unsafe { drop(Box::from_raw(handle as *mut Instance)) };
}

static LABEL: &[u8] = b"mock_gain\0";
static NAME: &[u8] = b"Mock Gain (test)\0";
static MAKER: &[u8] = b"Lala Lai\0";
static COPYRIGHT: &[u8] = b"GPL-3.0-or-later\0";
static PORT_DESCRIPTORS: SyncStatic<[i32; 3]> =
    SyncStatic([PORT_INPUT | PORT_AUDIO, PORT_OUTPUT | PORT_AUDIO, PORT_INPUT | PORT_CONTROL]);
static PORT_NAMES: SyncStatic<[*const c_char; 3]> = SyncStatic([
    b"Audio In\0".as_ptr() as *const c_char,
    b"Audio Out\0".as_ptr() as *const c_char,
    b"Gain\0".as_ptr() as *const c_char,
]);
static PORT_HINTS: SyncStatic<[PortRangeHint; 3]> = SyncStatic([
    PortRangeHint { hint_descriptor: 0.0, lower_bound: 0.0, upper_bound: 0.0 },
    PortRangeHint { hint_descriptor: 0.0, lower_bound: 0.0, upper_bound: 0.0 },
    PortRangeHint { hint_descriptor: 0.0, lower_bound: 0.0, upper_bound: 8.0 },
]);

static DESCRIPTOR: SyncStatic<Descriptor> = SyncStatic(Descriptor {
    unique_id: 0x1a1a,
    label: LABEL.as_ptr() as *const c_char,
    properties: 1, // realtime
    name: NAME.as_ptr() as *const c_char,
    maker: MAKER.as_ptr() as *const c_char,
    copyright: COPYRIGHT.as_ptr() as *const c_char,
    port_count: 3,
    port_descriptors: PORT_DESCRIPTORS.0.as_ptr(),
    port_names: PORT_NAMES.0.as_ptr(),
    port_range_hints: PORT_HINTS.0.as_ptr(),
    implementation_data: std::ptr::null_mut(),
    instantiate: Some(instantiate),
    connect_port: Some(connect_port),
    activate: None,
    run: Some(run),
    run_adding: None,
    set_run_adding_gain: None,
    deactivate: None,
    cleanup: Some(cleanup),
});

#[no_mangle]
pub extern "C" fn ladspa_descriptor(index: u32) -> *const Descriptor {
    if index == 0 { &DESCRIPTOR.0 } else { std::ptr::null() }
}
