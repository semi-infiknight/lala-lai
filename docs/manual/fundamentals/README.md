# Fundamentals

## The workspace

A Lala Lai show file is called a **workspace** (extension `.lalalai`; older
`.inkue` files open too). The main window follows QLab 5's anatomy so the
muscle memory carries over:

```
┌──────────────────────────────────────────────────────────────┐
│ File  Edit  View  Action            Lala Lai · show name      │  title row
├──────────────────────────────────────────────────────────────┤
│ [ GO ]  1 • Opening music                                    │  masthead:
│         Notes for this cue…                                  │  GO + standby + notes
├──────────────────────────────────────────────────────────────┤
│ [Audio][Video][Image][Stop][Fade][Wait][Group] …             │  toolbar
├───────────────────────────────────────────────┬──────────────┤
│  ▶  1  Audio   Opening music   1:30           │ Reset Pause  │
│     2  Video   Title card                     │ All  Resume  │
│     3  Group   Scene 2                        │ All  Panic   │
│                                               ├──────────────┤
│  (cue list — playhead on the left edge)       │ Lists │Active│
│                                               │  Main        │
│                                               │  Scene 2     │
├───────────────────────────────────────────────┴──────────────┤
│  Basics │ Triggers │ Time │ Levels …      (inspector dock)   │
├──────────────────────────────────────────────────────────────┤
│ Edit│Show   12 cues · 2 lists     Inspector Sidebar ⚠        │  footer
└──────────────────────────────────────────────────────────────┘
```

- **Masthead** — the big **GO** button (Space). A green ring means a cue is
  standing by; a red ring means double-GO protection is currently blocking. On
  a cart the button reads **Preview**; when the workspace is set to always
  audition it reads **Audition**. To its right the **standby display** shows
  `number • name` of the cue the next GO starts, and the **notes field**
  beneath it edits that cue's notes (O jumps there).
- **Cue list** — one row per cue in play order. The **playhead** (▶) marks the
  standing-by cue; the selected row is what the inspector shows. They can
  differ, exactly as in QLab. Clicking the status column moves the playhead
  (unless "Click moves playhead" is cleared in the list options).
- **Inspector** — the bottom dock. Its tabs depend on the selection; Basics and
  Triggers are always present.
- **Sidebar** (⌘/Ctrl L) — workspace-wide **Reset / Pause All / Resume All /
  Panic**, then two tabs: **Lists** (every cue list and cart, click to switch)
  and **Active Cues** (what is playing or paused, with pause/resume/panic and a
  draggable progress bar).
- **Footer** — **Edit | Show** mode buttons, the cue count (`N cues · M lists`),
  and Inspector / Sidebar / ⚠ warnings toggles.

## Workspace settings

Settings that belong to the show live with the show and travel with the file.
Open them from **the gear in the Preferences → General tab** and save the
workspace afterwards:

- hard stop + blackout transport button,
- timed revisions interval and **off-machine backup folder**,
- double-GO protection window,
- always-audition mode,
- auto-renumber on reorder,
- cue list mode (sequential or cart) and independent pads,
- output patches, input patches, light patches and OSC patches,
- MIDI bindings, timecode source and MSC settings.

Per-workspace settings are marked in Preferences; everything else is
machine-scoped. **Export settings** writes the transferable subset to a
`.lalalaisettings` file for another desk.

## Workspace templates

**File → New from template** starts a fresh unsaved show from a saved template
(cues, lists, carts and workspace settings, media references kept relative).
Save the current show as a template from the File menu; the Launcher can hold
one machine-local default template that decides what a plain **New** gives you.
A multi-template library is documented as open in the
[comparison](../operator-guide/license-comparison/README.md).

## Saving, managing and moving workspaces

- **Save** (⌘/Ctrl S) writes the workspace; **Save as** (⇧⌘/Ctrl S) writes a
  copy. Both keep a bounded, machine-local revision history
  ([saved revisions](../operator-guide/saved-revisions/README.md)) and mirror
  the file to the off-machine backup folder when one is set.
- **Collect media** gathers the show's media into a folder beside the
  workspace and rewrites the paths, so a show can move to another machine.
