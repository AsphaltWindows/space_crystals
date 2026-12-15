# Q0278 — The fastest turn: does a turn in place step in its last frame, and may a walker ordered behind curve at some points of its stride?

- **Date**: 2026-12-15T20:05:11Z
- **Blocking**: no — proceeding on assumption: a turn in place steps in the frame its turn completes, as any frame that turns and steps does; the quicker sequence is taken at every point of the stride, so a walker ordered straight behind walks the curve at 2 of its 8 stride positions.
- **Docs**: `systems/units.md > StrideMovement > Rules` (Turning)

## Question
1. In a turn in place, is the frame in which the turn completes a turning frame only (the first step in the next frame), or does the unit also step in it, as a unit that turns and steps in one frame does?
2. A walker ordered to a point straight behind it: the quicker sequence depends on where it is in its stride. May it walk the curve where that is quicker, or should a turn above some angle always be turned in place?

## Context
Implementing 0685 (M15-SM3): at each change of direction the walker compares the curve (each frame a turn of up to its TurnRate, 90° at 16 fps, then the stride's step) with a turn in place (it turns without stepping, then strides from its first step), by arrival time at its next waypoint. A Peacekeeper's steps are 6.4, 6.4, 1.6, 1.6 su; its average 4 su a frame.

- **No step in any turning frame**: a standing Peacekeeper ordered to a point d su straight behind it arrives sooner by the curve. The curve's two turning frames carry it 6.4 su sideways and 6.4 su along the new line, putting it about (6.4 − 20.5/(d − 6.4))/4 frames ahead: about 1.6 frames at 2 GU. It would never turn in place for an about-turn, against the section's first Verification.
- **A step in the turn's last frame** (frame 2 of an about-turn): both sequences make the same progress along the line, and the curve still has its 6.4 su sideways to make up. The turn in place wins, by about 5.1/(d − 6.4) frames (0.04 of a frame at 2 GU), and the first Verification holds.
- **Walking**: the steps the curve takes while it turns depend on the stride's position. At 2 of the 8 positions (where its next steps are the short ones), curving arrives sooner than stopping and turning in place, so the walker curves there. At the other 6 it stops and turns in place, as the third Verification expects.

## Options
- **A (as implemented)**: the turn in place steps in its last turning frame, and the quicker sequence is taken at every stride position. An about-turn from standing is turned in place; a walker ordered behind curves at 2 of 8 positions.
- **B**: no step in any turning frame, quickest by arrival. About-turns are walked as curves, so the first and third Verifications change.
- **C**: A, plus a threshold: a turn above some angle (say 135°) is always turned in place, standing or walking.
