// "Tools" menu-bar dropdown — QLab 5's Tools menu: workflow tools (Find, Paste
// Cue Properties), the renumber / jump-to-cue tools, and the tool windows
// (Launcher, Workspace Status, Check Workspace, Logs, Mixer, cue-list windows,
// stage monitor, collaboration, web remote).

import { useState } from "react";

import {
  clearAllCueNumbers,
  findNavigate,
  movePlayheadToSelection,
  renumberAll,
} from "../../lib/cueOperations";
import {
  openCartWindow,
  openMixerWindow,
  openSequentialWindow,
  openStageMonitor,
} from "../../lib/commands";
import { useWorkspaceStore } from "../../stores/workspaceStore";
import { MenuBarMenu, type MenuBarItem } from "./MenuBarMenu";
import { RenumberDialog } from "../CueList/RenumberDialog";
import { modifierLabel as mod } from "../../lib/shortcuts";

interface Props {
  onDone: () => void;
  onFind: () => void;
  onPasteProperties: () => void;
  onOpenLauncher: () => void;
  onOpenPreflight: () => void;
  onOpenLogs: () => void;
  onOpenAgent: () => void;
  onWebRemote: () => void;
}

export function ToolsMenu(props: Props) {
  const { onDone } = props;
  const [renumberOpen, setRenumberOpen] = useState(false);
  const selectedIds = useWorkspaceStore((s) => s.selectedCueIds);
  const hasSelection = useWorkspaceStore((s) => s.selectedCueId !== null);
  const workspaceId = useWorkspaceStore((s) => s.workspaceInfo?.instance_id);
  const activeCueListId = useWorkspaceStore((s) => s.activeCueListId);
  const activeListMode = useWorkspaceStore((s) => s.cueLists.find((l) => l.id === s.activeCueListId)?.mode);
  const videoOutputs = useWorkspaceStore((s) => s.videoOutputs);

  const items: MenuBarItem[] = [
    { type: "item", label: "Find…", shortcut: `${mod}+F`, onClick: props.onFind },
    { type: "item", label: "Find Next", shortcut: `${mod}+G`, onClick: () => findNavigate(1) },
    { type: "item", label: "Find Previous", shortcut: `${mod}+Shift+G`, onClick: () => findNavigate(-1) },
    { type: "separator" },
    { type: "item", label: "Paste Cue Properties…", shortcut: `${mod}+Shift+V`, disabled: !hasSelection,
      onClick: props.onPasteProperties },
    { type: "separator" },
    { type: "item", label: "Launcher Window…", shortcut: `${mod}+Shift+1`, onClick: props.onOpenLauncher },
    { type: "item", label: "Workspace Status…", shortcut: `${mod}+Shift+W`,
      onClick: () => window.dispatchEvent(new CustomEvent("lala-lai:open-cue-monitor")) },
    { type: "item", label: "Check Workspace…", disabled: !workspaceId, onClick: props.onOpenPreflight },
    { type: "item", label: "Logs…", onClick: props.onOpenLogs },
    { type: "separator" },
    { type: "item", label: "Mixer…", disabled: !workspaceId,
      onClick: () => { void openMixerWindow().catch(console.error); } },
    { type: "item", label: "Cue List in New Window…", disabled: !activeCueListId || activeListMode === "cart",
      onClick: () => { if (activeCueListId) void openSequentialWindow(activeCueListId).catch(console.error); } },
    { type: "item", label: "Cart in New Window…", disabled: !activeCueListId || activeListMode !== "cart",
      onClick: () => { if (activeCueListId) void openCartWindow(activeCueListId).catch(console.error); } },
    { type: "item", label: "Stage Monitor…", disabled: !workspaceId || videoOutputs.length === 0,
      onClick: () => {
        const out = videoOutputs[0];
        if (workspaceId && out) void openStageMonitor(workspaceId, out.id).catch(console.error);
      } },
    { type: "separator" },
    { type: "item", label: "Renumber All Cues", onClick: () => void renumberAll(onDone) },
    { type: "item", label: "Renumber Selected…", disabled: selectedIds.length === 0,
      onClick: () => setRenumberOpen(true) },
    { type: "item", label: "Clear All Cue Numbers", onClick: () => void clearAllCueNumbers(onDone) },
    { type: "separator" },
    { type: "item", label: "Jump to Selected Cue", disabled: !hasSelection,
      onClick: () => void movePlayheadToSelection(onDone) },
    { type: "separator" },
    { type: "item", label: "Agent Access / Collaboration…", disabled: !workspaceId, onClick: props.onOpenAgent },
    { type: "item", label: "Open Web Remote…", disabled: !workspaceId, onClick: props.onWebRemote },
  ];

  return (
    <>
      <MenuBarMenu label="Tools" title="Workflow tools and tool windows" items={items} minWidth={250} />
      {renumberOpen && (
        <RenumberDialog
          targetIds={selectedIds}
          onClose={() => setRenumberOpen(false)}
          onRefresh={onDone}
        />
      )}
    </>
  );
}
