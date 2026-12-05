# General

Everything that applies to the whole application rather than one show: what
changed, what the machine needs, the keyboard, licensing, and preferences.

## What's new

Lala Lai's change log lives with the releases: every version's notes are in
[release notes](../release-notes/) and each published release on GitHub repeats
them for that version. Read the newest entry first, then work backwards — the
notes say what changed, what remains blocked, and what to re-rehearse.

Show files written by every earlier version still open. `.inkue` files (the
pre-rename extension) and `.lalalai` files are both accepted, and the exported
JSON keeps unknown vendor fields so an older build never eats a newer show's
data.

## System recommendations

| | Windows | macOS | Linux |
| --- | --- | --- | --- |
| OS | Windows 10/11 x64 | macOS 11 or newer (universal build) | Recent distribution with a GPU stack (X11 or XWayland tested) |
| Audio | WASAPI shared/exclusive, optional ASIO | CoreAudio | PipeWire (PulseAudio compatible) |
| Video | libmpv bundled in the installer | libmpv bundled in the app | libmpv from the distribution or the packaged bundle |
| Display | One or more GPU-backed windows; hardware decode for H.264/HEVC where the driver offers it | Same | Same; software fallback when the GPU cannot decode |

A show-critical desk should be dedicated: no sleep, no screen saver, no
overnight updates, wired networking only for OSC/MIDI/network-video traffic. The
[operator rehearsal](../operator-rehearsal/README.md) walks through preparing
and qualifying a machine.

## Preparing the machine

1. Install the app and open the bundled **Operator rehearsal** show once.
2. Set the output screen (**Preferences → Display**) and the audio device
   (**Preferences → Audio**), then run the test pattern and a test tone.
3. Disable sleep and screensaver; set the power plan to high performance.
4. If Windows Defender is active, allow the show-media folders — pathologically
   slow builds are a dev problem, but scanning a large video folder during a
   cue load is a show problem.
5. Run **Preflight** (⚠ button in the footer when a problem exists) and the
   media report after every change to the show.
6. Keep the off-machine backup folder set (Preferences → General), so a failed
   machine still has the show.

## Keyboard shortcuts

QLab's defaults are the defaults here, so muscle memory works. The desk also
accepts ⌘ on macOS and Ctrl on Windows/Linux interchangeably ("⌘/Ctrl").

| Key | Action |
| --- | --- |
| **Space** | GO — starts the standing-by cue (double-GO protection applies) |
| **Esc** | Stop all; press again within half a second for Hard stop |
| **S** | Stop the selected cue |
| **P** or **[** | Pause the selected cue |
| **]** | Resume the selected cue |
| **Enter** | Open the selected cue's inspector |
| **F2** | Rename the focused cue in place |
| **O** | Jump to the standby cue's notes field in the masthead |
| **F1** | Context help for the focused row or panel |
| **F5** | Show Mode on/off |
| **F9** | Show/hide the output window |
| **⌘/Ctrl F** | Find |
| **⌘/Ctrl G**, or **G** | Go to cue number |
| **⌘/Ctrl A** | Select all cues |
| **⌘/Ctrl C / V** | Copy / paste cues |
| **⇧⌘/Ctrl V** | Paste cue properties (fancy paste) |
| **⌘/Ctrl D** | Duplicate selection |
| **⌘/Ctrl Z / ⇧⌘/Ctrl Z** | Undo / redo |
| **⌘/Ctrl S / ⇧⌘/Ctrl S** | Save / Save as |
| **⌘/Ctrl O** | Open workspace |
| **⌘/Ctrl ,** | Preferences |
| **⌘/Ctrl I** | Inspector on/off |
| **⌘/Ctrl L** | Sidebar on/off |
| **⌘/Ctrl ↑ / ↓** | Move the playhead between cues |
| **Delete / Backspace** | Delete the selection (confirmation optional in Preferences) |

Cue **hotkeys** (F2–F4, F6–F8, F13–F24, letters, digits) are per-cue triggers
set in **Inspector → Triggers**; they fire in the focused desk. See
[triggers](../operator-guide/programming/README.md#assign-a-hotkey-to-a-cue).

## Licenses and features

Lala Lai has no licence tiers: every feature in this manual is available in
every build. There is no demo mode, no watermark and no per-seat remote licence.
The web remote, OSC, MIDI, MSC, timecode, lighting, media reports and
off-machine backup are all included.

What is *not* included is documented per topic: macOS-only Syphon, the
NDI SDK path and third-party plug-in hosting each have a page explaining the
blocker and the cross-platform alternative. See the
[license and feature comparison](../operator-guide/license-comparison/README.md).

## Preferences

**File → Preferences** (⌘/Ctrl ,) — application preferences, separate from the
show file.

| Tab | What lives there |
| --- | --- |
| **Audio** | Backend (WASAPI/ASIO/CoreAudio/PipeWire), devices, default fade-out, audition output, device test |
| **General** | Timed revisions, **off-machine backup folder**, double-GO protection, hard stop + blackout button, confirm before delete, auto-scroll to playhead, always audition, cue row height, auto-renumber on reorder |
| **Network** | OSC server (port, allowlist), MSC/MIDI routing, timecode source, web remote (port, bind address, allowlist) |
| **Display** | Output screen, transform, cue colours and theme |
| **Outputs** | Video outputs, their screens, masks, warp and split |
| **Personalization** | Desk theme (poster palette or system), cue colour rendering |

Preferences are machine-scoped unless the setting is part of the workspace
(e.g. the hard-stop button, timed revisions, cue colours). **Export settings**
in the Operator menu writes a `.lalalaisettings` file for another desk;
machine-specific paths such as the backup folder are deliberately not
transferred.
