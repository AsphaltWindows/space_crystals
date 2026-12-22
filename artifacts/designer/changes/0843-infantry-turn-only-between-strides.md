# 0843 — Infantry turn only between strides; no curves

- **Date**: 2026-12-22T10:50:00Z
- **Answers**: — (supersedes the turning parts of 0835 and 0841; 0842's replanning stays)
- **Docs**: `systems/units.md > StrideMovement > Rules` ("Turning only between strides", new; "Turning: the fastest sequence" and its follow-ups kept as superseded)

## What changed and why
**This replaces** the curve-or-pivot rule ("the fastest sequence", 0700s; Q0276, Q0278), 0835's "finish a turn in place" and 0841's best-mix turn. Infantry **never turn while striding**. Each frame they pick one option:
- **Not mid-stride** (standing, or on the frame a stride has just ended):
  - do nothing;
  - just turn;
  - turn and begin a stride;
  - just begin a stride.
- **Mid-stride:**
  - continue the stride;
  - stop.

The details:
- A turn is **any angle from 0 up to the TurnRate's worth per frame**. At 1440°/s that is **up to 45° per frame at 32 fps**, so a U-turn takes 4 frames.
- During a stride the unit walks **dead straight**. Paths are straight legs one stride long (72 su for a Peacekeeper). There are no curves.
- When a stride ends and the unit walks on, it can **turn and begin the next stride on the same frame**, so a long walk has a heading correction of up to 45° every 0.5 s with no pause.
- **Stopping mid-stride is always allowed.** A new order stops the unit at once and never waits for the stride to end. The next stride starts at its first step.

Why (user): the curve rules kept raising questions, both the flip-flops at 32 fps and how far a curve may stray from the line. With turning only between strides, collisions are the only thing that takes a unit off its planned line.

**Still in force:**
- The sequence is **planned once** for the quickest arrival (how is the Director's call).
- It is **replanned only on a new order or destination, or on deviation** from the expected position: small deviations rejoin the plan, large ones re-path (0842). Thresholds are to define.
- Start jitter, stopping, trimming the final step, and unordered moves (sidestep, push-apart) are unchanged. Unordered moves are now walked under these rules too.

## Implementation impact
- Remove curve walking for StrideMovement units.
- Heading changes only on frames that aren't mid-stride, by at most the TurnRate's worth per frame.
- The planner chooses among the options above (e.g. pivot until the remaining angle fits within one frame's turn, then turn and begin a stride).
- Path following: re-aim at each stride joint. A corner falling mid-stride means either stopping early or walking the stride out; the planner picks the quicker.
- The golden games need re-recording.
- **Expected side effects for playtesting**:
  - chasing a sideways-moving target goes in straight legs;
  - small crowd adjustments wait for stride joints, unless the unit stops.

## Verification
1. At 32 fps, a Peacekeeper ordered straight behind turns for 4 frames without walking (at 45° per frame), then walks straight.
2. A Peacekeeper walking a long diagonal path changes heading only every 0.5 s, and walks dead straight in between.
3. A walking Peacekeeper given a new order mid-stride stops at once and sets off toward the new destination. It doesn't finish its stride first.
