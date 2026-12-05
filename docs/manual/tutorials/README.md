# Tutorials

Self-contained, hands-on walkthroughs. Each uses the bundled **Operator
rehearsal** show unless it says otherwise. Open it from **File → QLab operator
guide**.

## Zero to audio

Get sound out of the desk in five minutes:

1. **Preferences → Audio**: pick the backend (WASAPI on Windows, PipeWire on
   Linux, CoreAudio on macOS) and the main output device; press **Test**.
2. Open the rehearsal show; cue 1 is a tone.
3. Press **Space** (or the masthead GO). You should hear the tone; the cue shows
   RUNNING in the list and in the sidebar's **Active Cues** tab.
4. Press **Escape** to stop. Double-Escape is Hard stop.
5. Click another cue, press **Enter** to inspect it, and watch the standby
   display in the masthead follow the playhead.

Deep dive: [audio exercises](../operator-guide/audio/README.md).

## Zero to video

1. **Preferences → Display/Outputs**: choose the output screen or leave the
   floating window.
2. Add a **Video** or **Image** cue (toolbar), set its file target.
3. **Space** to play it on the output; double-click the output window for
   full-screen.
4. Open the **Stage** tab on the web remote from another device to watch it
   remotely.

Deep dive: [video exercises](../operator-guide/video/README.md).

## Zero to network

1. **Preferences → Network**: enable OSC (port 53001) and the web remote
   (port 8090).
2. From the desk itself: `curl http://127.0.0.1:8090/api/outputs` should list
   the outputs as JSON.
3. From a phone on the same network: open `http://<desk-ip>:8090/` (add the
   phone's IP to the allowlist first) and press GO there.
4. Send OSC from any tool: `/lalalai/go` over UDP to the desk's IP, port 53001.

Deep dive: [automation](../operator-guide/automation/README.md).

## Cue sequences

Chain cues so one GO runs a whole beat: set a cue's continue mode to
**Auto-continue** or **Auto-follow** (the C column), give it a post-wait, and
GO once. Watch the playhead walk the chain. Break the chain mid-run with Escape
and see where the playhead stops.

Deep dive: [programming](../operator-guide/programming/README.md) ·
[QLab's cue-sequences tutorial](https://qlab.app/docs/v5/tutorials/cue-sequences/).

## Audio workflow

A full sound rehearsal loop: route a file cue through an output patch with EQ,
audition it on the headphone output (♪ or always-audition GO), then fade it in
the show with a Fade cue using the curve editor.

Deep dive: [audio](../operator-guide/audio/README.md).

## Basic computer networking for theatre

What the venue network needs: a dedicated switch or VLAN, static IPs for the
desk, the lighting node and the projector; the desk's OSC/web ports documented
on the paperwork; no sleep on any show machine. QLab's own essay covers the same
ground from the Mac side.

## Object audio basics

Place a sound in the room: assign an audio map to a cue input, put the object at
a mark on the plan view, then fade it to another mark. Calibrate by listening
from two audience positions.

Deep dive: [audio map](../operator-guide/audio/README.md#place-a-stationary-source-between-speakers).

## Blend mode demo

Stack two pictures on one output and switch the top layer's blend mode
(normal/add/screen/multiply/overlay/…) to see how they combine.

Deep dive: [video](../operator-guide/video/README.md).

## Fading with paths

Fade a video layer's position along a path (geometry animation) while its
opacity fades — the classic "picture drifts and dissolves" move — using the
curve editor for timing.

## Timecode tools

Receive LTC from an external source (or run the internal generator), watch the
footer TC indicator lock, and arm a timecode cue to fire at a mark. Then rehearse
source loss: what the desk does, and how the operator recovers.

Deep dive: [workshops](../operator-guide/workshops/README.md#coordinate-a-sound-and-lighting-mark).
