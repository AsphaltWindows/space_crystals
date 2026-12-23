# 0910 — "Stuck" means not advancing along the plan; vehicles plan their creeping turns

- **Date**: 2026-12-23T12:20:00Z
- **Answers**: Q0326
- **Docs**: `systems/controls/command_behaviors.md > MovingToLocation > Failure` (Stuck)

## What changed and why
The user asked why a vehicle would ever think it's not progressing if its own calculated path says to go slowly along the wall. The stuck rule ("1.5 s without getting closer to its target") predated plan-once movement. Measured as straight-line distance to the target, it misfires whenever a good path heads away first.

The user chose **option D**, the designer's proposal, in place of the Director's A, B and C:
- **Progress is measured against the plan.** A unit is making progress while it moves along its planned route or completes its planned steps, e.g. a planned turn, even if that takes it away from its target for a while.
- **Stuck = 1.5 s without advancing along its plan**, i.e. falling behind where the plan expected it.
- **The vehicle planner plans the creeping turn itself.** A vehicle starting pressed against terrain or a structure gets the slow turn along it in its plan, so following that turn is progress.

The re-route attempts (3, after 0.5 / 1 / 2 s) and giving up (about 7 s) are unchanged.

## Implementation impact
- Replace the distance-to-target stuck test with progress along the plan.
  - Advancing along the route, or completing plan steps, resets the stuck clock.
  - How to measure "advancing" (e.g. the furthest point reached along the route, plan steps done) is the Director's choice.
- This supersedes the working option B (the heading-angle reset).
- Vehicle planners must model a start pressed against terrain or a structure: the creep-speed turn along it becomes part of the plan.
- Applies to every unit, so detours round long obstacles no longer trip the clock.
- Jams between units still time out, since jammed units don't advance along their plans.

## Verification
1. The test Seeker along a building's west-facing side, ordered east, plans its slow turn along the wall, completes it (about 11 s) without being declared stuck, and drives to the target.
2. Two vehicles jammed nose to tail are still declared stuck after 1.5 s.
