//! Local demo session for the web remote: starts the real HTTP + WebSocket
//! server (engine::web_remote) with a small in-memory demo show, so the
//! browser client can be tried without launching the full desktop app.
//!
//!   cargo run --example web_remote_demo [port]     # default 8090
//!
//! Then open http://127.0.0.1:8090/ in a browser. Actions mutate the demo
//! state, so GO / select visibly change what every connected browser sees.

use std::sync::{Arc, Mutex};

use lala_lai_lib::engine::web_remote::{RemoteBackend, WebRemoteConfig, WebRemoteServer};
use serde_json::{json, Value};

struct DemoBackend {
    state: Mutex<Value>,
    log: Mutex<Vec<String>>,
}

impl DemoBackend {
    fn new() -> Self {
        let cue = |id: &str, number: &str, name: &str, state: &str| {
            json!({ "id": id, "number": number, "name": name, "cue_type": "audio", "state": state, "children": [] })
        };
        Self {
            state: Mutex::new(json!({
                "workspace_id": "demo",
                "lists": [
                    { "id": "list-1", "name": "Main", "active": true },
                    { "id": "list-2", "name": "Cart", "active": false }
                ],
                "active_list_id": "list-1",
                "playhead_id": "q1",
                "cues": [
                    cue("q1", "1", "House lights up", "standby"),
                    cue("q2", "2", "Welcome sting", "idle"),
                    cue("q3", "3", "Actor mic live", "idle")
                ]
            })),
            log: Mutex::new(Vec::new()),
        }
    }
}

impl RemoteBackend for DemoBackend {
    fn handle_action(&self, action: &str, cue_id: Option<&str>) -> Result<(), String> {
        self.log.lock().unwrap().push(format!("{action} {cue_id:?}"));
        let mut state = self.state.lock().unwrap();
        match action {
            "go" => {
                let id = state["playhead_id"].as_str().map(str::to_string);
                if let Some(id) = id {
                    set_state(&mut state, &id, "running");
                }
            }
            "go_cue" | "audition" | "select" => {
                let id = cue_id.ok_or("cue_id required")?;
                if action == "select" {
                    state["playhead_id"] = json!(id);
                } else {
                    set_state(&mut state, id, "running");
                }
            }
            "stop_cue" => {
                if let Some(id) = cue_id {
                    set_state(&mut state, id, "idle");
                }
            }
            "stop_all" | "hard_stop_all" | "panic_all" | "reset" => {
                for cue in state["cues"].as_array_mut().unwrap() {
                    cue["state"] = json!("idle");
                }
                if action == "reset" {
                    state["playhead_id"] = json!("q1");
                }
            }
            "pause_cue" => {
                if let Some(id) = cue_id {
                    set_state(&mut state, id, "paused");
                }
            }
            "resume_cue" => {
                if let Some(id) = cue_id {
                    set_state(&mut state, id, "running");
                }
            }
            other => return Err(format!("unknown action: {other}")),
        }
        Ok(())
    }

    fn snapshot(&self) -> Value {
        self.state.lock().unwrap().clone()
    }

    fn levels(&self) -> Value {
        // Fake but moving meters so the client bars visibly respond.
        let tick = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as f32;
        let l = -20.0 + 8.0 * (tick / 300.0).sin();
        let r = -22.0 + 8.0 * (tick / 300.0).cos();
        json!({ "cues": [
            { "cue_id": "q1", "rms_db_l": l, "rms_db_r": r, "peak_db_l": l + 3.0, "peak_db_r": r + 3.0 }
        ]})
    }
}

fn set_state(state: &mut Value, id: &str, new_state: &str) {
    if let Some(cues) = state["cues"].as_array_mut() {
        for cue in cues.iter_mut() {
            if cue["id"].as_str() == Some(id) {
                cue["state"] = json!(new_state);
            }
        }
    }
}

fn main() {
    let port = std::env::args()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(8090);
    let backend = Arc::new(DemoBackend::new());
    let allowed = Arc::new(|| vec!["*".to_string()]);
    let config = WebRemoteConfig { enabled: true, port, bind: "127.0.0.1".into() };
    let _server = WebRemoteServer::start(config, backend.clone(), allowed);
    println!("web remote demo session: http://127.0.0.1:{port}/  (ws: /ws) — Ctrl+C to stop");
    println!("try: curl -s http://127.0.0.1:{port}/ | head   ·   then open the page in a browser");
    loop {
        std::thread::sleep(std::time::Duration::from_secs(3600));
    }
}
