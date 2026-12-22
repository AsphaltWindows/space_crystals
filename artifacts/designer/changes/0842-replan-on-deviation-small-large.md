# 0842 — Re-planning on deviation: small ones rejoin the plan, large ones re-path

- **Date**: 2026-12-22T10:10:00Z
- **Answers**: — (completes 0841, Q0312)
- **Docs**: `systems/controls/command_behaviors.md > MovingToLocation > Algorithm` (step 4); `systems/units.md > StrideMovement > Rules` (Each turn is planned once > Replanning)

## What changed and why
**The collision trigger left open in 0841 is now set.** A turn is re-planned when the unit **deviates from its expected position**. This is the movement system's existing rule (MovingToLocation, step 4). A bump that leaves the unit on its plan changes nothing.

**New, for every planned movement** (user):
- **Within a small tolerance**: ignored.
- **A small deviation**, such as a bump in a crowd: the unit **steers back onto its original plan** with a short rejoining move. This is cheaper than a new path.
- **A large derailment**: the unit **recomputes the whole path**, and its turn is planned again from there.

Why: crowds bump constantly. Re-pathing on every touch would be costly, and it would bring back the flip-flopping that 0841 removed.

The tolerance and the small/large boundary are **to define**. The Director's proposal is welcome.

## Implementation impact
- Add a tolerance check and a rejoin move before falling back to a full re-path.
- No unit re-plans its turn on contact alone. It only does so when its position deviates beyond the tolerance.

## Verification
1. In a tight group move, units jostled slightly keep walking their planned curves and lines, with no re-pathing and no pivoting.
2. A unit shoved well off its route, for example around a newly placed structure, computes a new path.
