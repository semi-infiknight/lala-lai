# Full screen inventory — every QLab screen vs Lala Lai

Captured live from the debug build running headless (Xvfb) with the bundled
`Operator rehearsal.lalalai` show (captures refreshed 2026-12-28 on a build that
also ships the crosspoint matrix and Bonjour discovery). QLab's own screenshots are
(c) Figure 53 and are not copied; only Lala Lai captures are committed.

## Captured here

| Screenshot | Screen | Lala Lai component |
|---|---|---|
| `01-desk-workspace.png` | Main workspace: menu bar, masthead GO, cue toolbar, cue list, inspector dock, sidebar, transport bar | `App.tsx` + `Transport/Masthead.tsx` + `CueList/CueListView.tsx` + `Inspector/InspectorPanel.tsx` + `Sidebar/Sidebar.tsx` + `Transport/TransportBar.tsx` |
| `02-show-mode.png` | Show Mode run sheet (F5) | `ShowMode/ShowModeView.tsx` |
| `03-inspector-cue-selected.png` | Inspector with a cue selected (tab strip + fields) | `Inspector/InspectorPanel.tsx` |
| `04-find-bar.png` | Find bar (Ctrl+F) | `CueList/CueFindBar.tsx` |
| `05-workspace-launcher.png` | Workspace launcher (start with no file / View menu) | `Operator/WorkspaceLauncher.tsx` |
| `09-preferences.png` | Preferences modal (Ctrl+,) | `Preferences/PreferencesModal.tsx` (incl. OutputPatchesPanel, WebRemoteSection) |
| `10-go-running.png` | Desk mid-GO with a running cue | transport state via `Transport/` |

## qlab.app/overview/ feature screens — all built

| QLab overview screenshot | QLab screen | Lala Lai equivalent | Status |
|---|---|---|---|
| hero | Workspace (cue list + inspector) | main desk window (above) | Shipped |
| `audio` | Audio Patch window (crosspoint grid) | `OutputPatches/OutputPatchesPanel.tsx` in Preferences — channel-list editor + M/S mute-solo | Shipped — crosspoint matrix grid via the ⊞ toggle (`OutputPatches/CrosspointMatrix.tsx`) |
| `video` | Geometry inspector (Mode/Layer/Opacity/Translation/Scale/Rotation/Anchor) | `Inspector/GeometryTab.tsx`, `LayerTab.tsx`; output windows via `output_engine` + `StageMonitorWindow.tsx` | Shipped |
| `lighting` (curve UI) | Fade Curve editor | `Curve/CurveEditor.tsx` + `CurveEditorDock.tsx` + `common/CurveSelect.tsx` + `Inspector/FadeTab.tsx` | Shipped |
| `collaboration` | Connect to Remote Workspace (Bonjour) | `Operator/AgentPanel.tsx` — LAN address + per-grant Bearer token; `tools/lala-lai-inspect review` | Shipped — Bonjour/mDNS advertise + browse (`mdns.rs`, `agent_review_discover`, `lala-lai-inspect discover`, "Browse LAN" in Agent access) |
| `workflow` (cart) | Cue Cart | `CueList/CartView.tsx` + `CartLayoutControls.tsx` + `CueListTabs.tsx` (`openCartWindow`) | Shipped |
| `object-audio` | Objects tab (speaker map, waypoints, faders) | `Inspector/AudioMapEditor.tsx` + `PointPanner.tsx` + `MapMotionFields.tsx` + `LevelsTab.tsx`/`LevelMatrixGrid.tsx` | Shipped |

## Rest of the QLab 5 screen set — all built

| QLab screen | Lala Lai equivalent |
|---|---|
| Inspector tabs: Basics, Triggers, I/O, Levels, Curve, Geometry, Text, Video FX, Notes, MIDI, OSC, Timecode, Arm/Devamp, Group timeline | `Inspector/`: BasicsTab, TriggersTab, LevelsTab, FadeTab/FadeCueTab, GeometryTab, LayerTab, TextTab, AudioEffectsTab, CueNotesField, MidiTab/MidiFileTab, OscTab, TimecodeTab, TimeTab, DevampTab, GroupTab/GroupTimelineTab, … |
| Lighting patch / fixture library / light cue editor | `Lighting/`: LightingPanel, FixturePatch, FixtureDashboard, FixtureProfile, LightCommandEditor, FixtureColorControl, GroupManager |
| Video surface / stage editor + projector outputs | `output_engine` (GL regions, warp, masks, blend) + `windows/StageMonitorWindow.tsx` + web-remote `/stage.mjpeg` |
| Cue list in own window / sequential playback window | `windows/CueListWindow.tsx`, `windows/SequentialListPlayback.tsx` |
| Mixer window (device meters, aux patches) | `windows/MixerWindow.tsx` (Transport bar → Mixer) |
| Float timer / cue monitor | `windows/FloatTimer.tsx`, `Operator/CueMonitor.tsx` |
| Stage confidence monitor | `Operator/StageConfidence.tsx` (+ `openStageMonitor` window) |
| Agent access / remote review panel | `Operator/AgentPanel.tsx` |
| Logs, Health banner, Preflight/Check Workspace, Import (QLab), About, Update | `Logs/`, `Health/`, `Preflight/`, `Import/`, `About/`, `Update/` |
| Show Mode (run sheet) | `ShowMode/ShowModeView.tsx` (F5) — captured above |
| Saved revisions / review history / collect-and-save dialogs | `Operator/` + File menu items |

Panel-level captures for the non-captured rows can be produced by the same
headless run (Xvfb + xdotool) or on the hardware pass; the components above
are the shipped screens.
