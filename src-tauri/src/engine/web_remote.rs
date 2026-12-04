//! Web remote — a browser-based operator surface for a running Lala Lai desk.
//!
//! One TCP port serves a small static single-page client over HTTP and a
//! WebSocket endpoint (`/ws`) carrying JSON. The WS protocol:
//!
//!   client → server
//!     {"type":"hello"}
//!     {"type":"action","action":"go"|"go_cue"|"stop_cue"|"pause_cue"|"resume_cue"
//!                    |"stop_all"|"hard_stop_all"|"panic_all"|"reset"|"select"|"audition",
//!      "cue_id":"..."?}
//!     {"type":"get_state"}   {"type":"ping"}
//!   server → client
//!     {"type":"welcome","app":"lala-lai","version":...}
//!     {"type":"ack","action":...,"ok":bool,"error":...?}
//!     {"type":"state","state":{...}}        (pushed when the show changes)
//!     {"type":"levels","levels":{...}}      (pushed at 4 Hz while connected)
//!     {"type":"pong"}
//!
//! Access control mirrors the OSC model: loopback peers are always allowed;
//! remote peers must appear in the OSC allowlist (exact IP, `*`, or CIDR),
//! otherwise the connection is refused during the HTTP handshake.

use std::io::{Read as _, Write};
use std::net::{IpAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::Manager as _;
use tungstenite::Message;
use tungstenite::protocol::Role;

/// Machine-level web remote config, persisted as `web-remote.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebRemoteConfig {
    /// When `false` the server is not started (or is stopped on reconfigure).
    #[serde(default)]
    pub enabled: bool,
    /// TCP port for HTTP + WebSocket. Default: 8090.
    #[serde(default = "WebRemoteConfig::default_port")]
    pub port: u16,
    /// Bind address. Default: loopback only. Set to `0.0.0.0` to expose the
    /// desk on the network (remote peers then need an OSC allowlist entry).
    #[serde(default = "WebRemoteConfig::default_bind")]
    pub bind: String,
}

impl WebRemoteConfig {
    fn default_port() -> u16 { 8090 }
    fn default_bind() -> String { "127.0.0.1".into() }
}

impl Default for WebRemoteConfig {
    fn default() -> Self {
        Self { enabled: false, port: Self::default_port(), bind: Self::default_bind() }
    }
}

/// The backend a WS connection talks to. Split out so tests can drive the
/// protocol with a mock instead of a Tauri app.
pub trait RemoteBackend: Send + Sync + 'static {
    /// Handle one action request.
    fn handle_action(&self, action: &str, cue_id: Option<&str>) -> Result<(), String>;
    /// Full show snapshot for `{"type":"state"}` pushes.
    fn snapshot(&self) -> Value;
    /// Live meter levels for `{"type":"levels"}` pushes.
    fn levels(&self) -> Value;
    /// Video outputs the desk has configured (`{"id","name","visible"}`).
    fn outputs(&self) -> Value {
        json!([])
    }
    /// One stage frame as JPEG for the browser stage monitor. `start` opens a
    /// preview lease for `session`; returns the new frame when its serial
    /// differs from `after`.
    fn stage_frame(
        &self,
        _output: &str,
        _session: uuid::Uuid,
        _after: u32,
        _start: bool,
        _quality: u8,
    ) -> Result<Option<(u32, Vec<u8>)>, String> {
        Err("stage preview unavailable".to_owned())
    }
    /// Close the preview lease a browser stage monitor opened.
    fn stage_stop(&self, _output: &str, _session: uuid::Uuid) {}
}

/// Loopback is always allowed; remote peers must be allowlisted (exact IP,
/// `*`/`0.0.0.0`, or CIDR notation) — same model as the OSC receive server.
pub(crate) fn peer_allowed(peer: IpAddr, allowed_ips: &[String]) -> bool {
    if peer.is_loopback() {
        return true;
    }
    allowed_ips.iter().any(|entry| {
        let entry = entry.trim();
        if entry == "*" || entry == "0.0.0.0" {
            return true;
        }
        if let Ok(ip) = entry.parse::<IpAddr>() {
            return ip == peer;
        }
        if let Some((base, prefix)) = entry.split_once('/') {
            if let (Ok(base), Ok(prefix)) = (base.parse::<IpAddr>(), prefix.parse::<u8>()) {
                return cidr_contains(base, prefix, peer);
            }
        }
        false
    })
}

fn cidr_contains(base: IpAddr, prefix: u8, peer: IpAddr) -> bool {
    match (base, peer) {
        (IpAddr::V4(base), IpAddr::V4(peer)) => {
            if prefix > 32 { return false; }
            let mask = if prefix == 0 { 0 } else { u32::MAX << (32 - prefix) };
            u32::from(base) & mask == u32::from(peer) & mask
        }
        (IpAddr::V6(base), IpAddr::V6(peer)) => {
            if prefix > 128 { return false; }
            let mask = if prefix == 0 { 0 } else { u128::MAX << (128 - prefix) };
            u128::from(base) & mask == u128::from(peer) & mask
        }
        _ => false,
    }
}

