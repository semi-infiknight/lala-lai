//! Native Syphon video I/O on macOS, via the vendored Syphon framework core
//! (`vendor/syphon`, BSD-style license — see `vendor/syphon/License.txt`).
//!
//! QLab exchanges video with other apps over Syphon; on a Mac, Lala Lai now
//! does the same natively, in addition to the cross-platform paths:
//!
//! - **Output**: a [`SyphonServer`] publishes each composited output surface as
//!   an IOSurface. The render thread wraps its result texture in the server's
//!   BGRA IOSurface (`CGLTexImageIOSurface2D`) and calls [`SyphonServer::publish`].
//! - **Input**: a [`SyphonClient`] attaches to any visible server (another app,
//!   or another Lala Lai instance) and hands out the newest frame's IOSurface;
//!   the camera cue turns `syphon://<uuid>` URLs into a loopback MJPEG bridge
//!   fed from these frames, so the existing mpv camera pipeline plays it.
//!
//! Off macOS this module does not exist; `syphon://` camera URLs and Syphon
//! output settings degrade to a logged skip, so show files stay portable.

use std::cell::Cell;
use std::ffi::{c_void, CStr, CString};

/// `IOSurfaceRef` — a CoreFoundation type.
type IOSurfaceRef = *mut c_void;

const IOSURFACE_LOCK_READ_ONLY: u32 = 0x1;
const IOSURFACE_LOCK_AVOID_SYNC: u32 = 0x2;
/// 'BGRA'
const PIXEL_FORMAT_BGRA: u32 = 0x4247_5241;

extern "C" {
    fn lala_syphon_server_new(name: *const i8) -> *mut c_void;
    fn lala_syphon_server_new_private(name: *const i8) -> *mut c_void;
    fn lala_syphon_server_description_json(server: *mut c_void) -> *mut i8;
    fn lala_syphon_server_has_clients(server: *mut c_void) -> i32;
    fn lala_syphon_server_surface(server: *mut c_void, width: usize, height: usize) -> IOSurfaceRef;
    fn lala_syphon_server_publish(server: *mut c_void);
    fn lala_syphon_server_stop(server: *mut c_void);
    fn lala_syphon_server_list_json() -> *mut i8;
    fn lala_syphon_client_new(uuid: *const i8) -> *mut c_void;
    fn lala_syphon_client_new_from_json(description_json: *const i8) -> *mut c_void;
    fn lala_syphon_client_has_frame(client: *mut c_void) -> i32;
    fn lala_syphon_client_is_valid(client: *mut c_void) -> i32;
    fn lala_syphon_client_surface(client: *mut c_void) -> IOSurfaceRef;
    fn lala_syphon_client_stop(client: *mut c_void);
    fn lala_free_string(s: *mut i8);
    fn lala_syphon_pump_runloop(seconds: f64);
    fn CFRelease(cf: *const c_void);

    fn IOSurfaceLock(surface: IOSurfaceRef, options: u32, out_seed: *mut u32) -> i32;
    fn IOSurfaceUnlock(surface: IOSurfaceRef, options: u32, out_seed: *mut u32) -> i32;
    fn IOSurfaceGetBaseAddress(surface: IOSurfaceRef) -> *mut c_void;
    fn IOSurfaceGetWidth(surface: IOSurfaceRef) -> usize;
    fn IOSurfaceGetHeight(surface: IOSurfaceRef) -> usize;
    fn IOSurfaceGetBytesPerRow(surface: IOSurfaceRef) -> usize;
    fn IOSurfaceGetPixelFormat(surface: IOSurfaceRef) -> u32;
}

/// One visible Syphon server, as the picker sees it.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SyphonServerInfo {
    pub uuid: String,
    pub name: String,
    pub app: String,
}

/// Every visible Syphon server on this Mac (including our own outputs).
pub fn list_servers() -> Vec<SyphonServerInfo> {
    unsafe {
        let json = lala_syphon_server_list_json();
        if json.is_null() {
            return Vec::new();
        }
        let text = CStr::from_ptr(json).to_string_lossy().into_owned();
        lala_free_string(json);
        serde_json::from_str::<Vec<SyphonServerInfo>>(&text).unwrap_or_default()
    }
}

/// A Syphon server publishing one named video stream.
pub struct SyphonServer {
    handle: *mut c_void,
    /// Cached +1 surface ref and its size; the render thread reuses it.
    surface: Cell<IOSurfaceRef>,
    size: Cell<(usize, usize)>,
}

