# 0985 — Treaded vehicles: reverse as fast as forward by default

- **Date**: 2026-12-24T07:00:00Z
- **Answers**: —
- **Docs**: `systems/units.md > SpeedTurnRadiusMovement` (turning law: Reversing), `factions/gdo/units/artillery_rig.md > Placeholder stats`

## What changed and why
New rule: a treaded vehicle's **ReverseMaxSpeed equals its MaxSpeed by default**. It replaces the placeholder of half MaxSpeed, which was never decided. Why:
- treads are symmetric, and the turning law already treats both directions alike;
- reverse only happens on the player's Reverse order, so it changes no automatic driving;
- it is consistent with the user's view on the wheeled vehicles, that things shouldn't be much slower in reverse.

A unit may get a **slower reverse in its own doc**. Candidates: units that fire forward through a narrow turret arc, where reversing at full speed while firing would be a strong kite. The Demolisher and Laser Battery will be reviewed in their turns.

**Artillery Rig**: ReverseMaxSpeed **128 su/s** (was 32).

## Implementation impact
- Default ReverseMaxSpeed = MaxSpeed for SpeedTurnRadiusMovement units.
- The other treaded vehicles get this when their numbers are set; until then, their docs still give old per-frame values.

## Verification
- An Artillery Rig ordered to Reverse backs up at up to 128 su/s, turning as it would going forward at the same speed.
