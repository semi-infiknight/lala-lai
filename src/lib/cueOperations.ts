// Edit operations on the cue list, shared by the keyboard shortcuts and the
// Edit / Action menus.
//
// They live here rather than inside `useKeyboardShortcuts` so a menu entry and
// its shortcut cannot drift apart: "Delete" asking for confirmation in one
// place but not the other is exactly the kind of divergence this prevents.
// Each reads the current selection from the store itself, so callers only pass
// what they cannot know (the refresh callback, the confirm-before-delete
// preference).

import { confirm } from "@tauri-apps/plugin-dialog";

import type { BatchEdit, CueJson, TargetingPreset } from "./batchEdit";
import { planBatch } from "./batchEdit";
import {
  addTargetingCue,
  auditionRunning,
  clearCueNumbers,
  copyCue,
  duplicateCue,
  getCue,
  getMachineAudioConfig,
  duplicateCues,
  groupCues,
  moveCues,
  pasteCue,
  pauseCue,
  previewCue,
  redo,
  removeCue,
  removeCues,
  renumberCues,
  resumeCue,
  setPlayhead,
  stopPreview,
  undo,
  ungroup,
  updateCues,
} from "./commands";
import { useWorkspaceStore } from "../stores/workspaceStore";

type Refresh = () => void;

async function restoreHistory(command: () => Promise<void>, onRefresh: Refresh) {
  try {
    await command();
    useWorkspaceStore.setState({ historyNotice: null });
    onRefresh();
  } catch (error) {
    useWorkspaceStore.setState({ historyNotice: String(error) });
  }
}

export const undoAction = (onRefresh: Refresh) => restoreHistory(undo, onRefresh);
export const redoAction = (onRefresh: Refresh) => restoreHistory(redo, onRefresh);

export async function copySelection() {
  const { selectedCueId } = useWorkspaceStore.getState();
  if (!selectedCueId) return;
  await copyCue(selectedCueId).catch(console.error);
}

export async function pasteAfterSelection(onRefresh: Refresh) {
  const { selectedCueId } = useWorkspaceStore.getState();
  await pasteCue(selectedCueId).catch(console.error);
  onRefresh();
}

/**
 * Cut = copy the selection to the internal clipboard, then delete it — the
 * same pair QLab's Edit → Cut performs (⌘X).
 */
export async function cutSelection(onRefresh: Refresh, confirmFirst: boolean) {
  const { selectedCueId } = useWorkspaceStore.getState();
  if (!selectedCueId) return;
  await copyCue(selectedCueId).catch(console.error);
  await deleteSelection(onRefresh, confirmFirst);
}

/**
 * Move the selection one row up (-1) or down (+1) in the active cue list —
 * QLab's View → Move Selected Cues Up/Down (⌥⌘↑ / ⌥⌘↓).
 */
export async function moveSelection(onRefresh: Refresh, delta: -1 | 1) {
  const state = useWorkspaceStore.getState();
  const { cues, selectedCueId, selectedCueIds } = state;
  const ids = selectedCueIds.length > 0 ? selectedCueIds : selectedCueId ? [selectedCueId] : [];
  if (!ids.length) return;
  const indices = ids
    .map((id) => cues.findIndex((c) => c.id === id))
    .filter((i) => i >= 0)
    .sort((a, b) => a - b);
  if (!indices.length) return;
  const anchor = delta < 0 ? indices[0] : indices[indices.length - 1];
  if (delta < 0 && anchor === 0) return; // already at the top
  if (delta > 0 && anchor >= cues.length - 1) return; // already at the bottom
  // Down one row = insert before the row *after* the row below the selection;
  // past the end means "to the end of the list" (beforeId = null).
  const target = delta < 0 ? anchor - 1 : anchor + 2;
  const beforeId = target < cues.length ? cues[target].id : null;
  await moveCues(ids, beforeId).catch(console.error);
  onRefresh();
}

export async function duplicateSelection(onRefresh: Refresh) {
  const { selectedCueId, selectedCueIds } = useWorkspaceStore.getState();
  if (!selectedCueId) return;
  if (selectedCueIds.length > 1) {
    await duplicateCues(selectedCueIds).catch(console.error);
  } else {
    await duplicateCue(selectedCueId).catch(console.error);
  }
  onRefresh();
}

/** Delete the selection from the workspace displayed before confirmation. */
export async function deleteSelection(onRefresh: Refresh, confirmFirst: boolean) {
  const selection = useWorkspaceStore.getState();
  const { selectedCueId, selectedCueIds, activeCueListId } = selection;
  const workspaceId = selection.workspaceInfo?.instance_id;
  if (!selectedCueId || !workspaceId || !activeCueListId) return false;

  const multiple = selectedCueIds.length > 1;
  if (confirmFirst) {
    const message = multiple ? `Delete ${selectedCueIds.length} cues?` : "Delete this cue?";
    const ok = await confirm(message, { title: "Confirm Delete", kind: "warning" });
    if (!ok) return false;
  }
  try {
    if (multiple) {
      await removeCues(workspaceId, activeCueListId, selectedCueIds);
    } else {
      await removeCue(workspaceId, activeCueListId, selectedCueId);
    }
  } catch (error) {
    useWorkspaceStore.setState({ historyNotice: String(error) });
    return false;
  }
  const current = useWorkspaceStore.getState();
  if (current.workspaceInfo?.instance_id === workspaceId && current.activeCueListId === activeCueListId) {
    current.setSelectedCueId(null);
    current.setSelectedCueIds([]);
    useWorkspaceStore.setState({ historyNotice: null });
    onRefresh();
  }
  return true;
}