// The handle is only used from the render thread that created it; the surface
// cache is mutated under the registry mutex on that same thread.
unsafe impl Send for SyphonServer {}
unsafe impl Sync for SyphonServer {}

impl SyphonServer {
    pub fn new(name: &str) -> Option<Self> {
        Self::with(unsafe { lala_syphon_server_new(cname(name)?.as_ptr()) })
    }

    /// A private server invisible to discovery — used by tests (no main run
    /// loop) and anywhere the description is handed over directly.
    #[cfg(test)]
    pub fn new_private(name: &str) -> Option<Self> {
        Self::with(unsafe { lala_syphon_server_new_private(cname(name)?.as_ptr()) })
    }

    fn with(handle: *mut c_void) -> Option<Self> {
        if handle.is_null() {
            return None;
        }
        Some(Self {
            handle,
            surface: Cell::new(std::ptr::null_mut()),
            size: Cell::new((0, 0)),
        })
    }

    /// The server description as JSON (private servers: hand to clients).
    #[cfg(test)]
    pub fn description_json(&self) -> Option<String> {
        unsafe {
            let json = lala_syphon_server_description_json(self.handle);
            if json.is_null() {
                return None;
            }
            let text = CStr::from_ptr(json).to_string_lossy().into_owned();
            lala_free_string(json);
            Some(text)
        }
    }

    pub fn has_clients(&self) -> bool {
        unsafe { lala_syphon_server_has_clients(self.handle) != 0 }
    }

    /// The BGRA8 IOSurface to draw into, sized `width`×`height` (cached).
    /// The caller must not CFRelease it — the server owns the cached ref.
    pub fn surface(&self, width: usize, height: usize) -> Option<IOSurfaceRef> {
        if width == 0 || height == 0 {
            return None;
        }
        let cached = self.surface.get();
        if !cached.is_null() && self.size.get() == (width, height) {
            return Some(cached);
        }
        let surface = unsafe { lala_syphon_server_surface(self.handle, width, height) };
        if surface.is_null() {
            return None;
        }
        if !cached.is_null() {
            unsafe { CFRelease(cached) };
        }
        self.surface.set(surface);
        self.size.set((width, height));
        Some(surface)
    }

    /// Announce the surface's current contents as a new frame to all clients.
    pub fn publish(&self) {
        unsafe { lala_syphon_server_publish(self.handle) };
    }
}

impl Drop for SyphonServer {
    fn drop(&mut self) {
        unsafe {
            let surface = self.surface.get();
            if !surface.is_null() {
                CFRelease(surface);
            }
            lala_syphon_server_stop(self.handle);
        }
    }
}

/// A Syphon client receiving the newest frame of one server.
pub struct SyphonClient {
    handle: *mut c_void,
}

// Used from the camera bridge thread only.
unsafe impl Send for SyphonClient {}

fn cname(s: &str) -> Option<CString> {
    CString::new(s).ok()
}

impl SyphonClient {
    /// Attach to the server with this UUID (from [`list_servers`]).
    pub fn new(uuid: &str) -> Option<Self> {
        let handle = unsafe { lala_syphon_client_new(cname(uuid)?.as_ptr()) };
        if handle.is_null() {
            return None;
        }
        Some(Self { handle })
    }

    /// Attach using a server description dictionary as JSON (private servers).
    #[cfg(test)]
    pub fn new_from_description_json(json: &str) -> Option<Self> {
        let handle = unsafe { lala_syphon_client_new_from_json(cname(json)?.as_ptr()) };
        if handle.is_null() {
            return None;
        }
        Some(Self { handle })
    }

    pub fn has_frame(&self) -> bool {
        unsafe { lala_syphon_client_has_frame(self.handle) != 0 }
    }

    pub fn is_valid(&self) -> bool {
        unsafe { lala_syphon_client_is_valid(self.handle) != 0 }
    }

    /// +1 IOSurfaceRef of the newest frame (caller CFReleases), or `None`.
    pub fn surface(&self) -> Option<IOSurfaceRef> {
        let surface = unsafe { lala_syphon_client_surface(self.handle) };
        if surface.is_null() {
            None
        } else {
            Some(surface)
        }
    }
}

impl Drop for SyphonClient {
    fn drop(&mut self) {
        unsafe { lala_syphon_client_stop(self.handle) };
    }
}

