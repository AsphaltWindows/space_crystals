# 0684 — Infantry walk the make-way sidestep and the push-apart nudge

- **Date**: 2026-12-15T15:50:00-05:00
- **Answers**: Q0275
- **Docs**: `systems/units.md > StrideMovement > Rules` (new bullet "Unordered moves are walked too"); `> UnitCollision` (Friendly yielding; Units that already overlap > Idle units push apart)

## What changed and why
(user, 2026-12-15; option 2) Infantry make two short moves without an order:
- the **make-way sidestep**, when a moving own unit asks an idle one to step aside;
- the **push-apart nudge**, when an idle unit overlaps another and moves off it.

Both are now **walked like any walk**. The unit turns toward where it must go at its TurnRate, strides there, and ends facing that way.

Why:
- Every visible infantry move now looks like walking.
- Infantry have no directional armour, so turning costs nothing in combat.
- It matches Brood War, the user's reference for strides. There, an overlapping unit makes a short ordinary move to the nearest free spot.

## Implementation impact
- The two moves are taken out of the constant-speed glide that keeps the unit's facing. They now go through the stride walker with turning. This replaces the Director's Q0275 assumption (option 3).
- Vehicles that yield (HoverVehicle) keep their current behaviour.
- The idle unit ends facing its last move's direction.

## Verification
1. Walk a unit through a group of your own idle infantry. Each one that makes way visibly turns and takes strides aside, rather than gliding.
2. Stop a Recruit while it overlaps another idle unit. It turns and walks off in strides until clear.
