# 0789 — Projectile speeds: Rocketman 832 su/s, Grenadier 512 su/s

- **Date**: 2026-12-17T02:40:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/rocketman.md > Placeholder stats` (Normal attack); `factions/syndicate/units/grenadier.md > AttackAttributes` (ProjectileSpeed); `systems/units.md > Infantry relationships > Projectile speeds` (new)

## What changed and why
The user set the speeds of the two dodgeable batch-1 projectiles:

| Projectile | Speed | Flight at max range | Placeholder replaced |
|---|---|---|---|
| Rocketman missile | **832 su/s** (13 GU/s) | about 0.54 s at 7 GU | 256 su/s (16 su/frame at 16 fps) |
| Grenadier grenade | **512 su/s** (8 GU/s) | 0.625 s at 5 GU | 128 su/s (8 su/frame at 16 fps) |

Firing (0.094 s) adds to each flight time.

Reference points the designer gave:
- a watching player has time to react (about 0.3 s) and walk a light infantry unit clear of the blast at max range;
- StarCraft II's Fungal Growth, a dodgeable area projectile, scaled to our units gives about 600–770 su/s.

## Implementation impact
- The Rocketman's missile speed changes from 256 to 832 su/s, and Target Lock missiles use the same speed.
- The Grenadier's grenade speed changes from 128 to 512 su/s.
- Both are much faster than before. At mid range, a unit that is only walking will now often be caught.
- Other projectiles (Slinger missiles, the Bike's mortar, and the rest) keep their placeholder speeds in su/frame at 16 fps for now.

## Verification
- A Grenadier throwing at 5 grid units: the grenade lands 0.625 s after it leaves.
- A light infantry unit at 144 su/s that is already walking away from the target point escapes the blast entirely. The escape window is Firing + flight: 0.72 s for the grenade at 5 GU, enough to walk 103 su against the 61.5 su needed.
- If it starts moving only about 0.3 s after the throw (a player reacting), it just about escapes at max range: grenade 60 of 61.5 su, Rocketman missile 48 of 45.5 su. At shorter ranges it is caught.
- Moving during Aim doesn't help, because the target point is locked at the end of Aim.
