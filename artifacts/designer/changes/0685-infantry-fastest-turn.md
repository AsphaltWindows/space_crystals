# 0685 — Infantry turn by the fastest sequence: curve or turn in place

- **Date**: 2026-12-15T16:05:00-05:00
- **Answers**: Q0276 (and part of Q0277)
- **Docs**: `systems/units.md > StrideMovement > Rules` (Turning)

## What changed and why
(user, 2026-12-15) When an infantry unit has to change direction, **standing or already walking**, it takes **the fastest sequence of actions**. It either:
- **walks the curve**: each frame it turns by up to its TurnRate, then steps; or
- **turns in place first**: it stops at once, turns without stepping, then sets off with its stride starting at its first step.

This replaces "always walks the curve" from 0673. It is the same principle as the vehicles' approach to a firing position (0682): pathing picks the optimal sequence, and turning in place is one of the options. The user had been uneasy with "always walk the curve" for this reason.

In practice (designer reading):
- Small changes of direction are walked as curves.
- A big turn is turned in place, such as a destination behind the unit or a Recruit's about-turn at the patch or the Storage. A loop takes about as long and leaves the unit off its line.

## Implementation impact
- This replaces the Director's Q0276 assumption (option 1: loops from standing).
- How "fastest" is computed is the Director's call. The requirement is the quickest arrival.
- **Expected effects**, to re-measure:
  - The Recruit's opening loops go away, which should recover much of the throughput loss in Q0277.
  - The Peacekeeper no longer walks out of sight when it re-takes a target behind it.
  - Queued about-turns stop costing extra.
- **Q0277** remains open. Its numbers should be re-measured under this rule before deciding.

## Verification
1. Order a standing infantry unit to a point directly behind it. It turns on the spot (2 frames at 16 fps), then walks straight, with no loop.
2. Order it to a point slightly to its side. It walks off in a gentle curve.
3. While a unit walks, order it to a point behind it. It stops, turns in place, and walks back.
4. Re-measure a lone Recruit's gathering at a 1-tile gap against its target.