type WsTx = crossbeam_channel::Sender<String>;

pub struct WebRemoteServer {
    config: Mutex<WebRemoteConfig>,
    /// Generation counter: each listener/broadcaster pair runs while its
    /// captured generation equals the current one, so reconfigure can stop
    /// the old pair without a shared on/off flag resurrecting it.
    generation: Arc<AtomicU64>,
    handle: Mutex<Option<JoinHandle<()>>>,
    backend: Arc<dyn RemoteBackend>,
    allowed_ips: Arc<dyn Fn() -> Vec<String> + Send + Sync>,
}

impl WebRemoteServer {
    pub fn start(
        config: WebRemoteConfig,
        backend: Arc<dyn RemoteBackend>,
        allowed_ips: Arc<dyn Fn() -> Vec<String> + Send + Sync>,
    ) -> Arc<Self> {
        let server = Arc::new(Self {
            config: Mutex::new(config),
            generation: Arc::new(AtomicU64::new(0)),
            handle: Mutex::new(None),
            backend,
            allowed_ips,
        });
        server.spawn_listener();
        server
    }

    /// Apply a new config: stop the current listener (if any) and start again.
    pub fn reconfigure(&self, config: WebRemoteConfig) {
        *self.config.lock().unwrap() = config;
        // Bump the generation so the old listener/broadcaster exit on their
        // next loop check (the accept loop is nonblocking, 50 ms cadence).
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.spawn_listener();
    }

    fn spawn_listener(&self) {
        let config = self.config.lock().unwrap().clone();
        if !config.enabled {
            return;
        }
        let Some(addr) = (config.bind.as_str(), config.port)
            .to_socket_addrs()
            .ok()
            .and_then(|mut it| it.next())
        else {
            log::error!("web-remote: bad bind address {:?}", config.bind);
            return;
        };
        let backend = self.backend.clone();
        let allowed_ips = self.allowed_ips.clone();
        let generation = self.generation.clone();
        let my_gen = self.generation.load(Ordering::SeqCst);
        let handle = std::thread::Builder::new()
            .name("lala-lai-web-remote".into())
            .spawn(move || run_listener(addr, backend, allowed_ips, generation, my_gen))
            .ok();
        *self.handle.lock().unwrap() = handle;
    }

    pub fn port(&self) -> u16 { self.config.lock().unwrap().port }
}

