# Networking, MIDI and show control

## Collaboration and hot spares

Two desks can run the same show: **Collect and Save** packages the workspace and
media; the spare verifies the manifest (saved cues and media identical). Each
desk keeps its own audio, lighting, MIDI, OSC and timecode routes. What remains
open is a single cross-protocol output-ownership switch — until then, changeover
is rehearsed manually. See
[verify the spare copy](../operator-guide/standby/README.md) and the
[changeover workshop](../operator-guide/workshops/README.md).

## The web remote

Lala Lai's remote is a web page instead of an iOS app — the QLab Remote
equivalent, and it works on any device with a browser:

1. **Preferences → Network → Web Remote** — enable, pick the port (default
   8090) and bind address, and allowlist the devices (loopback always allowed;
   other peers need an IP or CIDR entry).
2. On the remote device open `http://<desk-ip>:8090/`.
3. The page shows the cue lists with the standby highlight, running/paused
   states and live per-cue meters, plus **GO, Stop, Panic, Hard Stop, Reset**
   buttons. Click a cue to move standby; double-click (or its GO button) starts
   it addressed; ♪ auditions it on the audition output.
4. The **Stage** tab streams the projector output as MJPEG
   (`/stage.mjpeg?output=…`), with `/stage.jpg` for stills and `/api/outputs`
   for the output list — a stage monitor on any phone or tablet.

QLab Remote layouts do not import; rebuild the layout as a web page or use OSC.
See [web remote exercise](../operator-guide/automation/README.md).

## Stream Deck and control surfaces

Any device that can send keys or OSC works: Stream Deck (via its OSC or
keyboard plugins), Lemur/TouchOSC, or a keypad sending F13–F24. Bind the key to
a cue in **Inspector → Triggers** (Capture key), and the desk fires it when the
main window is focused. MIDI controllers are covered below.

## Using OSC

Enable the OSC server in **Preferences → Network** (default port 53001, UDP and
TCP, plain-text optional on 53002). The allowlist admits loopback always and
other IPs/CIDRs only when listed. Feedback goes to the configured feedback
host/port.

The `/lalalai/` namespace mirrors QLab's workspace OSC: `go`, `stop`,
`pauseAll`, `resumeAll`, `panicAll`, `hardStopAll`, `reset`, `auditionGo`,
`cue/{n}/start|stop|pause|resume|arm|disarm`, plus the full cue-query surface —
see [OSC dictionary](../scripting/README.md#osc-dictionary) and
[OSC queries](../scripting/README.md#osc-queries). QLab-format patches
(`qlab2inkue` paths) can remap foreign addresses onto these.

## Using MIDI and MSC

**Preferences → Network → MIDI** routes MIDI devices; MSC (MIDI Show Control)
sends GO/STOP/RESUME etc. to external desks, and MSC input can drive cues.
Incoming MIDI can be suspended from the footer override without losing the
binding. Per-cue MIDI triggers live in **Inspector → Triggers**.

## Show control broadcast

The desk broadcasts the QLab event set — `go`, `auditionGo`, `cue/start`,
`cue/stop`, `playhead`, `pauseAll`, `resumeAll`, `panicAll`, `stopAll`,
`hardStopAll`, `resetAll` — to `/listen` clients over OSC and MSC, with
`number`/`name`/`uniqueID`/`type` detail suffixes and a custom `/eventFormat`.
The full QLab event catalog (running/paused-changed notifications etc.) is
documented in the [comparison](../operator-guide/license-comparison/README.md).

## Using timecode

Timecode cues receive LTC/MTC on the configured source (Preferences → Network →
Timecode), with rate matching and pre-roll. Timecode can trigger cues (armed
timecode cues fire at their mark), and the footer TC indicator shows lock and
rate. A wall-clock trigger per cue is the non-timecode alternative
(Inspector → Triggers → Wall clock). See the
[timecode workshop](../operator-guide/workshops/README.md#coordinate-a-sound-and-lighting-mark).

## Network cues

A Network/OSC cue sends any OSC message to a host:port with typed arguments
(int, float, string, blob). This is how Lala Lai drives other software —
media servers, lighting consoles, streaming encoders. Multiple messages per
cue, with a per-message rate limit. The inspector's Messages tab edits them;
the OSC tab in Preferences manages patches for incoming remaps.

## MIDI cues

Send a single MIDI message (note on/off, CC, program change, pitch bend, …) to
a chosen port and channel. Instantaneous by default; combine with Wait cues
for timing.

## MIDI File cues

Play a `.mid` file to a MIDI port through the inspector's MIDI File tab, with
tempo scaling and loop options.

## Timecode cues

Generate or relay timecode: a Timecode cue sends MTC/LTC-style messages or
starts/stops an internal timecode source that other cues can follow.
