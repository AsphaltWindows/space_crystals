# Q0280 — Range from the centre: the acquisition reach's half-width, the spawned objects' leash, damage by distance at a gap of 0

- **Date**: 2026-12-15T21:43:16Z
- **Blocking**: no — proceeding on assumption: (1) **option A** (revised 2026-12-15, below): the acquisition reach's weapon part is the Range alone, from the centre; (2) leashes from the creator's centre, as combat.md lists them; (3) damage by distance over the distance from the attacker's centre, MaxDamage at 0.
- **Docs**: `systems/combat.md > Range Measurement`; `systems/controls/behaviors.md > Acquisition reach`; `systems/mechanics/spawned_objects.md`; `factions/gdo/units/drone_operator.md`; `systems/mechanics/damage_by_distance.md`

## Question
Three places still read as if Range were edge to edge:
1. **Acquisition reach**: the weapon part is Range **+ half the Silhouette's shorter side**, to turn edge-to-edge Range into a distance from the centre. With Range now from the centre, that term reaches half a width past Range. Should the weapon part be the Range alone?
2. **Leash ranges**: spawned_objects.md (and the Drone Operator's drone) measure a leash **edge to edge**; combat.md > Range Measurement lists leash ranges among those measured from the centre. Which holds for the drone's leash?
3. **Damage by distance**: MaxDamage is **at a gap of 0**. From the attacker's centre, no target reaches 0: one touching it is the attacker's half-size away. Where is MaxDamage?

## Context
Implementing 0683 (M18-R1): Range and every range defined as weapon Range move to the attacker's centre. combat.md says acquisition reach is measured the same way and points to behaviors.md, whose weapon part was written for edge-to-edge Range.

## Options
1. **A (proceeding, revised)**: the weapon part is the Range itself (from the centre, like everything else). **B (as written)**: Range + half the width, so acquisition starts half a width beyond Range (about 20 su for infantry, more for long vehicles) and the unit closes in.
2. **A (proceeding)**: every leash from the creator's centre, as combat.md lists. **B**: the drone's leash stays edge to edge, an exception to combat.md.
3. **A (proceeding)**: MaxDamage at a distance of 0 from the centre, never quite reached; a target touching the attacker takes a little less. **B**: MaxDamage at the attacker's own edge (its half-size), falling off to MinDamage at Range. **C**: damage by distance keeps measuring the gap, edge to edge.

## Revised assumption for point 1 (2026-12-15)
Built as B first, the term made idle units acquire targets up to half their width beyond their Range and walk in to fire: an idle Peacekeeper (24 su wide) acquires at 268 su a target it can hit only within 256 su. `systems/combat.md > Range Measurement` says the attacker's own size doesn't add to its reach and that acquisition reach is measured the same way, and the term's own rationale in behaviors.md is to turn edge-to-edge Range into a distance from the centre, so that a target in reach can be hit from where the unit stands. The Director now proceeds on A (the term dropped); B is one term to restore if the answer is B.
