# 0880 — Raptor missile speed 728 su/s

- **Date**: 2026-12-22T21:20:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/raptor.md` (placeholder stats: ProjectileSpeed)

## What changed and why
The user set the Raptor's homing missile speed to **728 su/s** (was 224 su/s, the old 14 su/frame). At its Range of 5 (320 su), a missile reaches a still target in about 0.44 s. It's faster than any unit, so nothing outruns it.

## Implementation impact
ProjectileSpeed 224 → 728 su/s, homing as before.

## Verification
A Raptor missile fired at a fleeing Assault Bike catches it.
