# Coverage map — QLab 5 manual vs Lala Lai manual

Page-by-page parity with the QLab 5 manual (as of QLab 5.6.5, October 2026).
Status: **shipped** (implemented and documented), **equivalent** (same job, our
UI), **alternative** (different route that needs no blocked SDK/OS), or
**open** (blocked, with the unblock path noted).

## General

| QLab 5 page | Lala Lai | Status |
| --- | --- | --- |
| What's New in QLab 5 | [general](../manual/general/README.md#whats-new) → release notes | equivalent |
| Change Log | [release notes](../release-notes/) | equivalent |
| System Recommendations | [general](../manual/general/README.md#system-recommendations) | shipped |
| Preparing Your Mac | [general](../manual/general/README.md#preparing-the-machine) + [operator rehearsal](../operator-rehearsal/README.md) | equivalent (cross-platform) |
| Keyboard Shortcuts | [general](../manual/general/README.md#keyboard-shortcuts) | shipped (QLab defaults) |
| Licenses | [general](../manual/general/README.md#licenses-and-features) | equivalent (no tiers) |
| Features by License | [general](../manual/general/README.md#licenses-and-features) + [comparison](../operator-guide/license-comparison/README.md) | equivalent |
| QLab Preferences | [general](../manual/general/README.md#preferences) | shipped |

## Fundamentals

| QLab 5 page | Lala Lai | Status |
| --- | --- | --- |
| The Workspace | [fundamentals](../manual/fundamentals/README.md#the-workspace) | shipped (QLab 5 anatomy: masthead, list, bottom inspector, right sidebar, footer) |
| Workspace Settings | [fundamentals](../manual/fundamentals/README.md#workspace-settings) | shipped |
| Workspace Templates | [fundamentals](../manual/fundamentals/README.md#workspace-templates) | shipped (library open) |
| Saving, Managing, Moving Workspaces | [fundamentals](../manual/fundamentals/README.md#saving-managing-and-moving-workspaces) | shipped (+ off-machine backup) |
| Cues | [fundamentals](../manual/fundamentals/README.md#cues) | shipped |
| The Inspector | [fundamentals](../manual/fundamentals/README.md#the-inspector) | shipped |
| Cue Lists | [fundamentals](../manual/fundamentals/README.md#cue-lists) | shipped |
| Cue Carts | [fundamentals](../manual/fundamentals/README.md#cue-carts) | shipped |
| Group Cues | [fundamentals](../manual/fundamentals/README.md#group-cues) | shipped |
| Cue Sequences | [fundamentals](../manual/fundamentals/README.md#cue-sequences) | shipped |

## Workflow Tools

| QLab 5 page | Lala Lai | Status |
| --- | --- | --- |
| The Tools Menu | [tools](../manual/tools/README.md#the-action-tools-menu) | shipped |
| Find | [tools](../manual/tools/README.md#find) | shipped |
| Paste Cue Properties | [tools](../manual/tools/README.md#paste-cue-properties) | shipped |
| The Launcher Window | [tools](../manual/tools/README.md#the-launcher-window) | shipped |
| The Workspace Status Window | [tools](../manual/tools/README.md#the-workspace-status-window) | shipped (preflight + health + logs) |
| The File Target Search Tool | [tools](../manual/tools/README.md#file-target-search-relink) | shipped |
| Monitor Windows | [tools](../manual/tools/README.md#monitor-windows) | shipped (+ browser stage monitor) |
| The Timecode Status Window | [tools](../manual/tools/README.md#timecode-status) | shipped |
| Auditioning Cues | [tools](../manual/tools/README.md#auditioning-cues) | shipped |
| Override Controls | [tools](../manual/tools/README.md#override-controls) | shipped |

## Audio

| QLab 5 page | Lala Lai | Status |
| --- | --- | --- |
| Introduction to Audio | [audio](../manual/audio/README.md#introduction-to-audio) | shipped |
| Object Audio | [audio](../manual/audio/README.md#object-audio) | shipped (shared objects/trajectories open) |
| Audio Cues | [audio](../manual/audio/README.md#audio-cues) | shipped |
| Mic Cues | [audio](../manual/audio/README.md#mic-cues) | shipped |
| The Audio Output Patch Editor | [audio](../manual/audio/README.md#the-audio-output-patch-editor) | shipped |
| The Audio Map Editor | [audio](../manual/audio/README.md#the-audio-map-editor) | shipped |
| Fading Audio and Audio Effects | [audio](../manual/audio/README.md#fading-audio-and-audio-effects) | shipped (native EQ); AU/VST3 → [alternative](../manual/audio/README.md#third-party-plug-ins) |

## Video

| QLab 5 page | Lala Lai | Status |
| --- | --- | --- |
| Introduction to Video | [video](../manual/video/README.md#introduction-to-video) | shipped |
| Video Cues | [video](../manual/video/README.md#video-cues) | shipped |
| Camera Cues | [video](../manual/video/README.md#camera-cues) | shipped (+ network URLs) |
| Text Cues | [video](../manual/video/README.md#text-cues) | shipped |
| Blend Mode | [video](../manual/video/README.md#blend-modes) | shipped |
| Video Output | [video](../manual/video/README.md#video-output) | shipped |
| Using NDI | [video](../manual/video/README.md#networked-video) | alternative (RTSP/SRT/MJPEG + bridges); native NDI open (SDK licence) |
| Fading Video and Video Effects | [video](../manual/video/README.md#fading-video-and-video-effects) | shipped |

Syphon: [alternative documented](../manual/video/README.md#networked-video); macOS-only, open until a Mac rig qualifies it.
Blackmagic: MJPEG/RTSP-over-USB interim; qualified end-to-end route open.

## Lighting

| QLab 5 page | Lala Lai | Status |
| --- | --- | --- |
| Introduction to Lighting | [lighting](../manual/lighting/README.md#introduction-to-lighting) | shipped (DMX over network) |
| Light Cues | [lighting](../manual/lighting/README.md#light-cues) | shipped |
| The Light Dashboard | [lighting](../manual/lighting/README.md#the-light-dashboard) | shipped |
| The Lighting Command Language | [lighting](../manual/lighting/README.md#the-lighting-command-language) | equivalent subset |
| The Light Patch Editor | [lighting](../manual/lighting/README.md#the-light-patch-editor) | shipped |
| The Light Library | [lighting](../manual/lighting/README.md#the-light-library) | subset (dimmer/RGB/RGBW); full library open |

## Networking, MIDI and Show Control

| QLab 5 page | Lala Lai | Status |
| --- | --- | --- |
| Collaboration | [control](../manual/control/README.md#collaboration-and-hot-spares) | equivalent (collect + verify; hot-spare switch open) |
| QLab Remote | [control](../manual/control/README.md#the-web-remote) | equivalent (web remote, any device) |
| Stream Deck | [control](../manual/control/README.md#stream-deck-and-control-surfaces) | equivalent (keys/OSC surfaces) |
| Using OSC | [control](../manual/control/README.md#using-osc) + [scripting](../manual/scripting/README.md) | shipped (QLab dictionary + `/lalalai/` namespace) |
| Using MIDI & MSC | [control](../manual/control/README.md#using-midi-and-msc) | shipped |
| Show control broadcast | [control](../manual/control/README.md#show-control-broadcast) | shipped (core event set; full catalog open) |
| Using Timecode | [control](../manual/control/README.md#using-timecode) | shipped |
| Network cues | [control](../manual/control/README.md#network-cues) | shipped |
| MIDI cues | [control](../manual/control/README.md#midi-cues) | shipped |
| MIDI File cues | [control](../manual/control/README.md#midi-file-cues) | shipped |
| Timecode cues | [control](../manual/control/README.md#timecode-cues) | shipped |

## Scripting and Automation

| QLab 5 page | Lala Lai | Status |
| --- | --- | --- |
| OSC Dictionary | [scripting](../manual/scripting/README.md#osc-dictionary) | shipped (extended) |
| OSC Queries | [scripting](../manual/scripting/README.md#osc-queries) | shipped |
| AppleScript Dictionary | [scripting](../manual/scripting/README.md#scripting) | open (macOS-only); OSC/Script cues are the equivalent |
| Script Cues | [scripting](../manual/scripting/README.md#scripting) | shipped |
| Parameter Reference | [scripting](../manual/scripting/README.md#parameter-reference) | shipped |
| OSC & Scripting Examples | [scripting](../manual/scripting/README.md#osc-and-scripting-examples) | shipped |

## Other Cue Types

| QLab 5 page | Lala Lai | Status |
| --- | --- | --- |
| Transport cues | [other-cues](../manual/other-cues/README.md#transport-cues) | shipped |
| Devamp cues | [other-cues](../manual/other-cues/README.md#devamp-cues) | shipped |
| GoTo cues | [other-cues](../manual/other-cues/README.md#goto-cues) | shipped |
| Target cues | [other-cues](../manual/other-cues/README.md#target-cues) | shipped |
| Arm and Disarm cues | [other-cues](../manual/other-cues/README.md#arm-and-disarm-cues) | shipped |
| Wait cues | [other-cues](../manual/other-cues/README.md#wait-cues) | shipped |
| Memo cues | [other-cues](../manual/other-cues/README.md#memo-cues) | shipped |

## Tutorials

| QLab 5 tutorial | Lala Lai | Status |
| --- | --- | --- |
| Zero to Audio | [tutorials](../manual/tutorials/README.md#zero-to-audio) | shipped |
| Zero to Video | [tutorials](../manual/tutorials/README.md#zero-to-video) | shipped |
| Zero to Network | [tutorials](../manual/tutorials/README.md#zero-to-network) | shipped |
| Cue Sequences | [tutorials](../manual/tutorials/README.md#cue-sequences) | shipped |
| Audio Workflow | [tutorials](../manual/tutorials/README.md#audio-workflow) | shipped |
| How To Use A Mac | — | n/a (cross-platform app) |
| Basic Computer Networking for Theater | [tutorials](../manual/tutorials/README.md#basic-computer-networking-for-theatre) | shipped |
| Understanding USB-C | — | n/a |
| Object Audio Basics | [tutorials](../manual/tutorials/README.md#object-audio-basics) | shipped |
| Blend Mode Demo | [tutorials](../manual/tutorials/README.md#blend-mode-demo) | shipped |
| Fading With Paths | [tutorials](../manual/tutorials/README.md#fading-with-paths) | shipped |
| Timecode Tools | [tutorials](../manual/tutorials/README.md#timecode-tools) | shipped |
| Sam's Toolbox | — | third-party, n/a |

## Blocked at the technology level (with shipped alternatives)

| Blocked | Why | Shipped alternative |
| --- | --- | --- |
| Syphon | macOS-only | Camera-cue network URLs + browser stage monitor ([video](../manual/video/README.md#networked-video)) |
| Native NDI | NDI SDK licence + FFmpeg dropped its NDI demuxer | RTSP/SRT/MJPEG in and out, NDI→RTSP bridges |
| AU / VST3 plug-in hosting | macOS-only format / click-through SDK licence | Native EQ + virtual-cable route ([audio](../manual/audio/README.md#third-party-plug-ins)) |
| AppleScript | macOS-only | OSC dictionary + Script cues |
