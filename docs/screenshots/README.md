# Full screen inventory — every QLab screen vs Lala Lai

Captured live from the debug build running headless (Xvfb + xdotool) with the bundled
`Operator rehearsal.lalalai` show (captures refreshed 2026-12-28 on the v1.4.46 build —
crosspoint matrix, Bonjour discovery, `--version` smoke all included). QLab's own
screenshots are (c) Figure 53 and are not copied; only Lala Lai captures are committed.

Interaction-level inventory (every menu item, context menu, button, dialog, drag and shortcut) lives in `docs/operator-guide/qlab-interactions.md`.

Honesty note on "pixel-identical": QLab's exact pixel geometry is proprietary and can
only be measured on a Mac running QLab, so this repo ships **structural** parity — same
windows, same panels in the same places, same tab strips and column sets — verified
screen by screen below, plus fresh captures of each of our screens. Byte-level pixel
matching against QLab needs the hardware pass with QLab licensed on a Mac; do not claim
it from these captures.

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
| `11-preferences-window.png` | Preferences window (own window, category list left) | `Preferences/PreferencesModal.tsx` window |
| `12-agent-panel.png` | Agent access / cue-review panel open | `Operator/AgentPanel.tsx` (collaboration) |
| `14-inspector-audio-cue.png` | Inspector with an audio cue selected | `Inspector/InspectorPanel.tsx` + per-type tabs |
| `15-desk-cue-selected.png` | Desk with a cue selected (playhead row) | `CueList/CueListView.tsx` + `PlayheadIndicator.tsx` |
| `menu-file.png` … `menu-help.png` | Menu bar dropdowns: File, Edit, View, Action, Tools, Window, Help — all probed open on this build | `App.tsx` row 1 + `MenuBar/*` + `CueList/ActionMenu.tsx` |
| `20-cue-context-menu.png` | Right-click menu on a cue (probed open) | `CueList/CueContextMenu.tsx` |
| `21-column-menu.png` | Column header ... menu — visibility + order + resize (probed open) | `CueList/CueListView.tsx` + `columns.ts` |
| `22-cue-monitor.png` | Workspace Status / Cue Monitor panel (Shift-Cmd-W, probed) | `Operator/CueMonitor.tsx` via `TransportBar` |
| `23-show-mode-go.png` | Show Mode with the standby cue started (F5 + Space, probed) | `ShowMode/ShowModeView.tsx` |
| `24-mixer-window.png` | Mixer window as its own window (Tools > Mixer..., probed) | `windows/MixerWindow.tsx` |
| `25-logs.png` | Logs viewer modal (probe-opened, diff-verified) | `Logs/LogViewerModal.tsx` |
| `26-check-workspace.png` | Check Workspace / preflight dialog with Run checks (probe-opened) | `Preflight/PreflightModal.tsx` |
| `27-about.png` | About dialog (probe-opened) | `About/` |
| `28-saved-revisions.png` | Saved revisions dialog (probe-opened) | `Operator/SavedRevisionsDialog.tsx` |
| `29-cue-review-history.png` | Cue review history panel (probe-opened) | `Operator/CueReviewHistoryPanel.tsx` |
| `30-goto-dialog.png` | "Go to cue" dialog (G key, probed) | `App.tsx` goto dialog |
| `31-cue-cart.png` | Cue Cart view ("Sound checks" list selected in sidebar, diff-verified) | `CueList/CartView.tsx` |
| `35-cart-window.png` | Cart in its own floating window ("Lala Lai · Sound checks", `cartwin` probe, captured with `xwd -id` — headless has no WM so the root composite hides it at +0+0; OCR-verified: tile "S1 AUDIO Check tone 0:02") | `open_cart_window` + `windows/` cart view |
| `32-dmx-patch.png` | DMX lighting panel, **Patch** section (`dmx` probe) | `Lighting/LightingPanel.tsx` |
| `33-dmx-live-controls.png` | DMX lighting panel, **Live controls** section (`dmx-live` probe) | `Lighting/LightingPanel.tsx` |
| `34-dmx-output-monitor.png` | DMX lighting panel, **Output monitor** section (`dmx-monitor` probe) | `Lighting/LightingPanel.tsx` |
| `36-sequential-window.png` | Floating sequential (playhead) window opened from the list menu (`seqwin` probe) | `CueList` window command |
| `37-inspector-levels.png` | Inspector **Levels** tab on the audio cue "Standby tone" (`levelstab` probe — Output Patch, Volume dB, Pan, Point panner, Level matrix; OCR/vision-verified) | `Inspector/InspectorPanel.tsx` + `LevelsTab.tsx` |
| `38-inspector-fade.png` | Inspector **Fade** tab on the fade cue "Fade out" (`fadetab` probe — Targets with "1 — Standby tone", Audio map movement, Audio effect) | `Inspector/FadeCueTab.tsx` |
| `39-inspector-geometry.png` | Inspector **Geometry** tab on a freshly added Video cue (`geotab` probe — row 5 "Video Cue" selected; Mode, Layer, Fit/Fill/Stretch) | `Inspector/GeometryTab.tsx` |
| `40-inspector-audio-fx.png` | Inspector **Audio FX** tab on "Standby tone" (`fxtab` probe — cue audio-effects chain editor) | `Inspector/AudioEffectsTab.tsx` |
| `41-inspector-light-effect.png` | Inspector **Light** tab on cue "5 Light" with the **Effect** section showing **Chase (across targets)**, Rate 2 Hz (`lighttab` probe — adds a Light cue, sets a chase effect, selects it; vision-verified) | `Inspector/LightTab.tsx` (`EffectSection`) |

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

