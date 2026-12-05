// QLab-style workspace sidebar (right side of the workspace window): workspace
//-wide transport buttons on top (Reset, Pause All, Resume All, Panic), then two
// tabs — "Lists" (the workspace's cue lists and carts, ⌘L in QLab) and
// "Active Cues" (everything currently playing or paused).

import { useState } from "react";
import {
  addCueList, panicAll, pauseAll, resetWorkspaceTransport, resumeAll, setActiveCueList,
} from "../../lib/commands";
import { useWorkspaceStore } from "../../stores/workspaceStore";
import { ActiveCuesView } from "../ActiveCues/ActiveCuesView";

const btn: React.CSSProperties = {
  flex: 1, padding: "4px 6px", fontSize: 11, cursor: "pointer",
  background: "var(--wc-bg-surface)", color: "var(--wc-text)",
  border: "1px solid var(--wc-border-strong)", borderRadius: 4,
};

export function Sidebar({ onRefresh, workspaceId }: {
  onRefresh: () => void;
  workspaceId: string | undefined;
}) {
  const cueLists = useWorkspaceStore(s => s.cueLists);
  const activeListId = useWorkspaceStore(s => s.activeCueListId);
  const refreshCueLists = useWorkspaceStore(s => s.refreshCueLists);
  const cues = useWorkspaceStore(s => s.cues);
  const [tab, setTab] = useState<"lists" | "active">("lists");
  const [error, setError] = useState("");

  const act = async (action: () => Promise<unknown>) => {
    setError("");
    try { await action(); }
    catch (cause) { setError(String(cause)); }
    onRefresh();
  };

  const tabBtn = (id: "lists" | "active", label: string) => (
    <button
      key={id}
      onClick={() => setTab(id)}
      style={{
        flex: 1, padding: "4px 8px", fontSize: 11, cursor: "pointer",
        background: tab === id ? "var(--wc-bg-hover)" : "transparent",
        color: tab === id ? "var(--wc-text-bright)" : "var(--wc-text-muted)",
        border: "none", borderBottom: `2px solid ${tab === id ? "var(--wc-accent)" : "transparent"}`,
      }}
    >{label}</button>
  );

  return (
    <div
      style={{
        width: 264, flexShrink: 0, display: "flex", flexDirection: "column",
        borderLeft: "1px solid var(--wc-border)", background: "var(--wc-bg)",
        overflow: "hidden",
      }}
    >
      <div style={{ display: "flex", gap: 4, padding: 6 }}>
        <button style={btn} title="Hard-stop all running cues, reset temporary properties, return every playhead to its first cue (Reset)"
          disabled={!workspaceId}
          onClick={() => workspaceId && void act(() => resetWorkspaceTransport(workspaceId))}>Reset</button>
        <button style={btn} title="Pause all running cues in every list (Pause All)"
          disabled={!cues.some(c => c.state === "running")}
          onClick={() => void act(pauseAll)}>Pause All</button>
        <button style={btn} title="Resume all paused cues in every list (Resume All)"
          disabled={!cues.some(c => c.state === "paused")}
          onClick={() => void act(resumeAll)}>Resume All</button>
        <button style={{ ...btn, color: "#ef4444" }} title="Panic: fade and stop every running cue (Panic)"
          disabled={!cues.some(c => c.state === "running" || c.state === "paused")}
          onClick={() => void act(panicAll)}>Panic</button>
      </div>
      <div style={{ display: "flex", borderBottom: "1px solid var(--wc-border)", flexShrink: 0 }}>
        {tabBtn("lists", `Lists (${cueLists.length})`)}
        {tabBtn("active", "Active Cues")}
      </div>
      {error && <div style={{ padding: "4px 8px", fontSize: 11, color: "#ef4444" }}>{error}</div>}
      {tab === "lists" ? (
        <div style={{ flex: 1, overflowY: "auto", padding: "4px 0" }}>
          {cueLists.map(list => (
            <button
              key={list.id}
              onClick={() => {
                if (list.id !== activeListId) void act(async () => { await setActiveCueList(list.id); });
                else onRefresh();
              }}
              style={{
                display: "flex", width: "100%", alignItems: "center", gap: 6,
                padding: "6px 10px", cursor: "pointer", textAlign: "left", fontSize: 12,
                background: list.id === activeListId ? "var(--wc-bg-hover)" : "transparent",
                color: list.id === activeListId ? "var(--wc-text-bright)" : "var(--wc-text)",
                border: "none", borderLeft: `3px solid ${list.id === activeListId ? "var(--wc-accent)" : "transparent"}`,
              }}
            >
              <span style={{ fontSize: 10, color: "var(--wc-text-faint)" }}>{list.mode === "cart" ? "▦" : "☰"}</span>
              <span style={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                {list.name}{list.number ? ` (${list.number})` : ""}
              </span>
            </button>
          ))}
          <button
            onClick={() => void act(async () => {
              await addCueList(`Cue List ${cueLists.length + 1}`);
              await refreshCueLists();
            })}
            style={{
              display: "block", width: "100%", padding: "6px 10px", fontSize: 11,
              cursor: "pointer", background: "transparent", color: "var(--wc-text-muted)",
              border: "none", borderTop: "1px solid var(--wc-border)",
            }}
          >+ New Cue List…</button>
        </div>
      ) : (
        <div style={{ flex: 1, overflowY: "auto" }}>
          <ActiveCuesView />
        </div>
      )}
    </div>
  );
}