fn bind_with_retry(addr: std::net::SocketAddr) -> Option<TcpListener> {
    for _ in 0..20 {
        if let Ok(l) = TcpListener::bind(addr) {
            return Some(l);
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    None
}

fn run_listener(
    addr: std::net::SocketAddr,
    backend: Arc<dyn RemoteBackend>,
    allowed_ips: Arc<dyn Fn() -> Vec<String> + Send + Sync>,
    generation: Arc<AtomicU64>,
    my_gen: u64,
) {
    // Retry briefly: reconfigure() may rebind the same port while the old
    // listener's socket is still closing.
    let listener = match bind_with_retry(addr) {
        Some(l) => l,
        None => {
            log::error!("web-remote: cannot bind {addr}");
            return;
        }
    };
    listener.set_nonblocking(true).ok();
    log::info!("web-remote: serving http://{addr}/ (websocket /ws)");
    let txs: Arc<Mutex<Vec<WsTx>>> = Arc::new(Mutex::new(Vec::new()));

    // Broadcaster: push the state snapshot when it changes, levels at 4 Hz.
    {
        let backend = backend.clone();
        let txs = txs.clone();
        let generation = generation.clone();
        std::thread::spawn(move || {
            let mut last_state = String::new();
            while generation.load(Ordering::SeqCst) == my_gen {
                std::thread::sleep(std::time::Duration::from_millis(250));
                let state_msg = json!({ "type": "state", "state": backend.snapshot() }).to_string();
                let levels_msg = json!({ "type": "levels", "levels": backend.levels() }).to_string();
                let push_state = state_msg != last_state;
                if push_state {
                    last_state = state_msg.clone();
                }
                let mut guard = txs.lock().unwrap();
                guard.retain(|tx| {
                    if push_state && tx.send(state_msg.clone()).is_err() {
                        return false;
                    }
                    tx.send(levels_msg.clone()).is_ok()
                });
            }
        });
    }

    while generation.load(Ordering::SeqCst) == my_gen {
        match listener.accept() {
            Ok((stream, peer)) => {
                let allowed = peer_allowed(peer.ip(), &allowed_ips());
                let backend = backend.clone();
                let txs = txs.clone();
                std::thread::spawn(move || {
                    if !allowed {
                        let mut stream = stream;
                        let _ = stream.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n");
                        log::warn!("web-remote: refused non-allowlisted peer {peer}");
                        return;
                    }
                    handle_connection(stream, backend, txs);
                });
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
        }
    }
}

/// Handle one inbound client message; returns the replies to send back.
pub(crate) fn handle_client_message(text: &str, backend: &dyn RemoteBackend) -> Vec<Value> {
    let Ok(v) = serde_json::from_str::<Value>(text) else {
        return vec![json!({ "type": "ack", "ok": false, "error": "invalid JSON" })];
    };
    match v.get("type").and_then(Value::as_str) {
        Some("ping") => vec![json!({ "type": "pong" })],
        Some("hello") => vec![json!({
            "type": "welcome", "app": "lala-lai", "version": env!("CARGO_PKG_VERSION"),
        })],
        Some("get_state") => vec![json!({ "type": "state", "state": backend.snapshot() })],
        Some("action") => {
            let action = v.get("action").and_then(Value::as_str).unwrap_or("");
            let cue_id = v.get("cue_id").and_then(Value::as_str);
            match backend.handle_action(action, cue_id) {
                Ok(()) => vec![json!({ "type": "ack", "action": action, "ok": true })],
                Err(e) => vec![json!({ "type": "ack", "action": action, "ok": false, "error": e })],
            }
        }
        _ => vec![json!({ "type": "ack", "ok": false, "error": "unknown message type" })],
    }
}

fn handle_connection(stream: TcpStream, backend: Arc<dyn RemoteBackend>, txs: Arc<Mutex<Vec<WsTx>>>) {
    let mut stream = stream;
    stream.set_nonblocking(false).ok();
    stream.set_read_timeout(Some(std::time::Duration::from_secs(30))).ok();
    // Peek (don't consume) so accept_hdr can drive the WS handshake itself.
    let mut buf = [0u8; 8192];
    let n = match stream.peek(&mut buf) {
        Ok(n) => n,
        Err(_) => return,
    };
    let mut headers = [httparse::EMPTY_HEADER; 32];
    let mut req = httparse::Request::new(&mut headers);
    if !matches!(req.parse(&buf[..n]), Ok(httparse::Status::Complete(_))) {
        return;
    }
    let path = req.path.unwrap_or("/").split('?').next().unwrap_or("/").to_string();
    let query = req.path.unwrap_or("").split_once('?').map(|(_, q)| q.to_string());

    if let Some(route) = dynamic_route(&path, query.as_deref()) {
        let streaming = handle_dynamic(&mut stream, route, backend.as_ref());
        if !streaming {
            // Same graceful close as the static path (Windows RST on unread data).
            let mut drain = [0u8; 8192];
            let _ = stream.read(&mut drain);
            let _ = stream.shutdown(std::net::Shutdown::Both);
        }
        return;
    }

    if path != "/ws" {
        serve_static(&mut stream, &path);
        // The request bytes were only peeked, never read. A socket dropped
        // with unread data in its receive buffer is reset (RST) by Windows
        // instead of closing cleanly, which strict HTTP clients report as a
        // broken response. Consume the request, then FIN the write side.
        let mut drain = [0u8; 8192];
        let _ = stream.read(&mut drain);
        let _ = stream.shutdown(std::net::Shutdown::Both);
        return;
    }

    // The path was pre-checked above, so the handshake callback always accepts.
    let callback = |_req: &tungstenite::handshake::server::Request, resp| Ok(resp);
    // Duplicate the socket handle: one WebSocket reads, the other only writes.
    let writer_stream = match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    };
    let mut reader = match tungstenite::accept_hdr(stream, callback) {
        Ok(ws) => ws,
        Err(_) => return,
    };
    let writer = tungstenite::WebSocket::from_raw_socket(writer_stream, Role::Server, None);
    let (tx, rx) = crossbeam_channel::unbounded::<String>();

    // Greet immediately, then register the sender for broadcaster pushes.
    let greeting = json!({ "type": "welcome", "app": "lala-lai", "version": env!("CARGO_PKG_VERSION") }).to_string();
    let state = json!({ "type": "state", "state": backend.snapshot() }).to_string();
    txs.lock().unwrap().push(tx.clone());
    let _ = tx.send(greeting);
    let _ = tx.send(state);

    // Writer thread: owns the write half, fed by the channel.
    let writer_handle = std::thread::spawn(move || {
        let mut writer = writer;
        while let Ok(msg) = rx.recv() {
            if writer.send(Message::Text(msg.into())).is_err() {
                break;
            }
        }
    });

    // Read loop: dispatch client messages, queue replies on the channel.
    while let Ok(msg) = reader.read() {
        let Ok(text) = msg.to_text() else { continue };
        for reply in handle_client_message(text, backend.as_ref()) {
            if tx.send(reply.to_string()).is_err() {
                break;
            }
        }
    }
    drop(tx);
    let _ = writer_handle.join();
    // The broadcaster prunes dead senders on its next failed send.
}

/// Dynamic (non-static) routes served by the web remote: the stage monitor.
enum DynamicRoute {
    /// `GET /api/outputs` — the desk's configured video outputs as JSON.
    Outputs,
    /// `GET /stage.jpg?output=<uuid>&quality=<1..100>` — one JPEG stage frame.
    StageJpg { output: String, quality: u8 },
    /// `GET /stage.mjpeg?output=<uuid>&quality=<1..100>` — MJPEG stream.
    StageMjpeg { output: String, quality: u8 },
}

fn query_param<'a>(query: Option<&'a str>, key: &str) -> Option<&'a str> {
    query?.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == key).then_some(v)
    })
}

