# Other cue types

## Transport cues

Start, Stop, Pause, Resume, Load and Reset cues act on a **target cue** instead
of media:

| Cue | Effect on its target |
| --- | --- |
| **Start** | Starts the target (like GO on that cue, addressed) |
| **Stop** | Stops the target with its saved stop fade |
| **Pause / Resume** | Pauses and resumes a running target |
| **Load** | Loads the target (media ready) without starting it — pair with **Load to Time** |
| **Reset** | Resets the target's temporary properties |

Set the target in the inspector's Command tab or by typing the cue number into
the Target column. A target with no number shows its name; an unset target shows
?. Each cue's **Second trigger** (Triggers tab) decides what happens when a
start signal reaches an already-running cue: nothing (default), panic, stop,
hard stop, hard stop & restart, or devamp.

## Devamp cues

Devamp releases a looping cue — a vamping slice loop or a looping file — at
its natural boundary, or immediately with **Whole cue** scope. A successor cue
fired at the slice end is supported. See the
[devamp exercises](../operator-guide/live/README.md).

## GoTo cues

A GoTo cue moves the playhead to another cue (by number) without starting it —
"go to cue number" mid-show. The inspector selection is left where it was.

## Target cues

A Target cue temporarily points another cue at a different target (e.g. send a
Fade to a different cue for one firing). The temporary target is cleared by
Reset.

## Arm and Disarm cues

Arm/Disarm toggle the target's armed state. A disarmed cue is skipped by GO
(the playhead steps past it) and shows as disabled in the list. This is how you
park a cue in the stack without deleting it.

## Wait cues

A Wait cue does nothing for its duration, then continues per its continue mode.
It is the breath between cues: pre-wait counts down before, the Wait duration
runs, the post-wait runs after, then auto-continue/auto-follow fire the next
cue. A final Wait in a Start-First-And-Enter group can start the captured next
armed cue at its authored post-wait.

## Memo cues

A Memo cue is a note in the stack — it consumes a GO (in a sequence) but does
nothing. Use it for operator instructions ("confirm followspot ready"). Its
text lives in the Memo tab and shows in the cue list's Notes column; the
masthead notes field of a standing-by memo shows the same text.
