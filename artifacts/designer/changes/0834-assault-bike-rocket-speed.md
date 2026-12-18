# 0834 — Assault Bike rocket speed about the Rocketman's

- **Date**: 2026-12-18T09:30:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/assault_bike.md` (placeholder stats: ProjectileSpeed)

## What changed and why
The user set the Bike's rockets to fly at **around the Rocketman's missile speed (832 su/s), maybe a little faster**. Designer placeholder: **896 su/s** (14 grid units per second). The mortar's shell flew at 128 su/s.

## Implementation impact
- ProjectileSpeed 128 → 896 su/s. Travel time still depends on distance (0781).
- At Range 6 (384 su), a rocket lands after about 0.43 s.

## Verification
At 6 grid units, a Bike's rocket lands slightly sooner than a Rocketman's missile fired over the same distance.
