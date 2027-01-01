# QLab interaction inventory — menus, shortcuts, context menus

Every interactive surface in Lala Lai, mapped to its QLab 5 equivalent. This is the
interaction-level companion to [the screen inventory](../screenshots/README.md) (which
lists one capture per screen). Sources of truth in code: the menu builders in
`src/App.tsx` and `src/components/MenuBar/*`, the shortcut table in
`src/hooks/useKeyboardShortcuts.ts`, and the shared edit operations in
`src/lib/cueOperations.ts` (menus and shortcuts call the *same* functions, so they
cannot drift apart).

Key notation: **⌘ = Cmd on macOS, Ctrl on Linux/Windows** (see `commandModifier` in
`src/lib/shortcuts.ts`). ⇧ = Shift, ⌥ = Option/Alt, ⌃ = Control.

## Menu bar (seven menus, QLab 5 order)

Captured open, one dropdown each: `menu-file.png` … `menu-help.png`.

### File
| Item | Shortcut | QLab 5 equivalent |
|---|---|---|
| New Workspace | — | File → New Workspace |
| New from Template… | — | File → New from Template |
| Open… | ⌘O | File → Open |
| Open Recent ▸ (dynamic list) | — | File → Open Recent |
| Save | ⌘S | File → Save |
| Save As… | ⇧⌘S | File → Save As |
| Save as Template… | — | File → Save as Template |
| Saved revisions… | — | File → Saved Revisions |
| Cue review history… | — | (collaboration history) |
| Collect and Save… | — | File → Collect and Save |
| Review audio cue sheet… | — | (audio cue sheet review) |
| Export / Import workspace settings… | — | workspace settings transfer |
| QLab operator guide… | — | Help → QLab manual (guide entry) |
| Operator manual and tutorials… | — | Help → manual |
| Import QLab Workspace… (BETA) | — | File → Import |
| Check Workspace… | — | Tools → Check Workspace |
| Logs… | — | Tools → Logs |
| Preferences | ⌘, | QLab → Preferences |
| About Lala Lai | — | About |
| Quit | — | Quit |

### Edit
| Item | Shortcut |
|---|---|
| Undo / Redo | ⌘Z / ⌘Y (⇧⌘Z also redo) |
| Cut / Copy / Paste | ⌘X / ⌘C / ⌘V |
| Paste Cue Properties… | ⇧⌘V |
| Duplicate | ⌘D |
| Delete | Del |
| Select All | ⌘A |
| Find… / Find Next / Find Previous | ⌘F / ⌘G / ⇧⌘G |
| Group Selected / Ungroup | ⌥⌘G / — |

### View
| Item | Shortcut |
|---|---|
| Show Mode | F5 |
| Sidebar | ⌘L |
| Find Bar | ⌘F |
| Inspector | ⌘I |
| Output Surface | F9 |
| Workspace Launcher… | — |
| Move Selected Cues Up / Down | ⌥⌘↑ / ⌥⌘↓ |
| Full Screen | ⌃⌘F (F11 on Linux/Windows) |
| Reset played cue colors | — |

### Action (transport first, QLab order)
Go (Space) · Stop All Cues (Esc) · Pause All Cues ([) · Resume All Cues (]) ·
Panic All Cues · Hard Stop All Cues (Esc Esc) · Pause/Resume Selected Cue (P) ·
Preview Selected Cue (V) · Reset Workspace…

### Tools
Find… / Find Next / Find Previous · Paste Cue Properties… (⇧⌘V) · Launcher Window…
(⇧⌘1) · Workspace Status… (⇧⌘W) · Check Workspace… · Logs… · Mixer… · Cue List in New
Window… · Cart in New Window… · Stage Monitor… · Renumber All Cues · Renumber
Selected… · Clear All Cue Numbers · Jump to Selected Cue · Agent Access /
Collaboration… · Open Web Remote…

### Window
Minimize (⌘M) · Zoom · Launcher Window… (⇧⌘1) · live list of open windows (focus by
clicking)

### Help
QLab Operator Guide… · Operator Manual and Tutorials… · Keyboard Shortcuts… · Web
Remote and OSC Dictionary… · About Lala Lai

## Keyboard shortcuts (desk)

Implemented in `useKeyboardShortcuts.ts`. All are ignored while a dialog is open or
while typing in an input/textarea/select (except ⌘F, which focuses the find bar first).

| Key | Action | QLab 5 |
|---|---|---|
| Space | GO (double-GO protection window from preferences) | Space = GO |
| Esc | Stop All; Esc again within 500 ms = Hard Stop All | Esc / Esc-Esc |
| S | stop selected cue; **double-tap** = hard stop selected ("Panic Selected") | S |
| L | load last selected: park playhead on it + preload (no start) | L |
| ⌥Space | audition GO: preview the playhead cue on the audition device | ⌥Space |
| O | focus standby cue's notes (masthead) | O |
| P | pause/resume selected cue (toggles on cue state) | P |
| [ | pause **all** cues | [ |
| ] | resume **all** cues | ] |
| V | preview selected cue on the audition device (toggle: stops a running preview) | V |
| G | "Go to cue" dialog | G |
| F5 | toggle Show Mode | F5 |
| F9 | toggle Output Surface window | F9 |
| F11 | full screen | ⌃⌘F |
| F1 | context help for the selected cue | F1 |
| ⌘O / ⌘S / ⇧⌘S | open / save / save as | same |
| ⌘, | preferences | ⌘, |
| ⌘I / ⌘L | toggle inspector / sidebar | ⌘I / ⌘L |
| ⌘N | new Audio cue | ⌘N (new cue) |
| ⌘A / ⌘X / ⌘C / ⌘V / ⇧⌘V / ⌘D / Del | select all, cut, copy, paste, paste properties, duplicate, delete | same |
| ⌘Z / ⌘Y / ⇧⌘Z | undo / redo | same |
| ⌘F, then Enter / ⌘G / ⇧⌘G | find, next match, previous match | ⌘F / ⌘G / ⇧⌘G |
| ⌘↑ / ⌘↓ | move playhead up / down | ⌘↑ / ⌘↓ |
| ⌥⌘↑ / ⌥⌘↓ | move selected cues up / down | View → Move Selected Cues |
| ⌥⌘G | group selected | ⌥⌘G |
| ⇧⌘1 | Launcher window | ⇧⌘1 |
| ⇧⌘W | Workspace Status (cue monitor) | ⇧⌘W |
| Plain letter/digit/F-key (no modifiers) | fire that cue's **hotkey** in the active list | QLab cue hotkeys |