fn dynamic_route(path: &str, query: Option<&str>) -> Option<DynamicRoute> {
    match path {
        "/api/outputs" => Some(DynamicRoute::Outputs),
        "/stage.jpg" | "/stage.mjpeg" => {
            let output = query_param(query, "output")?.to_string();
            if uuid::Uuid::parse_str(&output).is_err() {
                return None;
            }
            let quality = query_param(query, "quality")
                .and_then(|q| q.parse::<u8>().ok())
                .filter(|q| (1..=100).contains(q))
                .unwrap_or(80);
            Some(if path == "/stage.mjpeg" {
                DynamicRoute::StageMjpeg { output, quality }
            } else {
                DynamicRoute::StageJpg { output, quality }
            })
        }
        _ => None,
    }
}

/// Serve one dynamic route. Returns true when the connection was a long-lived
/// stream that ended on client disconnect (no graceful close afterwards).
fn handle_dynamic(stream: &mut TcpStream, route: DynamicRoute, backend: &dyn RemoteBackend) -> bool {
    match route {
        DynamicRoute::Outputs => {
            let body = backend.outputs().to_string();
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(body.as_bytes());
            false
        }
        DynamicRoute::StageJpg { output, quality } => {
            let session = uuid::Uuid::new_v4();
            // A fresh lease has no frame yet — the render thread publishes its
            // first capture within ~100 ms, so wait briefly instead of forcing
            // every caller into a 202-retry loop.
            let mut result = backend.stage_frame(&output, session, 0, true, quality);
            let deadline = std::time::Instant::now() + std::time::Duration::from_millis(1500);
            while matches!(result, Ok(None)) && std::time::Instant::now() < deadline {
                std::thread::sleep(std::time::Duration::from_millis(66));
                result = backend.stage_frame(&output, session, 0, false, quality);
            }
            match result {
                Ok(Some((_, jpeg))) => {
                    let head = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\r\n",
                        jpeg.len()
                    );
                    let _ = stream.write_all(head.as_bytes());
                    let _ = stream.write_all(&jpeg);
                }
                Ok(None) => {
                    let _ = stream.write_all(b"HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\n\r\n");
                }
                Err(message) => {
                    let body = format!("{{\"error\":{}}}", serde_json::to_string(&message).unwrap_or_default());
                    let head = format!(
                        "HTTP/1.1 503 Service Unavailable\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
                        body.len()
                    );
                    let _ = stream.write_all(head.as_bytes());
                    let _ = stream.write_all(body.as_bytes());
                }
            }
            backend.stage_stop(&output, session);
            false
        }
        DynamicRoute::StageMjpeg { output, quality } => {
            serve_stage_mjpeg(stream, backend, &output, quality);
            true
        }
    }
}

/// `multipart/x-mixed-replace` stream of the named output's stage frames.
/// Requires the output's projector window to be showing (the capture reads
/// back from its GL context). ~15 fps, one preview lease per connection.
fn serve_stage_mjpeg(stream: &mut TcpStream, backend: &dyn RemoteBackend, output: &str, quality: u8) {
    const BOUNDARY: &str = "lalalai-stage";
    let session = uuid::Uuid::new_v4();
    if let Err(message) = backend.stage_frame(output, session, 0, true, quality) {
        let body = format!("{{\"error\":{}}}", serde_json::to_string(&message).unwrap_or_default());
        let head = format!(
            "HTTP/1.1 503 Service Unavailable\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(head.as_bytes());
        let _ = stream.write_all(body.as_bytes());
        return;
    }
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: multipart/x-mixed-replace; boundary={BOUNDARY}\r\nCache-Control: no-store\r\n\r\n"
    );
    if stream.write_all(head.as_bytes()).is_err() {
        backend.stage_stop(output, session);
        return;
    }
    let mut after = 0u32;
    loop {
        match backend.stage_frame(output, session, after, false, quality) {
            Ok(Some((serial, jpeg))) => {
                after = serial;
                let part = format!(
                    "\r\n--{BOUNDARY}\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n",
                    jpeg.len()
                );
                if stream.write_all(part.as_bytes()).is_err() || stream.write_all(&jpeg).is_err() {
                    break;
                }
            }
            Ok(None) => {}
            Err(_) => break,
        }
        std::thread::sleep(std::time::Duration::from_millis(66));
    }
    backend.stage_stop(output, session);
}