## Complete QLab 5 screen inventory — from the qlab.app/docs/v5 sitemap (97 pages)

Every documented QLab 5 screen, grouped by docs section, mapped to the Lala Lai
component that implements the same screen. "Captured" = PNG above; "component" =
shipped UI, capture it on the hardware pass.

### Fundamentals — the workspace window
| QLab screen (docs page) | Lala Lai equivalent | Status |
|---|---|---|
| Workspace: title bar / masthead (GO, standby, notes) / toolbar / cue list / inspector / footer / sidebar / toolbox (`fundamentals/workspace`) | Row 1 menus+title, `Transport/Masthead.tsx`, cue toolbar row, `CueList/CueListView.tsx`, `Inspector/InspectorPanel.tsx`, footer transport bar, `Sidebar/Sidebar.tsx` | Captured `01`, `15` |
| Workspace Settings (`fundamentals/workspace-settings`) | `Preferences/` categories + workspace settings dialogs | component |
| Workspace Templates (`fundamentals/workspace-templates`) | File → New from Template / Save as Template | component |
| Managing workspaces (multiple windows per workspace) | `windows/CueListWindow.tsx`, `MixerWindow.tsx`, `StageMonitorWindow.tsx`, `FloatTimer.tsx`, `SequentialListPlayback.tsx` | component |
| The Inspector (`fundamentals/inspector`) + per-cue-type tabs | `Inspector/`: Basics, Time, Triggers, Levels, Curve/Fade, Geometry, Layer, Text, Video FX, Audio FX, Audio Map, Light, MIDI, MIDI File, OSC, Timecode, Devamp, Notes, Group timeline | Captured `03`, `14` |
| Cue Lists (`fundamentals/cue-lists`) | `CueList/CueListView.tsx` + `CueListTabs.tsx` (multiple lists, own windows) | Captured `01` |
| Cue Carts (`fundamentals/cue-carts`) | `CueList/CartView.tsx` + `CartLayoutControls.tsx` + cart windows | component |
| Group Cues (`fundamentals/group-cues`) | `Inspector/GroupTab.tsx` / `GroupTimelineTab.tsx`, nested rows in list | component |
| Cue Sequences (`fundamentals/cue-sequences`) | `windows/SequentialListPlayback.tsx` | component |

