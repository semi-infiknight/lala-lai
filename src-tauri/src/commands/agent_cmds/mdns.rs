//! Bonjour/mDNS advertisement and discovery for LAN cue review — the
//! equivalent of QLab 5's "Connect to Remote Workspace" Bonjour browser.
//!
//! A desk with an active review grant publishes `_lalalai-review._tcp.local.`
//! with the workspace name in the TXT record; any Lala Lai on the LAN
//! (`agent_review_discover`, or `lala-lai-inspect discover`) can list the
//! available workspaces and connect by address + credential.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use mdns_sd::{ServiceDaemon, ServiceEvent, ServiceInfo};
use serde::Serialize;
use uuid::Uuid;

pub const SERVICE_TYPE: &str = "_lalalai-review._tcp.local.";

/// TXT record properties advertised with the service.
pub fn txt_properties(workspace_name: &str) -> HashMap<String, String> {
    HashMap::from([
        ("workspace".to_string(), workspace_name.to_string()),
        ("v".to_string(), "1".to_string()),
    ])
}

/// DNS-SD instance name — label-safe, short, unique per grant.
pub fn service_instance(workspace_name: &str, id: &Uuid) -> String {
    let base: String = workspace_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == ' ' {
                c
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim()
        .to_string();
    let base = if base.is_empty() { "workspace".to_string() } else { base };
    format!("{base} ({})", &id.to_string()[..8])
}

/// Host name used for the SRV target (unique per grant so several desks on one
/// machine do not collide).
pub fn service_host(id: &Uuid) -> String {
    format!("lala-lai-{}.local.", &id.to_string()[..8])
}

/// Start advertising the review endpoint on the LAN. Dropping (or shutting
/// down) the returned daemon unregisters the service.
pub fn advertise(workspace_name: &str, port: u16, id: Uuid) -> Result<ServiceDaemon, String> {
    let daemon = ServiceDaemon::new().map_err(|e| format!("mDNS daemon: {e}"))?;
    let instance = service_instance(workspace_name, &id);
    let host = service_host(&id);
    let info = ServiceInfo::new(
        SERVICE_TYPE,
        &instance,
        &host,
        "",
        port,
        txt_properties(workspace_name),
    )
    .map_err(|e| format!("mDNS service info: {e}"))?;
    daemon
        .register(info)
        .map_err(|e| format!("mDNS register: {e}"))?;
    Ok(daemon)
}

#[derive(Clone, Debug, Serialize)]
pub struct DiscoveredReview {
    /// DNS-SD instance name, e.g. "Operator rehearsal (a63fa046)".
    pub name: String,
    /// Host name to connect to (resolves via mDNS), e.g. "lala-lai-a63fa046.local.".
    pub host: String,
    pub port: u16,
    /// TXT `workspace` property — the show name.
    pub workspace: String,
}

fn push_resolved(out: &mut Vec<DiscoveredReview>, res: mdns_sd::ResolvedService) {
    let workspace = res
        .txt_properties
        .get_property_val_str("workspace")
        .unwrap_or("")
        .to_string();
    let entry = DiscoveredReview {
        name: res.fullname.clone(),
        host: res.host.clone(),
        port: res.port,
        workspace,
    };
    if !out
        .iter()
        .any(|d: &DiscoveredReview| d.name == entry.name && d.host == entry.host && d.port == entry.port)
    {
        out.push(entry);
    }
}

/// Browse the LAN for advertised Lala Lai review endpoints for `timeout_ms`.
pub fn discover(timeout_ms: u64) -> Result<Vec<DiscoveredReview>, String> {
    let daemon = ServiceDaemon::new().map_err(|e| format!("mDNS daemon: {e}"))?;
    let _ = daemon.use_service_data(true);
    let receiver = daemon
        .browse(SERVICE_TYPE)
        .map_err(|e| format!("mDNS browse: {e}"))?;
    let deadline = Instant::now() + Duration::from_millis(timeout_ms.max(100));
    let mut out: Vec<DiscoveredReview> = Vec::new();
    while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
        match receiver.recv_timeout(remaining) {
            Ok(ServiceEvent::ServiceResolved(res)) => {
                push_resolved(&mut out, res.as_resolved_service());
            }
            Ok(ServiceEvent::ServiceData(res)) => {
                push_resolved(&mut out, *res);
            }
            Ok(_) => {}
            Err(_) => break,
        }
    }
    let _ = daemon.shutdown();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn txt_properties_carry_workspace_and_version() {
        let txt = txt_properties("Operator rehearsal");
        assert_eq!(txt.get("workspace").map(String::as_str), Some("Operator rehearsal"));
        assert_eq!(txt.get("v").map(String::as_str), Some("1"));
    }

    #[test]
    fn service_instance_is_label_safe_and_unique() {
        let id = Uuid::parse_str("a63fa046-e401-57da-9e3a-261608b4fa88").unwrap();
        let name = service_instance("Brigadoon: act 2/3?", &id);
        assert!(name.starts_with("Brigadoon- act 2-3-"));
        assert!(name.ends_with("(a63fa046)"));
        assert!(name.len() <= 63, "DNS-SD label limit: {name}");
        let other = service_instance("Brigadoon: act 2/3?", &Uuid::new_v4());
        assert_ne!(name, other);
    }

    /// True when the kernel has a multicast route (sandboxes often do not).
    fn multicast_route_available() -> bool {
        std::fs::read_to_string("/proc/net/route")
            .map(|table| table.lines().any(|l| l.split_whitespace().nth(1) == Some("E0000000")))
            .unwrap_or(false)
    }

    #[test]
    fn advertise_and_discover_roundtrip_on_loopback() {
        if !multicast_route_available() {
            eprintln!("skipping mDNS roundtrip (no multicast route in this sandbox)");
            return;
        }
        // Grab a free port first so parallel runs do not collide.
        let port = std::net::TcpListener::bind(("127.0.0.1", 0))
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        // Multicast may be unavailable in some sandboxes; skip then.
        let id = Uuid::new_v4();
        let daemon = match advertise("Roundtrip show", port, id) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("skipping mDNS roundtrip (no multicast): {e}");
                return;
            }
        };
        std::thread::sleep(Duration::from_millis(500));
        let found = discover(3000).expect("discover");
        let _ = daemon.shutdown();
        let hit = found
            .iter()
            .find(|d| d.workspace == "Roundtrip show" && d.port == port);
        assert!(hit.is_some(), "expected to discover our own advertisement in {found:?}");
    }
}