fn serve_static(stream: &mut TcpStream, path: &str) {    let (content_type, body): (&str, &[u8]) = match path {
        "/" | "/index.html" => ("text/html; charset=utf-8", include_bytes!("../../../web-remote/index.html").as_slice()),
        "/app.js" => ("text/javascript; charset=utf-8", include_bytes!("../../../web-remote/app.js").as_slice()),
        "/style.css" => ("text/css; charset=utf-8", include_bytes!("../../../web-remote/style.css").as_slice()),
        _ => {
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
            return;
        }
    };
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
}

/// Tauri-backed implementation: forwards actions to the same command functions
/// the desktop UI and the OSC server use, and snapshots the workspace.
pub(crate) struct TauriBackend {
    app: tauri::AppHandle,
}

impl TauriBackend {
    pub(crate) fn new(app: tauri::AppHandle) -> Self {
        Self { app }
    }
}

impl RemoteBackend for TauriBackend {
    fn handle_action(&self, action: &str, cue_id: Option<&str>) -> Result<(), String> {
        use crate::commands::{cue_cmds, transport_cmds};
        let state = self.app.state::<crate::state::app_state::AppState>();
        let app = self.app.clone();
        let cue_id = cue_id.map(str::to_string);
        match action {
            "go" => transport_cmds::go(state, app),
            "go_cue" => transport_cmds::go_cue(cue_id.ok_or("cue_id required")?, app, state),
            "stop_cue" => transport_cmds::stop_cue(cue_id.ok_or("cue_id required")?, app, state),
            "pause_cue" => transport_cmds::pause_cue(cue_id.ok_or("cue_id required")?, app, state),
            "resume_cue" => transport_cmds::resume_cue(cue_id.ok_or("cue_id required")?, app, state),
            "stop_all" => transport_cmds::stop_all(app, state),
            "hard_stop_all" => transport_cmds::hard_stop_all(app, state),
            "panic_all" => transport_cmds::panic_all_remote(app, state),
            "reset" => transport_cmds::reset_workspace_remote(app, state),
            "select" => cue_cmds::set_playhead(cue_id, state, app),
            "audition" => {
                let id: uuid::Uuid = cue_id.ok_or("cue_id required")?.parse().map_err(|e: uuid::Error| e.to_string())?;
                let list_id = {
                    let ws = state.workspace.lock().map_err(|e| e.to_string())?;
                    ws.active_cue_list().ok_or("No active cue list")?.id
                };
                transport_cmds::audition_network_cue(&app, list_id, id);
                Ok(())
            }
            other => Err(format!("unknown action: {other}")),
        }
    }

    fn snapshot(&self) -> Value {
        let state = self.app.state::<crate::state::app_state::AppState>();
        let ws = match state.workspace.lock() {
            Ok(ws) => ws,
            Err(_) => return json!({ "error": "workspace locked" }),
        };
        let loading = match state.loading_cues.lock() {
            Ok(l) => l,
            Err(_) => return json!({ "error": "loading state locked" }),
        };
        let mut missing = |_path: &std::path::Path| false;
        let active_list = ws.active_cue_list();
        let cues = active_list
            .map(|list| crate::commands::cue_cmds::list_summaries(&ws, list, &loading, &mut missing))
            .unwrap_or_default();
        json!({
            "workspace_id": ws.instance_id().to_string(),
            "lists": ws.cue_lists.iter().map(|l| json!({
                "id": l.id.to_string(),
                "name": l.name,
                "active": l.id == ws.active_cue_list_id,
            })).collect::<Vec<_>>(),
            "active_list_id": ws.active_cue_list_id.to_string(),
            "playhead_id": active_list.and_then(|l| l.playhead_cue_id).map(|id| id.to_string()),
            "cues": cues,
        })
    }

    fn levels(&self) -> Value {
        // Per-running-cue RMS/peak from the RT mixer's voice-level atomics.
        let state = self.app.state::<crate::state::app_state::AppState>();
        let Ok(ws) = state.workspace.lock() else {
            return json!({ "cues": [] });
        };
        let mut cues = Vec::new();
        for list in &ws.cue_lists {
            for id in list.all_cue_ids() {
                let Some(cue) = list.get_recursive(&id) else { continue };
                let Some(voice) = cue.playing_voice_id() else { continue };
                let audio_voice = if cue.is_visual() {
                    state.output_engine.video_audio_voice(voice)
                } else {
                    Some(voice)
                };
                let Some(audio_voice) = audio_voice else { continue };
                if let Some((peak, rms)) = state.audio_engine.voice_levels(audio_voice) {
                    cues.push(json!({
                        "cue_id": id.to_string(),
                        "peak_db_l": crate::commands::cue_cmds::level_db(peak[0]),
                        "peak_db_r": crate::commands::cue_cmds::level_db(peak[1]),
                        "rms_db_l": crate::commands::cue_cmds::level_db(rms[0]),
                        "rms_db_r": crate::commands::cue_cmds::level_db(rms[1]),
                    }));
                }
            }
        }
        json!({ "cues": cues })
    }

