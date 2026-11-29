// Web remote: browser desk served over HTTP + WebSocket by the backend.
// Loopback is always allowed; remote peers must be in the OSC IP allowlist.

import { useEffect, useState } from "react";
import { getWebRemoteConfig, setWebRemoteConfig } from "../../lib/commands";
import type { WebRemoteConfig } from "../../lib/types";

const inputStyle: React.CSSProperties = {
  background: "var(--wc-bg-input)",
  color: "var(--wc-text)",
  border: "1px solid var(--wc-border)",
  borderRadius: 4,
  padding: "3px 8px",
  fontSize: 12,
};

function Section({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <section style={{ marginBottom: 18 }}>
      <h3 style={{ margin: "0 0 8px", fontSize: 13, color: "var(--wc-text-secondary)", textTransform: "uppercase", letterSpacing: "0.06em" }}>
        {title}
      </h3>
      {children}
    </section>
  );
}

function Row({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div style={{ display: "flex", alignItems: "center", gap: 8, marginBottom: 8 }}>
      <span style={{ width: 130, flexShrink: 0, fontSize: 12, color: "var(--wc-text-secondary)" }}>{label}</span>
      {children}
    </div>
  );
}

export function WebRemoteSection() {
  const [config, setConfig] = useState<WebRemoteConfig | null>(null);
  const [error, setError] = useState("");

  useEffect(() => {
    void getWebRemoteConfig().then(setConfig).catch((e) => setError(String(e)));
  }, []);

  const save = (next: WebRemoteConfig) => {
    setConfig(next);
    setError("");
    void setWebRemoteConfig(next).catch((e) => setError(String(e)));
  };

  if (!config) return null;
  const url = `http://${config.bind === "0.0.0.0" ? "<this-machine-ip>" : config.bind}:${config.port}/`;

  return (
    <Section title="Web Remote (browser desk)">
      <Row label="Enable">
        <label style={{ display: "flex", alignItems: "center", gap: 8, cursor: "pointer" }}>
          <input
            type="checkbox"
            checked={config.enabled}
            onChange={(e) => save({ ...config, enabled: e.target.checked })}
            style={{ width: 14, height: 14, cursor: "pointer" }}
          />
          <span style={{ fontSize: 13, color: "var(--wc-text)" }}>
            Serve a browser remote at <code style={{ fontFamily: "monospace" }}>{url}</code>
          </span>
        </label>
      </Row>
      <Row label="Port">
        <input
          type="number"
          min={1024}
          max={65535}
          value={config.port}
          onChange={(e) => save({ ...config, port: Number(e.target.value) })}
          style={{ ...inputStyle, width: 100 }}
        />
        <span style={{ fontSize: 11, color: "var(--wc-text-faint)" }}>default 8090</span>
      </Row>
      <Row label="Bind address">
        <input
          type="text"
          value={config.bind}
          onChange={(e) => save({ ...config, bind: e.target.value.trim() })}
          placeholder="127.0.0.1"
          style={{ ...inputStyle, width: 140, fontFamily: "monospace" }}
        />
        <span style={{ fontSize: 11, color: "var(--wc-text-faint)" }}>
          127.0.0.1 = this machine only; 0.0.0.0 = network (peers then need an OSC allowlist entry)
        </span>
      </Row>
      {error && <p role="alert" style={{ color: "#f87171", fontSize: 12 }}>{error}</p>}
    </Section>
  );
}