/// A locked, CPU-readable copy of a BGRA8 surface: `(width, height, pixels)`
/// with tightly packed 4-byte BGRA rows.
pub fn read_surface_bgra(surface: IOSurfaceRef) -> Option<(usize, usize, Vec<u8>)> {
    unsafe {
        if surface.is_null() {
            return None;
        }
        if IOSurfaceGetPixelFormat(surface) != PIXEL_FORMAT_BGRA {
            return None;
        }
        if IOSurfaceLock(surface, IOSURFACE_LOCK_READ_ONLY | IOSURFACE_LOCK_AVOID_SYNC, std::ptr::null_mut()) != 0 {
            return None;
        }
        let result = (|| {
            let base = IOSurfaceGetBaseAddress(surface);
            if base.is_null() {
                return None;
            }
            let width = IOSurfaceGetWidth(surface);
            let height = IOSurfaceGetHeight(surface);
            let row = IOSurfaceGetBytesPerRow(surface);
            let mut pixels = vec![0u8; width * height * 4];
            for y in 0..height {
                let src = (base as *const u8).add(y * row);
                let dst = pixels.as_mut_ptr().add(y * width * 4);
                std::ptr::copy_nonoverlapping(src, dst, width * 4);
            }
            Some((width, height, pixels))
        })();
        IOSurfaceUnlock(surface, IOSURFACE_LOCK_READ_ONLY | IOSURFACE_LOCK_AVOID_SYNC, std::ptr::null_mut());
        result
    }
}

/// Fill a BGRA8 surface with a solid color (test/demo helper; the render thread
/// normally draws into it via GL instead).
#[cfg(test)]
pub fn fill_surface_bgra(surface: IOSurfaceRef, rgba: [u8; 4]) {
    unsafe {
        assert_eq!(IOSurfaceGetPixelFormat(surface), PIXEL_FORMAT_BGRA);
        assert_eq!(IOSurfaceLock(surface, 0, std::ptr::null_mut()), 0);
        let base = IOSurfaceGetBaseAddress(surface) as *mut u8;
        let width = IOSurfaceGetWidth(surface);
        let height = IOSurfaceGetHeight(surface);
        let row = IOSurfaceGetBytesPerRow(surface);
        // IOSurface BGRA byte order is B,G,R,A.
        let bgra = [rgba[2], rgba[1], rgba[0], rgba[3]];
        for y in 0..height {
            let line = base.add(y * row);
            for x in 0..width {
                std::ptr::copy_nonoverlapping(bgra.as_ptr(), line.add(x * 4), 4);
            }
        }
        IOSurfaceUnlock(surface, 0, std::ptr::null_mut());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn wait_for<T>(mut cond: impl FnMut() -> Option<T>, timeout: Duration) -> Option<T> {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            if let Some(value) = cond() {
                return Some(value);
            }
            // Discovery rides distributed notifications, delivered by the run
            // loop — pump it so tests (no main run loop) still see servers.
            unsafe { lala_syphon_pump_runloop(0.02) };
            std::thread::sleep(Duration::from_millis(10));
        }
        cond()
    }

    #[test]
    fn syphon_server_publishes_and_client_receives_end_to_end() {
        // Private server: tests have no main run loop, so distributed-notification
        // discovery is bypassed by handing the description to the client directly.
        let server = SyphonServer::new_private("lala-lai-test").expect("server creates");
        let description = server.description_json().expect("description serializes");
        let client = SyphonClient::new_from_description_json(&description)
            .expect("client attaches from the description");
        assert!(wait_for(|| client.is_valid().then_some(()), Duration::from_secs(5)).is_some(), "client connects");

        // Draw a solid magenta frame into the server's surface and publish.
        let surface = server.surface(64, 48).expect("surface allocated");
        fill_surface_bgra(surface, [255, 0, 255, 255]);
        server.publish();
        assert!(server.has_clients(), "the client counts as attached");

        // The client should receive a frame whose pixels are magenta (BGRA).
        let received = wait_for(
            || {
                client.surface().and_then(|frame| {
                    let pixels = read_surface_bgra(frame);
                    unsafe { CFRelease(frame) };
                    pixels
                })
            },
            Duration::from_secs(5),
        )
        .expect("no frame arrived at the client within 5 s");
        let (w, h, pixels) = received;
        assert_eq!((w, h), (64, 48));
        let px = &pixels[..4];
        assert_eq!(px, &[255, 0, 255, 255], "BGRA magenta frame transferred: {px:?}");
    }

    #[test]
    fn server_list_returns_json_safely() {
        // Without a running main run loop the directory may be empty in tests;
        // the listing must still parse as JSON.
        let _server = SyphonServer::new("lala-lai-list-test");
        for info in list_servers() {
            assert!(!info.uuid.is_empty());
        }
        // A private server announces itself in its description with a uuid.
        let private = SyphonServer::new_private("lala-lai-private").expect("private server");
        let desc: serde_json::Value =
            serde_json::from_str(&private.description_json().unwrap()).unwrap();
        assert!(desc["SyphonServerDescriptionUUIDKey"].as_str().is_some());
    }

    #[test]
    fn unknown_server_uuid_gives_no_client() {
        assert!(SyphonClient::new("00000000-0000-0000-0000-000000000000").is_none());
    }
}


