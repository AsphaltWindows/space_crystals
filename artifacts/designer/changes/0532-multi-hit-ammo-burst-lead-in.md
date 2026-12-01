# 0532 — Multi-hit attacks: ammo per cycle, a burst round the attacker keeps blasting, 1-frame lead-in

- **Date**: 2026-12-01T16:20:00-05:00
- **Answers**: Q0229
- **Docs**:
  - `systems/combat.md > Firing > Multi-hit attacks` (lead-in, burst round the attacker, ammo and charge per cycle)
  - `systems/mechanics/aircraft_landing.md > Rearming` (one round per cycle)

## What changed and why
The user decided the three points left open by the multi-hit section:
1. **Ammo and charge: one per cycle**, not per delivery. An aircraft's ammo counts salvos, so a salvo is never cut short by running out partway; ammo pips show salvos. A unit with charged attacks (Laser Battery surges) draws one attack's charge per cycle. (Designer reading: spent with the first delivery; a cycle needs one round to start.)
2. **A burst round the attacker keeps blasting** after its target dies: it is centred on the attacker and needs no target, like a location-locked attack. Firing is uninterruptible and stopping a ring blast partway would look like a bug.
3. **The lead-in is 1 frame**: FiringDuration ≥ (HitCount − 1) × HitInterval + 1; shorter definitions are invalid.

## Implementation impact
- Point 1 **reverses the as-built behaviour** (per delivery): change ammo / surge consumption to once per cycle. Points 2 and 3 confirm what is built.
- No current unit is affected: the Slinger and Skysling have no ammo or surges, and both pass the lead-in check (Firing 6 ≥ 5; Firing 10 ≥ 9).

## Verification
- Test aircraft with 4 ammo and HitCount 3: it fires 4 full salvos (12 hits) before returning to rearm; rearm time = RearmTimePerAmmo × 4.
- Test attacker with an AoE burst centred on itself, HitCount 3: kill its target with the first blast; the second and third blasts still go off round the attacker and damage anything in the radius.
- A def with HitCount 3, HitInterval 2, Firing 4 is refused; Firing 5 is accepted.