export function selectAllCues() {
  const { cues, setSelectedCueIds } = useWorkspaceStore.getState();
  setSelectedCueIds(cues.map((c) => c.id));
}

export async function groupSelection(onRefresh: Refresh) {
  const { selectedCueIds, setSelectedCueId, setSelectedCueIds } = useWorkspaceStore.getState();
  if (selectedCueIds.length === 0) return;
  const newGroupId = await groupCues(selectedCueIds).catch(() => null);
  if (!newGroupId) return;
  // Selecting the fresh group leaves the operator on what they just made,
  // rather than on cues that are now one level down.
  setSelectedCueId(newGroupId);
  setSelectedCueIds([newGroupId]);
  onRefresh();
}

export async function ungroupSelection(onRefresh: Refresh) {
  const { selectedCueId, setSelectedCueId, setSelectedCueIds } = useWorkspaceStore.getState();
  if (!selectedCueId) return;
  await ungroup(selectedCueId).catch(console.error);
  setSelectedCueId(null);
  setSelectedCueIds([]);
  onRefresh();
}

/** `true` when the current selection is a single Group cue. */
export function selectionIsGroup(): boolean {
  const { cues, selectedCueId, selectedCueIds } = useWorkspaceStore.getState();
  if (!selectedCueId || selectedCueIds.length > 1) return false;
  return cues.find((c) => c.id === selectedCueId)?.cue_type === "group";
}

/**
 * Point the Playhead at the selected cue. Selection and Playhead are
 * independent by design, so re-aligning them is an explicit action.
 */
/** Dispatch a find-bar navigation (⌘G / ⇧⌘G) — CueFindBar listens for this. */
export function findNavigate(delta: -1 | 1) {
  window.dispatchEvent(new CustomEvent("lala-lai:find-nav", { detail: { dir: delta } }));
}

/** QLab 5 "Pause/Resume Selected" (P): toggles the single selected cue. */
export async function togglePauseSelected(onRefresh: Refresh) {
  const { selectedCueId, cues } = useWorkspaceStore.getState();
  if (!selectedCueId) return;
  const cue = cues.find((c) => c.id === selectedCueId);
  if (!cue) return;
  if (cue.state === "running") await pauseCue(selectedCueId);
  else if (cue.state === "paused") await resumeCue(selectedCueId);
  else return;
  onRefresh();
}

// Audition (preview) voices in flight, per cue, so V can toggle stop.
const previewVoices = new Map<string, string>();

/** QLab 5 "Preview Selected" (V): audition the selected cue on the audition
 * device; pressing V again while that preview is running stops it. */
export async function previewSelected(onRefresh: Refresh) {
  const { selectedCueId, cues } = useWorkspaceStore.getState();
  if (!selectedCueId) return;
  const cue = cues.find((c) => c.id === selectedCueId);
  if (!cue) return;
  const existing = previewVoices.get(selectedCueId);
  if (existing) {
    let running = false;
    try { running = await auditionRunning(existing); } catch { running = false; }
    previewVoices.delete(selectedCueId);
    if (running) {
      await stopPreview(existing);
      onRefresh();
      return;
    }
  }
  const cfg = await getMachineAudioConfig().catch(() => null);
  const device = cfg?.audition_device_id ?? "";
  try {
    const voiceId = await previewCue(selectedCueId, crypto.randomUUID(), device, 0);
    previewVoices.set(selectedCueId, voiceId);
  } catch (error) {
    useWorkspaceStore.setState({ historyNotice: String(error) });
  }
  onRefresh();
}

export async function movePlayheadToSelection(onRefresh: Refresh) {
  const { selectedCueId, setPlayheadCueId, cueLists, activeCueListId } = useWorkspaceStore.getState();
  const list = cueLists.find(list => list.id === activeCueListId);
  if (!selectedCueId || (list?.mode === "cart" && !list.chain_cart_cues)) return;
  await setPlayhead(selectedCueId).catch(console.error);
  setPlayheadCueId(selectedCueId);
  onRefresh();
}

export async function renumberAll(onRefresh: Refresh) {
  await renumberCues().catch(console.error);
  onRefresh();
}

export async function clearAllCueNumbers(onRefresh: Refresh) {
  await clearCueNumbers().catch(console.error);
  onRefresh();
}

/** Full serialised data of `ids`, in order — what batch edits plan against. */
export async function loadCueJson(ids: string[]): Promise<CueJson[]> {
  const cues = await Promise.all(ids.map((id) => getCue(id) as Promise<unknown>));
  return cues as CueJson[];
}

/** Apply one edit to every cue of `ids` it fits, as a single undo step. */
export async function applyBatchEdit(ids: string[], edit: BatchEdit, onRefresh: Refresh) {
  const cues = await loadCueJson(ids).catch((e) => { console.error(e); return []; });
  const edits = planBatch(edit, cues);
  if (edits.length === 0) return;
  try {
    await updateCues(edits);
    useWorkspaceStore.setState({ historyNotice: null });
  } catch (error) {
    useWorkspaceStore.setState({ historyNotice: String(error) });
  }
  onRefresh();
}

/** Create a cue aimed at `ids` (a Fade Out for the selection…) and select it. */
export async function createTargetingCue(ids: string[], preset: TargetingPreset, onRefresh: Refresh) {
  if (ids.length === 0) return;
  const newId = await addTargetingCue(preset.cueType, ids, preset.properties).catch((e) => {
    console.error(e);
    return null;
  });
  if (!newId) return;
  const { setSelectedCueId, setSelectedCueIds } = useWorkspaceStore.getState();
  setSelectedCueId(newId);
  setSelectedCueIds([newId]);
  onRefresh();
}