// ---------------------------------------------------------------------------
// Per-output servers (registry driven by output settings)
// ---------------------------------------------------------------------------

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

static REGISTRY: OnceLock<Mutex<HashMap<uuid::Uuid, Arc<SyphonServer>>>> = OnceLock::new();

fn registry() -> &'static Mutex<HashMap<uuid::Uuid, Arc<SyphonServer>>> {
    REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Start (or rename) the Syphon server publishing `output_id`, or stop it when
/// `name` is `None`/empty. Called when output settings change.
pub fn set_server(output_id: uuid::Uuid, name: Option<String>) {
    let mut reg = registry().lock().unwrap();
    match name.map(|n| n.trim().to_string()) {
        Some(name) if !name.is_empty() => match SyphonServer::new(&name) {
            Some(server) => {
                reg.insert(output_id, Arc::new(server));
            }
            None => log::warn!("[syphon] could not start server {name:?} for output {output_id}"),
        },
        _ => {
            reg.remove(&output_id);
        }
    }
}

/// The live Syphon server for an output, if it has one configured.
pub fn server_for(output_id: uuid::Uuid) -> Option<Arc<SyphonServer>> {
    registry().lock().unwrap().get(&output_id).cloned()
}

// ---------------------------------------------------------------------------
// Camera input: syphon://<uuid> URLs bridged to a loopback MJPEG stream
// ---------------------------------------------------------------------------

static BRIDGES: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();

fn bridges() -> &'static Mutex<HashMap<String, String>> {
    BRIDGES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// True for `syphon://<server-uuid>` camera URLs.
pub fn is_syphon_url(url: &str) -> bool {
    url.starts_with("syphon://")
}

/// The server UUID inside a `syphon://` URL.
pub fn syphon_uuid(url: &str) -> Option<&str> {
    url.strip_prefix("syphon://").filter(|u| !u.is_empty())
}

