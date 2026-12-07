# 0550 — Lancer stops at Range like every unit

- **Date**: 2026-12-07T14:35:00-05:00
- **Answers**: Q0232
- **Docs**: `factions/colonists/units/lancer.md > How close it fights` (new); `systems/mechanics/damage_by_distance.md` (no closing-in behaviour)

## What changed and why
User (Q0232 option 1, "for now"): an attacking Lancer stops once its target is in Range, as every unit does, so on its own it fights at Range 4 for MinDamage. Fighting closer for more damage is the player's micro (move in, then attack). The user may later revisit how **all vehicles** approach their targets; not now.

## Implementation impact
None beyond confirming the Director's working assumption: no new movement behaviour for damage-by-distance units.

## Verification
- Order a Lancer to attack a stationary target from 8 GU: it stops at 4 GU edge to edge and deals MinDamage (3 per hit before armor).
- Move it next to the target, then Attack: it fires from there (no backing off) for up to MaxDamage 9.