### Tools menu — every window QLab has
| QLab screen (docs page) | Lala Lai equivalent | Status |
|---|---|---|
| Tools menu (`tools/tools-menu`) | `ActionMenu` + View menu + File menu | Captured `01` |
| Find (`tools/find`) | `CueList/CueFindBar.tsx` (Ctrl+F) | Captured `04` |
| Paste Cue Properties (`tools/paste-cue-properties`) | `CueList/PasteCuePropertiesDialog.tsx` + BatchEdit | component |
| Launcher window (`tools/launcher-window`) | `Operator/WorkspaceLauncher.tsx` | Captured `05` |
| Workspace Status window (`tools/workspace-status-window`) | `Operator/CueMonitor.tsx` / status footer | component |
| File Target Search (`tools/file-target-search`) | preflight/media usage (`media_usage.rs`, Preflight) | component |
| Monitor windows (`tools/monitor-windows`) | `windows/StageMonitorWindow.tsx` + `Operator/StageConfidence.tsx` + web-remote `/stage.mjpeg` | component |
| Timecode status window (`tools/timecode-status-window`) | `Timecode/` + `windows/FloatTimer.tsx` | component |
| Auditioning cues (`tools/auditioning-cues`) | `Operator/MonitorAudition.tsx` + audition OSC | component |
| Override controls (`tools/override-controls`) | `Transport/OverrideControls.tsx` + BlackoutControls | component |

### Audio / Video / Lighting screens
| QLab screen | Lala Lai equivalent | Status |
|---|---|---|
| Audio output patch editor (`audio/audio-output-patch-editor`) | `OutputPatches/OutputPatchesPanel.tsx` + `CrosspointMatrix.tsx` (⊞ grid) | component (matrix captured in `09`) |
| Audio map editor (`audio/object-audio`) | `Inspector/AudioMapEditor.tsx` + `PointPanner.tsx` + `MapMotionFields.tsx` | component |
| Audio cues / mic cues / fading audio | `CueList` cue types + `Inspector/LevelsTab.tsx` (`LevelMatrixGrid.tsx`) + `Curve/` | Captured `14` |
| Video cues / camera / text / blend modes / video output (`video/*`) | video cue types + `Inspector/GeometryTab.tsx` + `output_engine` (regions, warp, masks, 21 blend modes) + `ImageSurface.tsx` | component |
| Video surface / stage editor (`video/video-output`) | View → Output Surface + `StageMonitorWindow.tsx` | component |
| Light dashboard / patch editor / library / command language (`lighting/*`) | `Lighting/`: LightingPanel, FixturePatch, FixtureDashboard, FixtureProfile, LightCommandEditor, FixtureColorControl, GroupManager | component |

### Networking / scripting / general
| QLab screen | Lala Lai equivalent | Status |
|---|---|---|
| Collaboration (remote workspace) (`networking/collaboration`) | `Operator/AgentPanel.tsx` + review HTTP + Bonjour/mDNS browse | Captured `12` |
| QLab Remote / Stream Deck (`networking/qlab-remote`, `stream-deck`) | web remote HTTP+WS on 127.0.0.1:8090 (`web-remote/`) | component |
| OSC / MIDI / MSC / timecode / network / MIDI file cues (`networking/*`) | `Osc/`, `OscPatches/`, `InputPatches/`, `Timecode/`, OSC cue, MIDI cue tabs | component |
| Show control broadcast | web remote broadcaster + `/lalalai/` OSC namespace | component |
| Script cues / OSC dictionary (`scripting/*`) | Script cue (disarmed, source in notes) + `Osc/OscTab.tsx` + `docs/operator-guide/automation` | component |
| QLab Preferences (`general/qlab-preferences`) | `Preferences/PreferencesModal.tsx` window (all categories incl. Network/web remote, Audio patches) | Captured `09`, `11` |
| Keyboard shortcuts (`general/keyboard-shortcuts`) | `src/lib/shortcuts.ts` mirrors QLab's map (F5, ⌘F, ⌘,, arrows, space, G/P…) | component |

### Operator-side extras Lala Lai has (beyond QLab)
Preflight / Check Workspace, Logs, Health banner, Saved revisions, Cue review history,
Import QLab Workspace report dialog, Collect and Save, Update checker, About — all in
`Preflight/`, `Logs/`, `Health/`, `Operator/`, `Import/`, `Update/`, `About/`.


Probe harness: setting localStorage key `lala-lai:probe` to one of preflight / logs / about / launcher / revisions / review / agent / cuemon / dmx / dmx-live / dmx-monitor / cartwin / seqwin / levelstab / fadetab / fxtab / geotab before launch opens that panel (or selects that cue + inspector tab via the `lala-lai:inspector-tab` event) shortly after startup (see App.tsx and `InspectorPanel.tsx`); the headless capture scripts use it. Captures above were taken on the v1.4.46+ build (ec7a0ea+; 37–40 on 34c404d+).