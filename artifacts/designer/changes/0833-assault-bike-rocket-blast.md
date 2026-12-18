# 0833 — The Assault Bike's rockets have a blast smaller than the Grenadier's

- **Date**: 2026-12-18T09:15:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/assault_bike.md` (weapon paragraph, AttackAttributes, placeholder stats)

## What changed and why
The user set the rockets from 0832 to do **area damage with a blast smaller than the Grenadier's** (48 su). Against a large group of aircraft, a rocket will sometimes catch one even though it can be dodged.

**Designer readings:**
- AoERadius **40 su**, a placeholder between the Rocketman's 32 and the Grenadier's 48.
- The **burst keeps the domain of what it was fired at**, as the Rocketman's does: air when fired at air, ground otherwise.

## Implementation impact
- AoERadius 48 → 40 su.
- A rocket fired at an aircraft damages only air units in its blast.
- Damage, projectile speed, timings, range and MinRange stay as the mortar's placeholders until the numbers pass.

## Verification
1. A Bike's rocket fired at one aircraft in a tight flight of five, which then moves, misses its target but can still damage a neighbouring aircraft within 40 su of the burst.
2. Ground units under that burst take no damage.
