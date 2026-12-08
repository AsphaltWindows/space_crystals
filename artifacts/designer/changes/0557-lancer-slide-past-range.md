# 0557 — An attacking Lancer slides past its Range (intended for now)

- **Date**: 2026-12-07T21:15:00-05:00
- **Answers**: Q0239
- **Docs**: `factions/colonists/units/lancer.md > How close it fights`

## What changed and why
User (Q0239 option 1): the slide is intended. A vehicle brakes when its target comes into Range and comes to rest where its momentum leaves it; for the Lancer, about 3.3 GU from a stationary target after a full-speed approach. 0550's "stops at 4 GU" is approximate. To be reviewed together with all vehicles' attack approach after all units and tech are designed (user).

## Implementation impact
Matches the build. Corrects 0550's Verification: the Lancer comes to rest a little inside its 4 GU Range, not exactly at it (the ignored test expecting 4 GU can go).

## Verification
- Attack a stationary target from 8 GU: the Lancer's first hit lands around 3.6 GU, it rests around 3.3 GU, hits deal MinDamage 3 (before armor).
