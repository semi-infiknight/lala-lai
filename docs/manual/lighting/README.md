# Lighting

## Introduction to lighting

Lala Lai drives DMX lighting over a network interface (sACN/E1.31-style output to
the configured node or interface) alongside the audio and video of the same cue
list, so a light cue sits in the show stack like any other cue and can be
sequenced, faded and triggered as one.

- **Universes and addresses** are configured in the light patch.
- **Output** is a network interface (the same allowlist model as OSC), so the
  lighting node lives on the venue network.
- **Blackout** is a first-class transport state: the footer shows it and a
  blackout control lets you cut light without stopping sound.

## Light cues

A Light cue carries one or more instrument commands. On GO it sends the
commands; the cue's duration is the fade time. Because it is a cue:

- it can be armed/disarmed, flagged, timed, chained with auto-continue and
  auto-follow,
- it can be targeted by Fade cues,
- it appears in the run sheet with its own state and duration,
- it can be fired from a hotkey, MIDI, OSC or the web remote like any other cue.

## The light dashboard

The dashboard (Lighting panel, footer → **DMX**) is the live view:

- every patched instrument with its current level and colour,
- group selection for jumping a set of instruments at once,
- a blackout button and the current blackout state,
- direct level control for focus sessions, without writing a cue.

## The lighting command language

Commands are written in the inspector's Light tab in a readable syntax:

```
1 @ 75          instrument 1 to 75 %
1-4 @ 50        instruments 1 through 4 to 50 %
3 @ 255,128,0   3 to RGB orange
all @ 0         everything out
```

Numbers without a unit are percentages; three comma-separated values are RGB.
A cue with one command is named after that command ("1 @ 75"); a cue with
several is named "fade N lights".

## The light patch editor

**Preferences → Outputs → Light patch** (workspace-scoped). Each row maps an
instrument number to a universe, a start address and a personality (dimmer, RGB,
RGBW). Patching is saved in the workspace, so a show carries its rig.

## The light library

The instrument personalities included with Lala Lai are:

| Personality | Channels | Use |
| --- | --- | --- |
| Dimmer | 1 | Conventional dimming via a DMX node |
| RGB | 3 | Simple LED fixtures |
| RGBW | 4 | RGBW LED fixtures |

Fixtures needing more channels (moving heads, multi-zone bars) can be driven by
patching consecutive dimmer/RGB personalities and addressing them individually.
The QLab light library's larger instrument set is not reproduced; the
[comparison](../operator-guide/license-comparison/README.md) records this.

Exercises: [two-department
workshop](../operator-guide/workshops/README.md#coordinate-a-sound-and-lighting-mark).
