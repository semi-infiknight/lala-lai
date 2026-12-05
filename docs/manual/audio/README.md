# Audio

## Introduction to audio

Lala Lai plays file audio through its own engine (libmpv for decoding, the OS
backend for output), so routing, effects and fades are sample-accurate and
independent of the video pipeline.

- **Backends** — WASAPI shared or exclusive and optional ASIO on Windows,
  CoreAudio on macOS, PipeWire/PulseAudio on Linux. Pick one in
  **Preferences → Audio**; exclusive/ASIO give lower latency at the cost of
  sharing the device with other apps.
- **Devices** — choose the main output device, the audition device, and per-patch
  devices. A renamed or unplugged device raises a health alert and offers
  reconnection rather than silently moving sound to the wrong output.
- **Levels** — master volume lives in the footer; cues start at unity and are
  trimmed by their routing matrix.

## Object audio

Object audio treats a sound as a point in space. Assign an **audio map** to a
cue input, then place the object in X/Y/Z:

- the **Audio map editor** shows a plan view and an elevation view of the venue
  with named marks (centre, lip, balcony…),
- a **Fade** can move the object between two marks over time (position, not
  level),
- the map's calibration ties the coordinates to real speakers so the same show
  travels between venues by re-calibrating, not re-programming.

Shared sound objects, spread and arbitrary trajectories are documented as open
in the [comparison](../operator-guide/license-comparison/README.md). Hands-on:
[place a source between speakers](../operator-guide/audio/README.md#place-a-stationary-source-between-speakers).

## Audio cues

An Audio cue targets one file and carries:

- **What** — file target (drag a file onto the cue, or pick one), start/end trim,
  slice markers, loop and play count, playback rate with optional
  **Preserve pitch** (WSOLA time-stretch).
- **Where** — the routing matrix: rows are output patches, columns are the cue's
  outputs, crosspoints are levels in dB. Saved QLab static crosspoints import.
- **Effects** — ordered high-pass, low-pass and peaking EQ inserts with per-effect
  bypass; active cutoff and gain edits apply to a running cue.
- **When** — pre-wait, duration, post-wait, continue mode; start, pause, resume,
  stop, hard stop; a Fade cue can sweep level, rate, a filter cutoff or a
  peaking gain.

The inspector's Time tab holds the timing, the Levels tab the matrix, and the
clip editor dock (opened from the cue) the trim and slices.

## Mic cues

A Mic cue opens a local input, captures mono or stereo and routes it through the
same matrix as file audio, so a live microphone can be fed to a filtered send
with the same operators as a file. Input patches name the physical inputs
(ADAT banks, USB interfaces); a saved QLab static crosspoint transfers when the
archive carries it. See
[live input exercise](../operator-guide/audio/README.md#route-a-live-input-to-its-own-filtered-send).

## The audio output patch editor

An **output patch** is a logical destination — "House L/R", "Delay towers",
"Booth" — mapped to a physical device and channels. Each patch has:

- its device and channel pair or list,
- native high-pass, low-pass and peaking EQ applied to the summed signal of that
  patch (up to eight patches on the named main device),
- LTC routing kept dry.

Every cue's routing matrix is indexed by these patches, so re-mapping a patch
moves every cue at once. Patches are workspace-scoped and travel with the show.

## The audio map editor

Open it from the cue input. It holds:

- the venue geometry (speaker positions on a plan and an elevation),
- named marks used by object cues and position fades,
- calibration values that convert coordinates into delays and levels,
- live peak meters for the assigned main-device channels, so you can calibrate
  by ear and eye at rehearsal level.

## Fading audio and audio effects

**Fade cues** target a running cue and animate one parameter at a time with a
curve:

- effect: level (level/matrix crosspoints), rate (with preserve-pitch), filter
  cutoff (high-pass or low-pass), peaking EQ gain,
- shape: linear, S-curve, exponential and the editable **curve editor** dock,
- behaviour at the end: do nothing, stop the target, stop and restore.

Manual takeover: move the level or parameter while a fade runs and the fade
yields (the saved restart setting decides what a restart does). A Fade can be
paused and resumed like any cue, and its remaining time is estimated live in
**Active Cues**.

Exercises: [clean up a recording with cue
effects](../operator-guide/audio/README.md#clean-up-a-recorded-announcement-with-cue-effects),
[filter sweep](../operator-guide/audio/README.md#sweep-a-filter-on-a-running-cue),
[peaking EQ](../operator-guide/audio/README.md#bring-up-part-of-a-recording-with-peaking-eq).

## Third-party plug-ins

**Blocked, with a working alternative.** Audio Unit hosting is macOS-only
technology; VST3/CLAP hosting needs Steinberg's click-through SDK licence and a
hosting graph in the engine. Neither is shipped.

The cross-platform route that *is* shipped:

1. Create a virtual audio cable — **VB-Cable** (Windows), **BlackHole** (macOS),
   or a **PulseAudio/PipeWire loopback** (Linux).
2. Route the cue (or its patch) to that virtual device.
3. Host the plug-in chain in any DAW or plug-in host, fed by that device.
4. Bring the processed signal back on an **Input Patch** and route it to the
   house.

Native high-pass, low-pass and peaking EQ remain built in on cues, cue outputs
and device patches, which covers most show processing without a plug-in at all.
[Comparison entry](../operator-guide/license-comparison/README.md).