**Cue hotkeys** (`cueHotkey` in `src/lib/shortcuts.ts`): digits 0–9, letters A–Z except
G/P/S (reserved for Goto/Pause/Stop), F2–F8 and F13–F24, each optionally with Shift
(e.g. ⇧A). Caps Lock changes the label, never the binding. Hotkeys fire only in the
active cue list of the focused workspace.

**In Show Mode** only a reduced set passes through (`isShowShortcut`):
Space, Esc, F5, F9, S, P, [, ], G, plus ⌘↑/⌘↓ — everything else is left to the run sheet.

### Verified against the QLab 5.6.5 manual — and remaining deviations

Bindings above were cross-checked against qlab.app's QLab 5 keyboard-shortcuts page
(via search snippets; qlab.app blocks direct automated reads). Deliberate
deviations and remaining gaps, so nobody re-litigates them later:

- **Inline column-edit letters** (N cue number, Q name, T target, E pre-wait,
  D duration, C continue mode) stay on double-click cell editing: as bare letters
  they would clash with assignable cue hotkeys (N/Q/T/E/D/C are all hotkey letters).
- **⇧V "Audition Preview Selected"** (only meaningful in an always-audition
  workspace; plain V already previews on the audition device) — not bound.
- L / double-tap S / ⌥Space are co-opted by cue hotkeys when the cue list has
  focus and a cue in the active list owns that key (same rule as QLab's
  co-opted shortcuts).
- **⌘K toolbox** → the sidebar (⌘L); **⇧⌘[ / ⇧⌘] edit/show mode** → F5 for show mode
  (there is no separate edit mode).
- Esc double-tap = hard stop all matches QLab's "Panic All" (unchangeable there too).

## Cue-list interactions

- **Click** selects; **⌘-click** toggles in selection; **⇧-click** range-selects;
  **⌘A** selects all. Selected rows show the playhead arrow on the first selected cue.
- **Right-click** opens the context menu (captured: `20-cue-context-menu.png`):
  Add Cue ▸ (all types) / Add Cue Above / Add Cue Below, Create Cue Targeting This…,
  Renumber…, Set Playhead Here, Assign … File…, Copy/Cut Cue(s), Preview Cue (auditions
  on the audition device), Paste Cue Properties…, Duplicate, Delete, Group/Ungroup,
  Remove from Group.
- **Column header ⋯ button** opens the column menu (captured: `21-column-menu.png`):
  visibility toggles plus drag-free reorder; the default column set and order match
  QLab 5 (playhead, LED, type, #, name, target, pre-wait, duration, post-wait, C) and
  persist in localStorage (`lalaLai_column_config_v3`).
- **Cue toolbar** (above the list) has one accent-colored button per cue type —
  Audio, Video, Image, Camera, Mic, Light, Fade, Stop, Wait, Group, MIDI, MIDI File,
  OSC, Timecode, Text, Memo, Devamp, Script, and the command cues Start/Pause/Resume/
  Load/Reset/Goto/Arm/Disarm/Target (`CUE_TYPE_COLORS` in `src/lib/types.ts` is the
  single source of truth for toolbar and context menu).

## Dialogs and panels (probe-opened captures)

Go-to-cue (G) `30-goto-dialog.png` · Logs `25-logs.png` · Check Workspace `26-check-workspace.png` ·
About `27-about.png` · Saved revisions `28-saved-revisions.png` · Cue review history
`29-cue-review-history.png` · Cue monitor / Workspace Status `22-cue-monitor.png` ·
Mixer window `24-mixer-window.png` · Preferences window `11-preferences-window.png` ·
Agent panel `12-agent-panel.png` · Inspector tabs: Levels `37-inspector-levels.png`,
Fade `38-inspector-fade.png`, Geometry `39-inspector-geometry.png`, Audio FX
`40-inspector-audio-fx.png` (probe keys `levelstab`/`fadetab`/`geotab`/`fxtab` select
the cue and fire `lala-lai:inspector-tab`).

## Headless verification note

Every menu above was opened and captured from the debug build running headless
(Xvfb + xdotool); dropdowns were verified by pixel-diff against the closed state, and
panel probes by seeding the `lala-lai:probe` localStorage key that `App.tsx` consumes
(see `docs/screenshots/README.md`). Synthesized XTEST key events do not reach the
WebKitGTK webview in that sandbox, so the *keyboard* rows above are verified through
their menu/menu-path equivalents plus unit tests on the shared operation functions;
on real hardware the keys themselves should be spot-checked once (⌥⌘↑/↓ and ⇧⌘1 in
particular).
