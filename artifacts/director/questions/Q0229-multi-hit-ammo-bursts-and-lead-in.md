# Q0229 — Multi-hit attacks: ammo per hit, a burst round the attacker, and the lead-in

- **Date**: 2026-12-01T15:20:00-05:00
- **Blocking**: no. Proceeding on the assumptions below, built in the multi-hit mechanic (no unit uses it yet).
- **Docs**: `systems/combat.md > Firing > Multi-hit attacks`; `systems/mechanics/aircraft_landing.md` (ammo); `factions/syndicate/units/laser_battery.md` (its surges)

## Question
Three points the multi-hit section leaves open:
1. **Ammo and surges.** Does a multi-hit attack spend one ammo round (an aircraft's) or one surge (the Laser Battery's) per **delivery**, or one per **cycle**?
2. **A burst round the attacker.** A FullyConnected AoE attack that blasts round the attacker itself, rather than at its target, has its target destroyed partway through a sequence. Do its remaining deliveries still blast, or are they wasted?
3. **The lead-in.** "FiringDuration ≥ (HitCount − 1) × HitInterval plus the normal minimum lead-in": is that lead-in 1 frame?

## Context
The multi-hit mechanic is built, with test units only. No unit has a HitCount above 1, and the Slinger's and the Skysling's values are still to come. None of the three points matters for those two as designed: they have no ammo and no surges, and their salvos are aimed at their target. They matter for any later multi-hit attack on an aircraft, on a unit with surges, or with a burst round the attacker.

## Options
1. **Ammo and surges:**
   - **Per delivery** (as built): a 3-hit salvo spends 3 rounds. It is the same as a single hit, round for round, and an aircraft's ammo then counts hits, not salvos.
   - **Per cycle:** one round per salvo. An aircraft's ammo then counts salvos.
2. **The burst:**
   - **Keeps blasting** (as built): the burst is placed round the attacker, not at the target, like a location-locked attack.
   - **Wasted,** like an instant hit on a dead target.
3. **The lead-in:**
   - **1 frame** (as built): a def is refused unless its Firing lasts at least (HitCount − 1) × HitInterval + 1 frames.
   - **Another value** (some minimum Firing time): stricter defs, nothing else changes.
