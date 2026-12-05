# Workflow tools

## The Action (tools) menu

QLab's Tools menu is the **Action** menu here (top bar, next to View). It holds
the operations that act on cues rather than play them:

| Action | What it does |
| --- | --- |
| **Renumber All Cues** | Rewrites every number to its position (1, 2, 3…), list by list |
| **Renumber Selected…** | Renumbers just the selection with a start number and step |
| **Clear All Cue Numbers** | Empties every number without touching order |
| **Set Playhead to Selected** | Parks the playhead on the selected row |
| **Reset Workspace…** | Hard-stops everything, clears temporary properties, returns every playhead to its first cue |

Load to time lives on the File menu (**Check Workspace**, **Logs**) and in the
inspector's Time tab for a media cue; pasting properties is on the Edit menu.
**Jump to cue** is **Go to cue** (⌘/Ctrl G).

## Find

**Edit → Find…** (⌘/Ctrl F) opens the find bar under the list. Search matches cue
numbers, names and notes across the active list, or across the whole workspace
with the scope switch. Results are navigable with the arrow keys; Enter selects
the match and reveals it. The bar closes with Escape or the × — closing it does
not move the playhead.

## Paste cue properties

Copy a cue, then **⇧⌘/Ctrl V** (or Edit → Paste Cue Properties) to apply a
chosen subset of the copied cue's properties to the selection — the "fancy
paste". Pick which properties (timing, routing, colour, notes, triggers…) in the
dialog; the selection stays as it was. Plain paste (⌘/Ctrl V) inserts copies
after the selection instead.

## The Launcher window

**View → Workspace Launcher…** (also on the File menu) is the jumping-off point:
recent workspaces, **New**, **New from Template**, the operator guide and the
manual. During a show it is optional; Show Mode leaves it available for
inspection but the desk stays locked.

## The Workspace Status window

QLab's status window maps to two places here:

- **Preflight** (⚠ in the footer, or **File → Check Workspace…**) lists broken
  cues, missing media, unreachable devices and configuration problems before a
  show starts, with a jump-to-cue action for each finding.
- **Health** — the runtime banner. Device loss, network faults, backup failures
  and trigger suspensions raise an alert while the desk runs; each alert names
  the affected output or device and what it means for the show.
- **Logs…** on the File menu shows the live log with severity filtering and an
  open-folder button.

## File target search (relink)

**File → Check Workspace…** reports media that moved or disappeared. The relink
flow searches a folder (or the whole show folder) for the missing files and
rewrites the cue targets, keeping the cue identity. It is the tool to run after
**Collect and Save** moves a show to another machine — see
[operator rehearsal](../operator-rehearsal/README.md).

## Monitor windows

- **Cue monitor** (footer → *Cue monitor*) — a floating window with standby,
  running and paused cues across lists, audition and per-cue panic.
- **Stage monitor** — a separate window previewing one output at up to
  1920×1080 (the in-desk thumbnail stays 320×180). Open one per output.
- **Browser stage monitor** — the web remote's **Stage** tab serves the same
  frames to any allowlisted device as MJPEG (`/stage.mjpeg`), with `/stage.jpg`
  for stills and `/api/outputs` for the list. No app install needed on the
  phone or tablet.
- **Mixer** — the output mixer window with per-patch levels and meters.
- **Separate cue list windows** — a second operator's list gets its own window
  with standby, GO, Pause, Resume, Stop and live cue timing.

## Timecode status

**Preferences → Network → Timecode** sets the source (LTC or MTC) and rate.
The footer's **TC** indicator shows the live timecode, its rate and whether the
source is locked, resyncing or lost. The **Timecode status** panel expands it to
frame counts, source loss and the armed timecode cues. See
[timecode](../operator-guide/workshops/README.md#coordinate-a-sound-and-lighting-mark).

## Auditioning cues

Set a dedicated audition output in **Preferences → Audio** (or the cue monitor).
Then:

- GO with the workspace set to **always audition** previews the standby cue on
  that output instead of starting it in the show (`Audition` button in the
  masthead, OSC `/alwaysAudition`),
- the cue monitor's ♪ auditions a cue directly,
- the web remote's ♪ does the same from a phone.

Audition output is independent of the house outputs, so you can check a cue's
sound without it reaching the room. Preserve-pitch audition and the whole-cue
fade preview are noted as open in the
[comparison](../operator-guide/license-comparison/README.md).

## Override controls

The footer's override group suspends inputs and outputs for rehearsal:

- **MIDI input** — incoming MIDI is ignored and the state shows in the footer
  with a one-click restore.
- **Timecode triggers** — timecode cues stop firing; timecode display continues.
- **Audio/video outputs** — override a physical output so the booth stays quiet
  while the show runs.

Overridden cues show the ⊘ status in the list. Overrides are temporary and are
cleared by **Reset Workspace**.
