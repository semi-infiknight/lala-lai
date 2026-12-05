// QLab-style masthead: the big GO button, the standby display, and the notes
// field of the standing-by cue. QLab 5 puts this at the top of the workspace
// window; its muscle memory is Space = GO, standby is "number • name", and the
// notes field always shows the operator instructions for the next cue.

import { useEffect, useRef, useState } from "react";
import { go, setCueNotes } from "../../lib/commands";
import { useWorkspaceStore } from "../../stores/workspaceStore";

export function Masthead({ onRefresh, disabled }: { onRefresh: () => void; disabled: boolean }) {
  const cues = useWorkspaceStore(s => s.cues);
  const playheadId = useWorkspaceStore(s => s.playheadCueId);
  const cueLists = useWorkspaceStore(s => s.cueLists);
  const activeListId = useWorkspaceStore(s => s.activeCueListId);
  const alwaysAudition = useWorkspaceStore(s => s.generalPrefs.always_audition);
  const doubleGoMs = useWorkspaceStore(s => s.generalPrefs.double_go_protection_ms);
  const workspaceId = useWorkspaceStore(s => s.workspaceInfo?.instance_id);

  const standby = playheadId ? cues.find(c => c.id === playheadId) : undefined;
  const isCart = cueLists.find(l => l.id === activeListId)?.mode === "cart";
  const label = alwaysAudition ? "Audition" : isCart ? "Preview" : "GO";

  // Red ring while double-GO protection is blocking, like QLab's GO button.
  const [blocked, setBlocked] = useState(false);
  const [notes, setNotes] = useState(standby?.notes ?? "");
  const [savedNotes, setSavedNotes] = useState<string | null>(null);
  const lastGoRef = useRef(0);
  const saveTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const notesInput = useRef<HTMLInputElement>(null);

  // QLab's "O" shortcut: jump to the standby cue's notes field.
  useEffect(() => {
    const focus = () => notesInput.current?.focus();
    window.addEventListener("lala-lai:focus-standby-notes", focus);
    return () => window.removeEventListener("lala-lai:focus-standby-notes", focus);
  }, []);

  useEffect(() => { setNotes(standby?.notes ?? ""); setSavedNotes(null); }, [standby?.id]);
  useEffect(() => {
    if (!blocked) return;
    const t = setTimeout(() => setBlocked(false), Math.max(doubleGoMs, 0));
    return () => clearTimeout(t);
  }, [blocked, doubleGoMs]);

  // Debounced notes save: the field commits a short pause after typing stops.
  useEffect(() => () => { if (saveTimer.current) clearTimeout(saveTimer.current); }, []);
  const commitNotes = (value: string) => {
    setNotes(value);
    if (saveTimer.current) clearTimeout(saveTimer.current);
    if (!standby || !workspaceId || !activeListId) return;
    const expected = savedNotes ?? standby.notes;
    saveTimer.current = setTimeout(async () => {
      try {
        const result = await setCueNotes(workspaceId, activeListId, standby.id, expected, value);
        if (result.status === "saved") { setSavedNotes(result.note); onRefresh(); }
        else setNotes(result.note);
      } catch (e) { console.error(e); }
    }, 600);
  };

  const fireGo = async () => {
    if (disabled) return;
    const now = Date.now();
    if (doubleGoMs > 0 && now - lastGoRef.current < doubleGoMs) { setBlocked(true); return; }
    lastGoRef.current = now;
    if (saveTimer.current) clearTimeout(saveTimer.current);
    await go().catch(console.error);
    onRefresh();
  };

  const greenRing = !disabled && !!standby;
  return (
    <div
      style={{
        display: "flex", alignItems: "stretch", gap: 10,
        padding: "6px 12px", flexShrink: 0,
        borderBottom: "1px solid var(--wc-border)",
        background: "var(--wc-bg)",
      }}
    >
      <button
        aria-label={label}
        disabled={disabled}
        onClick={() => void fireGo()}
        title={`${label} (Space)`}
        style={{
          width: 108, minHeight: 56, flexShrink: 0, fontSize: 20, fontWeight: 700,
          letterSpacing: "0.04em",
          color: "var(--wc-text-bright)",
          background: "var(--wc-bg-surface)",
          border: `3px solid ${blocked ? "#ef4444" : greenRing ? "var(--wc-accent)" : "var(--wc-border-strong)"}`,
          borderRadius: 8, cursor: disabled ? "default" : "pointer",
          boxShadow: blocked ? "0 0 10px rgba(239,68,68,0.4)" : "none",
          transition: "border-color 120ms, box-shadow 120ms",
        }}
      >{label}</button>
      <div style={{ display: "flex", flexDirection: "column", justifyContent: "center", minWidth: 0, flex: 1 }}>
        <div
          title="Standby — the cue the next GO starts"
          style={{
            fontSize: 15, fontWeight: 600, color: "var(--wc-text-bright)",
            overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap",
          }}
        >
          {standby
            ? `${standby.number ? standby.number + " • " : ""}${standby.name || "(unnamed)"}`
            : <span style={{ color: "var(--wc-text-faint)" }}>— nothing standing by —</span>}
        </div>
        <input
          ref={notesInput}
          aria-label="Standby notes"
          placeholder={standby ? "Notes for this cue…" : "No cue standing by"}
          disabled={!standby}
          value={notes}
          onChange={e => commitNotes(e.target.value)}
          style={{
            marginTop: 4, width: "100%",
            background: "transparent", border: "1px solid transparent",
            borderBottom: "1px solid var(--wc-border)", borderRadius: 3,
            color: "var(--wc-text-secondary)", fontSize: 12,
            padding: "2px 4px", outline: "none",
          }}
          onFocus={e => { e.currentTarget.style.borderBottomColor = "var(--wc-accent)"; }}
          onBlur={e => { e.currentTarget.style.borderBottomColor = "var(--wc-border)"; }}
        />
      </div>
    </div>
  );
}