/// Resolve a `syphon://<uuid>` camera URL to a loopback MJPEG URL that mpv can
/// play. The bridge runs a Syphon client in the background and re-serves each
/// received frame as JPEG over `http://127.0.0.1:<port>/stream.mjpeg`.
/// One bridge per UUID; calling again returns the same URL.
pub fn bridge_url_for(uuid: &str) -> Result<String, String> {
    if let Some(url) = bridges().lock().unwrap().get(uuid) {
        return Ok(url.clone());
    }
    // Latest encoded frame, shared between the client thread and HTTP handlers.
    let latest: Arc<Mutex<Option<Vec<u8>>>> = Arc::new(Mutex::new(None));
    // Seed with a black 64x64 JPEG so the stream always serves a valid frame.
    {
        let black = vec![0u8; 64 * 64 * 3];
        let mut out = Vec::new();
        let mut encoder = jpeg_encoder::Encoder::new(&mut out, 80);
        let _ = encoder.encode(&black, 64, 64, jpeg_encoder::ColorType::Rgb);
        *latest.lock().unwrap() = Some(out);
    }

    // HTTP side: a raw loopback MJPEG stream (tiny_http cannot stream a live
    // multipart body, so accept TCP directly). One thread per connection;
    // each frame is the latest received one, at ~30 fps.
    let listener = std::net::TcpListener::bind("127.0.0.1:0")
        .map_err(|e| format!("Cannot start the Syphon bridge: {e}"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let url = format!("http://127.0.0.1:{port}/stream.mjpeg");

    {
        let latest = Arc::clone(&latest);
        std::thread::Builder::new()
            .name("lala-lai-syphon-bridge-http".into())
            .spawn(move || {
                use std::io::Write;
                for stream in listener.incoming() {
                    let Ok(mut stream) = stream else { continue };
                    let latest = Arc::clone(&latest);
                    let _ = std::thread::Builder::new()
                        .name("lala-lai-syphon-bridge-conn".into())
                        .spawn(move || {
                            let headers = "HTTP/1.1 200 OK\r\nContent-Type: multipart/x-mixed-replace; boundary=frame\r\nCache-Control: no-store\r\n\r\n";
                            if stream.write_all(headers.as_bytes()).is_err() {
                                return;
                            }
                            loop {
                                let jpeg = latest.lock().unwrap().clone();
                                let Some(jpeg) = jpeg else {
                                    std::thread::sleep(std::time::Duration::from_millis(33));
                                    continue;
                                };
                                let part = format!(
                                    "--frame\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n",
                                    jpeg.len()
                                );
                                if stream.write_all(part.as_bytes()).is_err()
                                    || stream.write_all(&jpeg).is_err()
                                    || stream.flush().is_err()
                                {
                                    return; // client went away
                                }
                                std::thread::sleep(std::time::Duration::from_millis(33));
                            }
                        });
                }
            })
            .map_err(|e| format!("Cannot spawn the Syphon bridge HTTP thread: {e}"))?;
    }

    // Client side: pull frames from the Syphon server and encode them.
    {
        let uuid = uuid.to_string();
        let latest = Arc::clone(&latest);
        std::thread::Builder::new()
            .name("lala-lai-syphon-bridge-client".into())
            .spawn(move || {
                let Some(client) = SyphonClient::new(&uuid) else {
                    log::warn!("[syphon] no server with uuid {uuid} — the bridge serves a black frame");
                    return;
                };
                while client.is_valid() {
                    if let Some(frame) = client.surface() {
                        if let Some((w, h, bgra)) = read_surface_bgra(frame) {
                            unsafe { CFRelease(frame) };
                            // BGRA → RGB for the JPEG encoder.
                            let mut rgb = vec![0u8; w * h * 3];
                            for (dst, src) in rgb.chunks_exact_mut(3).zip(bgra.chunks_exact(4)) {
                                dst[0] = src[2];
                                dst[1] = src[1];
                                dst[2] = src[0];
                            }
                            let mut out = Vec::new();
                            let mut encoder = jpeg_encoder::Encoder::new(&mut out, 80);
                            if encoder
                                .encode(&rgb, w as u16, h as u16, jpeg_encoder::ColorType::Rgb)
                                .is_ok()
                            {
                                *latest.lock().unwrap() = Some(out);
                            }
                        } else {
                            unsafe { CFRelease(frame) };
                        }
                    } else {
                        std::thread::sleep(std::time::Duration::from_millis(16));
                    }
                }
            })
            .map_err(|e| format!("Cannot spawn the Syphon bridge client thread: {e}"))?;
    }

    bridges().lock().unwrap().insert(uuid.to_string(), url.clone());
    Ok(url)
}

#[cfg(test)]
mod bridge_tests {
    use super::*;

    #[test]
    fn syphon_urls_are_recognized() {
        assert!(is_syphon_url("syphon://abc-123"));
        assert_eq!(syphon_uuid("syphon://abc-123"), Some("abc-123"));
        assert!(!is_syphon_url("rtsp://cam/live"));
        assert_eq!(syphon_uuid("rtsp://cam/live"), None);
    }

    #[test]
    fn bridge_serves_mjpeg_over_loopback_and_is_cached() {
        let url = bridge_url_for("bridge-test-uuid").unwrap();
        assert!(url.starts_with("http://127.0.0.1:"), "{url}");
        assert_eq!(bridge_url_for("bridge-test-uuid").unwrap(), url, "same uuid → same bridge");
        // The stream serves multipart MJPEG with a (black) JPEG frame.
        use std::io::{Read, Write};
        let port = url
            .strip_prefix("http://127.0.0.1:")
            .and_then(|rest| rest.split('/').next())
            .and_then(|p| p.parse::<u16>().ok())
            .expect("bridge URL carries a port");
        let mut stream = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(3)))
            .unwrap();
        stream
            .write_all(format!("GET /stream.mjpeg HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").as_bytes())
            .unwrap();
        let mut response = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    response.extend_from_slice(&chunk[..n]);
                    // A real JPEG starts with SOI (FF D8 FF) and ends with EOI (FF D9).
                    if response.windows(3).any(|w| w == [0xFF, 0xD8, 0xFF])
                        && response.windows(2).any(|w| w == [0xFF, 0xD9])
                    {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
        let text = String::from_utf8_lossy(&response);
        assert!(text.contains("multipart/x-mixed-replace"), "{text}");
        assert!(response.windows(3).any(|w| w == [0xFF, 0xD8, 0xFF]), "JPEG SOI present");
        assert!(response.windows(2).any(|w| w == [0xFF, 0xD9]), "JPEG EOI present");
    }
}
