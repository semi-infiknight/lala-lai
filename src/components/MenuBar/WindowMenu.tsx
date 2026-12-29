// "Window" menu-bar dropdown — QLab 5's Window menu: window chrome actions,
// the Launcher window (⇧⌘1), and the list of open windows for this app.

import { useState } from "react";
import { getAllWindows, getCurrentWindow, type Window as TauriWindow } from "@tauri-apps/api/window";

import { MenuBarMenu, type MenuBarItem } from "./MenuBarMenu";
import { modifierLabel as mod } from "../../lib/shortcuts";

interface Props {
  onOpenLauncher: () => void;
}

async function listOpenWindows(): Promise<TauriWindow[]> {
  try {
    const all = await getAllWindows();
    return all.filter((w) => w.label !== "main");
  } catch {
    return [];
  }
}

export function WindowMenu({ onOpenLauncher }: Props) {
  const [windows, setWindows] = useState<TauriWindow[]>([]);

  const refresh = () => {
    void listOpenWindows().then(setWindows).catch(() => setWindows([]));
  };

  const items: MenuBarItem[] = [
    { type: "item", label: "Minimize", shortcut: `${mod}+M`,
      onClick: () => { void getCurrentWindow().minimize().catch(console.error); } },
    { type: "item", label: "Zoom",
      onClick: () => { void getCurrentWindow().toggleMaximize().catch(console.error); } },
    { type: "separator" },
    { type: "item", label: "Launcher Window…", shortcut: `${mod}+Shift+1`, onClick: onOpenLauncher },
    { type: "separator" },
    ...(windows.length > 0
      ? windows.map((w) => ({
          type: "item" as const,
          label: w.label,
          onClick: () => { void w.setFocus().catch(console.error); },
        }))
      : [{ type: "item" as const, label: "No other windows open", disabled: true, onClick: () => {} }]),
  ];

  return <MenuBarMenu label="Window" items={items} minWidth={220} onOpen={refresh} />;
}
