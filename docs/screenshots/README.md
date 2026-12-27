# qlab.app/overview/ screens → Lala Lai equivalents

The QLab overview page (https://qlab.app/overview/) shows seven feature
screenshots. Each one has a shipped Lala Lai equivalent, captured from the
running app (headless Xvfb, rehearsal show `Operator rehearsal.lalalai`):

| # | QLab overview screenshot | QLab screen | Lala Lai screen | Screenshot | Status |
|---|---|---|---|---|---|
| 1 | hero (`industry-standard`) | Main workspace: masthead GO, cue list (Number/Name/Target/Pre-Wait/Duration/Post-Wait), inspector tabs | Main desk window: `Transport/Masthead.tsx` (GO), `CueList/CueListView.tsx`, `Inspector/` dock, `Sidebar/` | `01-desk-workspace.png` | Shipped |
| 2 | `audio` | Audio Patch window: patch name, device dropdown, cue-output × crosspoint × device-output grid, "Set from other patch or defaults…" | `OutputPatches/OutputPatchesPanel.tsx`: patch name, device dropdown (unavailable-device warning), channel-mapping editor, per-channel names, per-patch/per-cue-output FX chains, mute M / solo S | OutputPatchesPanel — see component path (panel-level shot on the run list) | Shipped — visual delta: routing is a channel list, not a graphical crosspoint matrix |
| 3 | `video` | Video cue Geometry inspector: Mode, Layer, Opacity, Translation, Scale, Rotation XYZ, Anchor | `Inspector/GeometryTab.tsx` (fit mode, position/scale+lock, rotation+pivot, crop) + stage preview; video output window / `StageMonitorWindow.tsx` | `03-inspector-cue-selected.png` (inspector with a cue selected; Geometry tab in the same dock) | Shipped |
| 4 | `lighting` (curve UI) | Fade Curve editor: Custom Curve picker, Duration, draggable points, Reset to Default Shape | `Curve/CurveEditor.tsx` + `Curve/CurveEditorDock.tsx` + `common/CurveSelect.tsx` + `Inspector/FadeTab.tsx` | CurveEditor dock — see component path | Shipped |
| 5 | `collaboration` | Connect to Remote Workspace: Bonjour browser, workspace list, Connect | `Operator/AgentPanel.tsx`: LAN address + per-grant Bearer credential (`agentReviewConnect`), review endpoints, `tools/lala-lai-inspect review` terminal client | AgentPanel — see component path | Shipped — delta: no mDNS/Bonjour browser; connect by address + token |
| 6 | `workflow` (cart) | Cue Cart: colored buttons, fire buttons, durations, Preview pane, grid size, open in new window | `CueList/CartView.tsx` + `CartLayoutControls.tsx` + `CueListTabs.tsx` (`openCartWindow`) | CartView — see component path | Shipped |
| 7 | `object-audio` | Objects tab: speaker map with waypoints/paths, Levels faders | `Inspector/AudioMapEditor.tsx` + `PointPanner.tsx` + `MapMotionFields.tsx` + `LevelsTab.tsx`/`LevelMatrixGrid.tsx` | AudioMapEditor — see component path | Shipped |

Additional Lala Lai screens (not on the QLab overview page but part of the
desk): `09-preferences.png` (Preferences modal), `10-go-running.png` (desk mid-GO with a running cue). Captured 2026-12-10 from the debug build running headless under Xvfb with `Operator rehearsal.lalalai`; panel-level shots for the remaining rows land with the hardware run.

Note: the QLab screenshots themselves are © Figure 53 and are not copied
into this repo; only Lala Lai's own screenshots are.
