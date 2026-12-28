//! `lala-lai-inspect discover` — browse the LAN for Lala Lai workspaces
//! advertising cue review via Bonjour/mDNS (`_lalalai-review._tcp.local.`),
//! the CLI half of QLab 5's "Connect to Remote Workspace" network browser.
//! (The desk side advertises from `src-tauri/src/commands/agent_cmds/mdns.rs`.)

use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use mdns_sd::{ServiceDaemon, ServiceEvent};
use serde::Serialize;

const SERVICE_TYPE: &str = "_lalalai-review._tcp.local.";

#[derive(Serialize)]
struct Found {
    name: String,
    host: String,
    port: u16,
    workspace: String,
}

fn push(found: &mut Vec<Found>, res: mdns_sd::ResolvedService) {
    let workspace = res
        .txt_properties
        .get_property_val_str("workspace")
        .unwrap_or("")
        .to_string();
    let entry = Found {
        name: res.fullname.clone(),
        host: res.host.clone(),
        port: res.port,
        workspace,
    };
    if !found.iter().any(|f| f.host == entry.host && f.port == entry.port) {
        found.push(entry);
    }
}

pub fn run(timeout_ms: u64) -> Result<()> {
    let daemon = ServiceDaemon::new().context("starting the mDNS daemon (multicast unavailable?)")?;
    let _ = daemon.use_service_data(true);
    let receiver = daemon.browse(SERVICE_TYPE).context("browsing mDNS")?;
    let deadline = Instant::now() + Duration::from_millis(timeout_ms.max(100) as u64);
    let mut found: Vec<Found> = Vec::new();
    while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
        match receiver.recv_timeout(remaining) {
            Ok(ServiceEvent::ServiceResolved(res)) => push(&mut found, res.as_resolved_service()),
            Ok(ServiceEvent::ServiceData(res)) => push(&mut found, *res),
            Ok(_) => {}
            Err(_) => break,
        }
    }
    let _ = daemon.shutdown();
    if found.is_empty() {
        println!("No Lala Lai workspaces found on the network ({} ms).", timeout_ms);
    } else {
        println!("{}", serde_json::to_string_pretty(&found)?);
    }
    Ok(())
}
