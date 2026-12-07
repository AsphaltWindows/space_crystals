# Q0232 — Does a Lancer close in on its target, or stop at its Range like every unit?

- **Date**: 2026-12-07T13:20:00-05:00
- **Blocking**: no. Proceeding on option 1 (as every unit does today).
- **Docs**: `factions/colonists/units/lancer.md` (its role and match-ups), `systems/mechanics/damage_by_distance.md`, `systems/controls/command_behaviors.md > AttackingObject`

## Question
When a Lancer attacks (an Attack order, or a target found by its own scan), does it stop as soon as the target is in Range, as every unit does, or keep closing in while it fires?

## Context
A unit attacking stops moving once its target is within Range. With Damage by distance, a Lancer would then fight at its full Range of 4, for its MinDamage of 3 a hit, the least it can do. Its doc says it wins "closer than about half its range" against a Seeker, and that a Lancer "that gets close" beats a Raptor. 0531 says it needs no new movement behaviour.

## Options
1. **As every unit** (proceeding on this): it stops at Range; getting close is the player's micro (a Move, then an Attack).
2. **It keeps closing** while it fires, to point-blank or to a set distance (a new per-unit parameter): an attack behaviour for Damage-by-distance units.
