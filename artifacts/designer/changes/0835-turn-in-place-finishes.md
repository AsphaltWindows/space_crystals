# 0835 — A turn in place, once begun, is finished in place

- **Date**: 2026-12-18T09:45:00Z
- **Answers**: Q0307
- **Docs**: `systems/units.md > StrideMovement > Rules` (Turning: the fastest sequence)

## What changed and why
The user chose option B. An infantry unit still picks the quicker way to turn, in place or walking a curve. The choice is now made **when the turn starts**:
- A turn that starts **in place** is finished in place. The unit steps on the frame it faces its way.
- A turn that starts as a **curve** is walked as before.
- A new order or destination makes a new choice.

Why: at 32 fps, re-choosing mid-turn made a walker sent straight behind take a sideways step partway round. That changed behaviour with the frame rate, and the design is meant to be rate-independent (core/scale.md).

## Implementation impact
- Keep the chosen sequence for the rest of a turn in place.
- The tests that pin a turn on the spot stand as they were.

## Verification
1. At 32 fps, a standing Peacekeeper ordered to a point straight behind it turns on the spot, then walks off with no sideways step.
2. A walking Peacekeeper given a slight change of direction curves without stopping.
3. Two Peacekeepers passing each other in a corridor pass on the same sides as at 16 fps.
