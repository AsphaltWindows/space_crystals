# 0690 — Fastest turn: a turn in place steps in its last frame; no angle threshold

- **Date**: 2026-12-15T17:55:00-05:00
- **Answers**: Q0278
- **Docs**: `systems/units.md > StrideMovement > Rules` (Turning, new "Details" bullet)

## What changed and why
(user, 2026-12-15; option A, as the Director has implemented it)
1. **A turn in place steps in the frame its turn completes.** Like any frame that both turns and steps, the unit turns, then steps. So the first step comes on the turn's last frame.
2. **The quicker sequence is chosen at every point of the stride, with no angle threshold.** A walker ordered straight behind it curves at the stride positions where curving is quicker (where its next steps are short), and turns in place at the others.

This follows the user's principle that pathing picks the fastest sequence of actions (0682, 0685), without fixed thresholds.

## Implementation impact
None. This confirms the Director's current implementation (M15-SM3).
- An about-turn from standing is turned in place.
- A walker ordered behind it curves at 2 of its 8 stride positions.

## Verification
As 0685. A standing unit ordered straight behind it turns in place and steps on the turn's second frame, with no loop.
