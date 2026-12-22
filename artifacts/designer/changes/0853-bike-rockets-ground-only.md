# 0853 — Assault Bike: unguided rockets, ground only (corrects 0852)

- **Date**: 2026-12-22T13:40:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/assault_bike.md` (intro, weapon history, AttackAttributes, Refract, placeholder stats)

## What changed and why
**This corrects 0852's Bike half.** The user went back on the mortar the same day ("something rockets, it's fine"). The Assault Bike fires **unguided rockets at ground only**:
- **Ground only** stays from 0852: air doesn't make thematic sense.
- **Rockets** are back from 0832–0834: DoublyDisjointed (dodgeable), ProjectileSpeed **896 su/s** (about the Rocketman's, a little faster), with a blast **smaller than the Grenadier's** (AoERadius 40 su placeholder).

0852's Raptor half (ground and air again) stands.

## Implementation impact
Relative to 0852:
- Keep the rocket projectile at 896 su/s and AoERadius 40 su, not the mortar's 128 su/s shell.
- TargetDomain Ground.
- Other numbers provisional.

Relative to 0832–0834: the only change is that the Bike can't target air.

## Verification
1. An Assault Bike can't attack aircraft.
2. Against ground, its rocket flies fast and straight to the aim point, and a target that moved away dodges it.
