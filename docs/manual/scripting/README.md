# Scripting and automation

## OSC dictionary

The full OSC surface, QLab-compatible where QLab defines it:

**Workspace actions** — `/go`, `/go/{n}`, `/stop`, `/stop/{n}`, `/pause`,
`/resume`, `/pauseAll`, `/resumeAll`, `/panicAll`, `/stopAll`, `/hardStopAll`,
`/reset`, `/auditionGo`, `/auditionGo/{n}`, `/save`, `/undo`, `/redo`,
`/alwaysAudition {0|1}`, `/cue/{n}/start|stop|pause|resume|arm|disarm`,
`/cue/{n}/audition`, `/cue/{n}/toggleArmed`.

**Workspace queries** — `/version`, `/playhead`, `/playheadID`, `/selected`,
`/selectedID`, `/cue/{running|paused|active|armed|disarmed|flagged}`.

**Cue queries** — `/cue/{n}/number|uniqueID|qName|name|displayName|type|
running|paused|armed|flagged|preWait|postWait|duration|continueMode|notes|
colorName|parent|runningChildren|pausedChildren|hasFileTargets|opportunity|
cueTargetID|cueTargetNumber|tempCueTargetID|tempCueTargetNumber|children|
rate|level/{row}/{col}|opacity|infiniteLoop|sliceMarkers|liveAverageLevel/{ch}`
(each readable live with the `/live` suffix where supported).

**Cue writes** — `/cue/{n}/armed {0|1}`, `/cue/{n}/duration`, `/cue/{n}/preWait`,
`/cue/{n}/postWait`, `/cue/{n}/continueMode`, `/cue/{n}/colorName`,
`/cue/{n}/notes`, `/cue/{n}/rate`, `/cue/{n}/level/{row}/{col}`.

All under the `/lalalai/` prefix (bare QLab-style paths also accepted), over
UDP and TCP, with replies on the connection or the feedback channel. The
implemented dictionary is defined in code at
`src-tauri/src/engine/osc_server.rs` with tests; the gap list against QLab's
full catalog is in the
[comparison](../operator-guide/license-comparison/README.md).

## OSC queries

Any query path can be read live: send `/lalalai/cue/3/duration` and the reply
arrives as `/reply/cue/3/duration` with the current value. Aggregates answer
with lists of unique IDs. This is how remotes and scripts poll the desk.

## Scripting

- **Script cues** run a small automation snippet against the workspace (start,
  stop, set a property) — see the Script tab in the inspector.
- **OSC & local automation** — the agent/assistant panel can propose actions;
  in Show Mode approvals stay blocked and the desk keeps normal transport.
- QLab's AppleScript dictionary has no direct equivalent on Windows/Linux; use
  OSC (the dictionary above) or a Script cue. QLab `.qlab` AppleScript cues
  import as reviewed stubs, not runnable scripts.

## Parameter reference

Cue properties are addressed by name in OSC and in the settings-transfer file:
`number`, `name`, `notes`, `colorName`, `armed`, `flagged`, `preWait`,
`postWait`, `duration`, `continueMode`, `rate`, `opacity`, `target`,
`hotkey`, `wallClockTrigger`, … The authoritative list is the
`CueQueryProperty`/`NetworkCueAction` enums in `osc_server.rs`.

## OSC and scripting examples

- Fire cue 5 by number from a phone: send `/lalalai/cue/5/start` to the desk.
- Poll what's running: `/lalalai/cue/running` → list of unique IDs, then
  `/lalalai/cue/{id}/qName` per entry.
- Arm the next cue remotely: `/lalalai/cue/6/armed 1`.
- Drive a lighting console: a Network cue sending `/chan/1@75` to the console's
  IP:port.
- Wall-clock cue: Inspector → Triggers → Wall clock, arm the schedule.

Hands-on: [networking workshop](../operator-guide/automation/README.md) and
[OSC patches](../operator-guide/midi/README.md).
