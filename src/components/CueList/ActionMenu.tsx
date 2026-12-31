// "Action" menu-bar dropdown — workspace transport actions (Go, Stop, Panic…),
// matching QLab 5's Action menu. Selection edits live in the Edit menu and the
// cue-list-wide tools (renumber, jump, windows) in the Tools menu.

import { confirm, message } from "@tauri-apps/plugin-dialog";

import { go, hardStopAll, panicAll, pauseAll, resetWorkspaceTransport, resumeAll, stopAll } from "../../lib/commands";
import { previewSelected, togglePauseSelected } from "../../lib/cueOperations";
import { useWorkspaceStore } from "../../stores/workspaceStore";
import { MenuBarMenu, type MenuBarItem } from "../MenuBar/MenuBarMenu";

export function ActionMenu({ onDone }: { onDone: () => void }) {
  const workspaceId = useWorkspaceStore((s) => s.workspaceInfo?.instance_id);
  const selectedCueId = useWorkspaceStore((s) => s.selectedCueId);
  const selectedCueType = useWorkspaceStore((s) => s.cues.find((c) => c.id === s.selectedCueId)?.cue_type);
  const previewable = selectedCueType === "audio" || selectedCueType === "video"
    || selectedCueType === "group" || selectedCueType === "fade";

  async function resetWorkspace() {
    if (!workspaceId) return;
    try {
      if (await confirm("Stop playback in every list, clear temporary cue changes, and return to the first cue in each list?", {
        title: "Reset Workspace", kind: "warning",
      })) {
        await resetWorkspaceTransport(workspaceId);
      }
    } catch (error) {
      await message(String(error), { title: "Reset Workspace", kind: "error" });
    }
  }

  const items: MenuBarItem[] = [
    { type: "item", label: "Go", shortcut: "Space",
      onClick: () => { void go().then(onDone).catch(console.error); } },
    { type: "item", label: "Stop All Cues", shortcut: "Esc",
      onClick: () => { void stopAll().then(onDone).catch(console.error); } },
    { type: "item", label: "Pause All Cues", shortcut: "[",
      onClick: () => { void pauseAll().then(onDone).catch(console.error); } },
    { type: "item", label: "Resume All Cues", shortcut: "]",
      onClick: () => { void resumeAll().then(onDone).catch(console.error); } },
    { type: "item", label: "Panic All Cues",
      onClick: () => { void panicAll().then(onDone).catch(console.error); } },
    { type: "item", label: "Hard Stop All Cues", shortcut: "Esc Esc",
      onClick: () => { void hardStopAll().then(onDone).catch(console.error); } },
    { type: "separator" },
    { type: "item", label: "Pause/Resume Selected Cue", shortcut: "P", disabled: !selectedCueId,
      onClick: () => { void togglePauseSelected(onDone); } },
    { type: "item", label: "Preview Selected Cue", shortcut: "V", disabled: !previewable,
      onClick: () => { void previewSelected(onDone); } },
    { type: "separator" },
    { type: "item", label: "Reset Workspace…", disabled: !workspaceId,
      onClick: () => void resetWorkspace() },
  ];

  return (
    <MenuBarMenu label="Action" title="Transport actions for the workspace" items={items} minWidth={220} />
  );
}
