# 0997 — Tracked pathfinding: the Director's approach accepted

- **Date**: 2026-12-24T09:25:00Z
- **Answers**: Q0336 (point 1; point 2 in 0992)
- **Docs**: `systems/units.md > SpeedTurnRadiusMovement` (new "Tracked pathfinding approach" block after the Pathfinding note)

## What changed and why
The user accepted the Director's proposal (**option A**):
- **Kept**: the tile route smoothed into legs, corner speeds chosen in closed form from the turning law, and arc waypoints.
- **Added, in steps after the queued movement tasks**:
  1. a **whole-path speed plan**: brake in time for every corner and accelerate as the law allows;
  2. **tight-spot manoeuvres**: each corner is checked with the real shape, and where neither an arc nor a spin fits, a small local search runs over position and heading, with **forward-only** moves (0992: reversing is the player's alone). If no manoeuvre exists, the corner is closed and the route searched again. This is 0910's creeping-turn mechanism at every corner;
  3. **turn costs in the route search**.
- **Not done**: a full lattice planner over position, heading and speed (option B).
- **Accepted consequence**: vehicles aren't sent where they can't turn out of forwards, unless it's their destination. Big vehicles may take longer routes or stop short in tight bases, and the player backs them out with Reverse.

## Implementation impact
Build the three steps as proposed. Reverse planning (0992) is separate, a backwards planner for the Reverse order.

## Verification
- A Rig ordered through a gap it can't turn inside lines up before the gap and enters straight. If no line-up fits, it takes another route.
- Two corners closer together than its braking distance are both taken at a safe speed.