- Opening a show whose media moved offers **Relink** (the file-target search
  tool) rather than silently showing black.
- Crash recovery: after an unexpected exit the next launch offers the last
  unsaved edit snapshot.
- Recent workspaces live in the **File** menu and the **Launcher** window.

## Cues

A cue is one thing that happens on GO. Lala Lai's cue types:

| Group | Types |
| --- | --- |
| Playback | **Audio**, **Video**, **Image**, **Camera**, **Mic** |
| Control | **Fade**, **Stop**, **Pause**, **Resume**, **Start**, **Load**, **Reset**, **Devamp**, **GoTo**, **Target**, **Arm**, **Disarm** |
| Structure | **Group**, **Wait**, **Memo** |
| Show control | **Network / OSC**, **MIDI**, **MIDI File**, **Timecode**, **Light**, **Text**, **Script** |

Every cue carries a number (free text, unique per workspace), a name, a colour,
a pre-wait, a duration where meaningful, a post-wait, a continue mode
(do not continue / auto-continue / auto-follow), an armed state, a flag, a
hotkey and triggers. `number • name` is how the desk reports a cue everywhere.

## The Inspector

The inspector docks under the cue list. Tabs appear per cue type:

- **Basics** — number, name, colour, armed, flag, notes, target.
- **Triggers** — hotkey, wall clock, second trigger (what a second start
  signal does to a running cue), MIDI/OSC triggers.
- **Time** — pre-wait, duration, post-wait, continue mode, loop and play count,
  rate.
- **Levels** — the routing matrix for audio/video/mic cues (rows = output
  patches, columns = cue outputs).
- **Fade** / **Stop** / **Devamp** / **Command** — the parameters of that
  control cue, including its target.
- **Group** — group mode and child behaviour; **Timeline** appears for a
  simultaneous group to place entrances.
- **Camera**, **Messages**, **MIDI File**, **Light**, **Mic**, **Text**,
  **Timecode**, **Script**, **Memo** — the message or device details for that
  type.
- **Layer** and **Geometry** — picture placement, opacity, blend mode, warp.

Enter opens the inspector for the selected row; F2 renames in place; double
clicking the number edits it.

## Cue lists

A workspace holds one or more **cue lists** (sequential) and **carts**
(non-sequential pads). Each list has its own playhead, its own standby and its
own name and number. Switch lists in the sidebar's **Lists** tab; open a list in
its own window from the list's menu (secondary windows have no toolbar or
inspector, and show SHOW MODE in their footer during a performance).

Playback advances the playhead through the list; groups and sequences decide
whether the next GO is consumed by one cue or by a whole family.

## Cue carts

A cart is a grid of pads instead of a stack. Put cues on pads, bind hotkeys or
MIDI notes, and fire them out of order. In a cart the masthead button reads
**Preview**: pressing it previews the selected pad rather than running the
"next" cue. Cart layout (rows/columns) is saved in the workspace. See
[carts](../operator-guide/live/README.md).

## Group cues

Groups are the organising tool:

- **Sequential** — children run in order, each child consuming the next GO.
- **Simultaneous** — one GO starts every child together; the **Timeline** tab
  places entrances on a shared timeline with snapping.
- **Playlist** — children crossfade through the playlist's own playhead.
- **Start random**, **Start first and enter** — random entry and enter-style
  groups.

Group timing, child overrides (pre-wait, duration, continue mode) and the
"final Wait" behaviour are all per child. Group Pause freezes the remaining
delay.

## Cue sequences

A sequence is cues chained by **auto-continue** (start the next cue as soon as
this one starts, honouring the post-wait) or **auto-follow** (start the next cue
when this one completes, with a post-wait mirroring the duration). The continue
mode column shows the icon; C in the inspector edits it.

Sequences are what turn "press GO once per cue" into "press GO once per
scene". Rehearse the boundary: a sequence's next GO lands on the first cue after
the chain, and a manual stop inside a chain leaves the playhead where the chain
paused. See [cue sequences](../operator-guide/programming/README.md) and the
[QLab cue-sequences tutorial](https://qlab.app/docs/v5/tutorials/cue-sequences/).
