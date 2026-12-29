// "Help" menu-bar dropdown — QLab 5's Help menu: documentation, shortcuts,
// web remote, and About.

import { MenuBarMenu, type MenuBarItem } from "./MenuBarMenu";

interface Props {
  onOperatorGuide: () => void;
  onManual: () => void;
  onShortcuts: () => void;
  onWebRemoteDocs: () => void;
  onAbout: () => void;
}

export function HelpMenu(props: Props) {
  const items: MenuBarItem[] = [
    { type: "item", label: "QLab Operator Guide…", onClick: props.onOperatorGuide },
    { type: "item", label: "Operator Manual and Tutorials…", onClick: props.onManual },
    { type: "item", label: "Keyboard Shortcuts…", onClick: props.onShortcuts },
    { type: "item", label: "Web Remote and OSC Dictionary…", onClick: props.onWebRemoteDocs },
    { type: "separator" },
    { type: "item", label: "About Lala Lai", onClick: props.onAbout },
  ];

  return <MenuBarMenu label="Help" items={items} minWidth={260} />;
}
