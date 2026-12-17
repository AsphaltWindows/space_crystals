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
- A light infantry unit that starts walking straight away from the target point the moment the grenade is thrown escapes the 48 su blast only if it gets 61.5 su clear in that time plus Firing. At 144 su/s it can't fully; at 192 su/s it nearly can. Most of the dodge has to come from moving during Aim.
