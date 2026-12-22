# 0879 — Assault Bike shell speed 640 su/s

- **Date**: 2026-12-22T21:10:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/assault_bike.md` (placeholder stats: ProjectileSpeed)

## What changed and why
The user set the mortar shell's speed to **640 su/s** (10 grid units per second), "a bit faster than the Grenadier's" 512. It was 128 su/s, the old per-frame placeholder.

At its Range of 6 (384 su) a shell lands after **0.6 s**, about the same as a grenade at the Grenadier's Range of 5. It can still be dodged if the target moves early.

## Implementation impact
ProjectileSpeed 128 → 640 su/s. Travel time depends on distance (0781).

## Verification
At 6 grid units, a Bike's shell lands about 0.6 s after it fires.