    fn outputs(&self) -> Value {
        let state = self.app.state::<crate::state::app_state::AppState>();
        serde_json::Value::Array(state.output_engine.outputs_summary())
    }

    fn stage_frame(
        &self,
        output: &str,
        session: uuid::Uuid,
        after: u32,
        start: bool,
        quality: u8,
    ) -> Result<Option<(u32, Vec<u8>)>, String> {
        use crate::engine::output_engine::confidence::PreviewOwner;
        let state = self.app.state::<crate::state::app_state::AppState>();
        let output_id: uuid::Uuid = output.parse().map_err(|_| "bad output id".to_owned())?;
        let workspace_id = state.workspace.lock().map_err(|e| e.to_string())?.instance_id();
        let owner = PreviewOwner { workspace: workspace_id, session };
        if start {
            // Web clients get a bandwidth-sized cap; the desktop stage monitor
            // window leases full resolution separately.
            state.output_engine.start_stage_preview(output_id, owner, [1280, 720])?;
        }
        let frame = state.output_engine.read_stage_preview(output_id, owner, after)?;
        frame
            .map(|(serial, frame)| frame.encode_jpeg(quality).map(|jpeg| (serial, jpeg)))
            .transpose()
    }

    fn stage_stop(&self, output: &str, session: uuid::Uuid) {
        use crate::engine::output_engine::confidence::PreviewOwner;
        let state = self.app.state::<crate::state::app_state::AppState>();
        let Ok(output_id) = output.parse::<uuid::Uuid>() else { return };
        let Some(workspace_id) = state.workspace.lock().ok().map(|ws| ws.instance_id()) else { return };
        state.output_engine.stop_stage_preview(output_id, PreviewOwner { workspace: workspace_id, session });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockBackend {
        actions: Mutex<Vec<(String, Option<String>)>>,
    }
    impl RemoteBackend for MockBackend {
        fn handle_action(&self, action: &str, cue_id: Option<&str>) -> Result<(), String> {
            if action == "explode" {
                return Err("boom".into());
            }
            self.actions.lock().unwrap().push((action.to_string(), cue_id.map(str::to_string)));
            Ok(())
        }
        fn snapshot(&self) -> Value { json!({ "lists": [], "playhead": null }) }
        fn levels(&self) -> Value { json!({ "peak_l": 0.0, "peak_r": 0.0 }) }
    }

    /// Backend that answers the stage-monitor routes with a fixed JPEG frame.
    struct StageBackend;
    impl RemoteBackend for StageBackend {
        fn handle_action(&self, _action: &str, _cue_id: Option<&str>) -> Result<(), String> { Ok(()) }
        fn snapshot(&self) -> Value { json!({}) }
        fn levels(&self) -> Value { json!({}) }
        fn outputs(&self) -> Value {
            json!([{ "id": uuid::Uuid::nil().to_string(), "name": "Main", "visible": true }])
        }
        fn stage_frame(
            &self,
            _output: &str,
            _session: uuid::Uuid,
            after: u32,
            start: bool,
            _quality: u8,
        ) -> Result<Option<(u32, Vec<u8>)>, String> {
            if start {
                return Ok(None);
            }
            // One frame, then nothing new (the client stops asking after serial 1).
            Ok((after == 0).then(|| (1u32, vec![0xFF, 0xD8, 0x11, 0x22, 0xFF, 0xD9])))
        }
        fn stage_stop(&self, _output: &str, _session: uuid::Uuid) {}
    }

    #[test]
    fn mjpeg_route_streams_multipart_jpeg_frames() {
        let port = free_port();
        let server = WebRemoteServer::start(
            WebRemoteConfig { enabled: true, port, bind: "127.0.0.1".into() },
            Arc::new(StageBackend),
            Arc::new(|| vec!["*".to_string()]),
        );
        let output = uuid::Uuid::nil();
        let mut stream = None;
        for _ in 0..20 {
            if let Ok(s) = TcpStream::connect(("127.0.0.1", port)) {
                stream = Some(s);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let mut stream = stream.expect("listener should accept");
        stream.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        stream
            .write_all(format!("GET /stage.mjpeg?output={output} HTTP/1.1\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut received = Vec::new();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(4);
        while received.len() < 200 && std::time::Instant::now() < deadline {
            let mut buf = [0u8; 1024];
            match stream.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => received.extend_from_slice(&buf[..n]),
                Err(_) => break,
            }
        }
        let text = String::from_utf8_lossy(&received);
        assert!(text.starts_with("HTTP/1.1 200 OK"), "got: {text}");
        assert!(text.contains("multipart/x-mixed-replace; boundary=lalalai-stage"));
        assert!(text.contains("--lalalai-stage\r\nContent-Type: image/jpeg"));
        assert!(received.windows(2).any(|w| w == [0xFF, 0xD8]), "frame SOI in stream");
        assert!(received.windows(2).any(|w| w == [0xFF, 0xD9]), "frame EOI in stream");
        drop(stream);
        drop(server);
    }

    #[test]
    fn outputs_route_returns_backend_json() {
        let port = free_port();
        let server = WebRemoteServer::start(
            WebRemoteConfig { enabled: true, port, bind: "127.0.0.1".into() },
            Arc::new(StageBackend),
            Arc::new(|| vec!["*".to_string()]),
        );
        let mut stream = None;
        for _ in 0..20 {
            if let Ok(s) = TcpStream::connect(("127.0.0.1", port)) {
                stream = Some(s);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let mut stream = stream.expect("listener should accept");
        stream.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        stream.write_all(b"GET /api/outputs HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
        let mut response = Vec::new();
        stream.read_to_end(&mut response).expect("clean EOF after response");
        let text = String::from_utf8_lossy(&response);
        assert!(text.starts_with("HTTP/1.1 200 OK"));
        assert!(text.contains("\"name\":\"Main\""));
        drop(server);
    }

    #[test]
    fn peer_allowlist_allows_loopback_listed_and_cidr() {
        let ips: Vec<String> = vec!["10.0.0.5".into(), "192.168.0.0/16".into()];
        assert!(peer_allowed(IpAddr::from([127, 0, 0, 1]), &ips));
        assert!(peer_allowed("10.0.0.5".parse().unwrap(), &ips));
        assert!(peer_allowed("192.168.7.9".parse().unwrap(), &ips));
        assert!(!peer_allowed("10.0.0.6".parse().unwrap(), &ips));
        assert!(!peer_allowed("8.8.8.8".parse().unwrap(), &ips));
        assert!(peer_allowed("8.8.8.8".parse().unwrap(), &["*".to_string()]));
    }

    #[test]
    fn client_message_protocol() {
        let backend = MockBackend { actions: Mutex::new(Vec::new()) };
        let pong = handle_client_message(r#"{"type":"ping"}"#, &backend);
        assert_eq!(pong[0]["type"], "pong");
        let hello = handle_client_message(r#"{"type":"hello"}"#, &backend);
        assert_eq!(hello[0]["type"], "welcome");
        let ack = handle_client_message(r#"{"type":"action","action":"go_cue","cue_id":"abc"}"#, &backend);
        assert_eq!(ack[0]["ok"], true);
        assert_eq!(ack[0]["action"], "go_cue");
        let err = handle_client_message(r#"{"type":"action","action":"explode"}"#, &backend);
        assert_eq!(err[0]["ok"], false);
        assert_eq!(err[0]["error"], "boom");
        let bad = handle_client_message("not json", &backend);
        assert_eq!(bad[0]["ok"], false);
        let state = handle_client_message(r#"{"type":"get_state"}"#, &backend);
        assert_eq!(state[0]["type"], "state");
        assert_eq!(backend.actions.lock().unwrap().len(), 1);
    }

    #[test]
    fn dynamic_routes_parse_stage_and_outputs() {
        assert!(matches!(dynamic_route("/api/outputs", None), Some(DynamicRoute::Outputs)));
        let id = uuid::Uuid::new_v4();
        assert!(matches!(
            dynamic_route("/stage.mjpeg", Some(&format!("output={id}"))),
            Some(DynamicRoute::StageMjpeg { .. })
        ));
        assert!(matches!(
            dynamic_route("/stage.jpg", Some(&format!("output={id}&quality=10"))),
            Some(DynamicRoute::StageJpg { quality: 10, .. })
        ));
        assert!(dynamic_route("/stage.mjpeg", Some("output=not-a-uuid")).is_none());
        assert!(dynamic_route("/stage.mjpeg", Some("quality=10")).is_none());
        assert!(dynamic_route("/nope", None).is_none());
    }

    fn free_port() -> u16 {
        TcpListener::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port()
    }

    fn ws_connect(port: u16) -> Option<tungstenite::WebSocket<TcpStream>> {
        // Retry briefly: the listener thread binds asynchronously after start.
        for _ in 0..20 {
            if let Ok(stream) = TcpStream::connect(("127.0.0.1", port)) {
                if let Ok((ws, _)) = tungstenite::client(format!("ws://127.0.0.1:{port}/ws"), stream) {
                    return Some(ws);
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        None
    }

    #[test]
    fn static_requests_close_gracefully_after_response() {
        let backend = Arc::new(MockBackend { actions: Mutex::new(Vec::new()) });
        let allowed = Arc::new(|| vec!["*".to_string()]);
        let port = free_port();
        let server = WebRemoteServer::start(
            WebRemoteConfig { enabled: true, port, bind: "127.0.0.1".into() },
            backend,
            allowed,
        );
        // The listener binds asynchronously after start(); retry like ws_connect.
        let mut stream = None;
        for _ in 0..20 {
            match TcpStream::connect(("127.0.0.1", port)) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("listener should accept");
        stream.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        stream.write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n").unwrap();
        let mut response = Vec::new();
        // The request bytes are peeked, never read. Dropping the socket with
        // the request still unread makes the OS reset the connection, which
        // strict HTTP clients surface as a failed transfer.
        stream.read_to_end(&mut response).expect("static response should end with a clean EOF, not a reset");
        let text = String::from_utf8_lossy(&response);
        assert!(text.starts_with("HTTP/1.1 200 OK"), "got: {text}");
        drop(server);
    }

    #[test]
    fn reconfigure_moves_and_stops_the_listener() {
        let backend = Arc::new(MockBackend { actions: Mutex::new(Vec::new()) });
        let allowed = Arc::new(|| vec!["*".to_string()]);
        let port1 = free_port();
        let server = WebRemoteServer::start(
            WebRemoteConfig { enabled: true, port: port1, bind: "127.0.0.1".into() },
            backend,
            allowed,
        );
        // Initial listener answers with a welcome frame.
        let mut ws = ws_connect(port1).expect("initial listener should accept");
        assert!(ws.read().unwrap().to_text().unwrap().contains("\"welcome\""));
        drop(ws);

        // Reconfigure to another port: old port stops, new port answers.
        let port2 = free_port();
        server.reconfigure(WebRemoteConfig { enabled: true, port: port2, bind: "127.0.0.1".into() });
        std::thread::sleep(std::time::Duration::from_millis(400));
        let mut ws = ws_connect(port2).expect("reconfigured listener should accept");
        assert!(ws.read().unwrap().to_text().unwrap().contains("\"welcome\""));
        drop(ws);
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert!(ws_connect(port1).is_none(), "old listener must be gone");

        // Disable: nothing listens any more.
        server.reconfigure(WebRemoteConfig { enabled: false, port: port2, bind: "127.0.0.1".into() });
        std::thread::sleep(std::time::Duration::from_millis(400));
        assert!(ws_connect(port2).is_none(), "disabled server must not listen");
    }

    #[test]
    fn websocket_end_to_end_with_mock_backend() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let backend = Arc::new(MockBackend { actions: Mutex::new(Vec::new()) });
        let b2 = backend.clone();
        std::thread::spawn(move || {
            if let Ok((stream, _)) = listener.accept() {
                // Read the HTTP upgrade request, then accept the WS handshake.
                let mut buf = [0u8; 8192];
                let n = stream.peek(&mut buf).unwrap_or(0);
                let mut headers = [httparse::EMPTY_HEADER; 32];
                let mut req = httparse::Request::new(&mut headers);
                assert!(matches!(req.parse(&buf[..n]), Ok(httparse::Status::Complete(_))));
                assert!(req.path.unwrap().starts_with("/ws"));
                let writer_stream = stream.try_clone().unwrap();
                let mut reader = tungstenite::accept_hdr(stream, |_req: &tungstenite::handshake::server::Request, resp| Ok(resp)).unwrap();
                let writer = tungstenite::WebSocket::from_raw_socket(writer_stream, Role::Server, None);
                let mut writer = writer;
                let _ = writer.send(Message::Text(json!({"type":"welcome","app":"lala-lai","version":"test"}).to_string().into()));
                let _ = writer.send(Message::Text(json!({"type":"state","state":b2.snapshot()}).to_string().into()));
                while let Ok(msg) = reader.read() {
                    let Ok(text) = msg.to_text() else { continue };
                    for reply in handle_client_message(text, b2.as_ref()) {
                        if writer.send(Message::Text(reply.to_string().into())).is_err() {
                            return;
                        }
                    }
                }
            }
        });

        let stream = TcpStream::connect(addr).unwrap();
        let (mut ws, _resp) = tungstenite::client(format!("ws://{addr}/ws"), stream).unwrap();
        let welcome = ws.read().unwrap();
        assert!(welcome.to_text().unwrap().contains("\"welcome\""));
        let state = ws.read().unwrap();
        assert!(state.to_text().unwrap().contains("\"state\""));
        ws.send(Message::Text(r#"{"type":"action","action":"go"}"#.into())).unwrap();
        let ack = ws.read().unwrap();
        assert!(ack.to_text().unwrap().contains("\"ok\":true"));
        ws.send(Message::Text(r#"{"type":"action","action":"stop_cue","cue_id":"xyz"}"#.into())).unwrap();
        let ack = ws.read().unwrap();
        assert!(ack.to_text().unwrap().contains("\"ok\":true"));
        ws.send(Message::Text(r#"{"type":"ping"}"#.into())).unwrap();
        assert!(ws.read().unwrap().to_text().unwrap().contains("\"pong\""));
        drop(ws);
        assert_eq!(backend.actions.lock().unwrap().len(), 2);
        assert_eq!(backend.actions.lock().unwrap()[1].1.as_deref(), Some("xyz"));
    }
}
