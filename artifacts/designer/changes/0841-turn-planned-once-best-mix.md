# 0841 — Each infantry turn is planned once, as the best mix of pivot and curve

- **Date**: 2026-12-22T09:40:00Z
- **Answers**: Q0312
- **Docs**: `systems/units.md > StrideMovement > Rules` (Turning: the fastest sequence; Details; the new "Each turn is planned once" bullet)

## What changed and why
**This replaces 0835's rule** ("a turn in place, once begun, is finished in place"), and it isn't either of the Director's options.

When a turn starts, an infantry unit plans **the quickest way through the whole turn, mixes included**:
- a pure curve, or a pure turn in place;
- turning in place for part of it, then curving out;
- or curving, then turning in place.

It then **follows that plan without re-deciding every frame**.

Why: re-checking the two pure options every frame made units flip-flop mid-turn at 32 fps (Q0307, Q0312). Those re-checks were in effect finding mixed plans, and mixed plans really are quicker. Planning the mix up front keeps the quickest arrival and makes each turn one consistent movement.

**Accepted:** the best plan for a unit sent straight behind may be "pivot partway, then curve out". So it may step off before it fully faces its destination. The 16 fps look of a full pivot is not kept.

**Replanning** happens only when:
- a new order or destination is given, including the next waypoint of a path (a new turn); or
- the unit meets **an unexpected collision that justifies it** (user).

Which collisions count is **to be defined**. The designer's reading: a collision that blocks the planned movement, where the blocked part is dropped (Collision Response) and the unit's position or facing no longer matches the plan.

## Implementation impact
- At a turn's start, search over the split point between pivot and curve (both orders), not just the two pure options, and keep the plan.
- Remove the per-frame re-choice and 0835's "finish in place" lock.
- Replan on a new order or destination, a new waypoint, or a blocking collision (designer reading, to confirm).
- The golden games get re-recorded once with this rule.

## Verification
1. At 32 fps, a standing Peacekeeper ordered straight behind makes one smooth movement: a pivot, possibly flowing into a curve. There is no stop-start.
2. A group sent to a shore curves to its spots without any unit halting mid-curve to pivot.
3. A unit whose curve is blocked by another unit replans and carries on.
