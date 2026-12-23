# 0969 — Warden torpedo speed: 728 su/s

- **Date**: 2026-12-24T04:30:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/warden.md > Placeholder stats` (Torpedoes)

## What changed and why
The user set the torpedo's speed to **728 su/s**, the same as the Raptor's missile (was 6 su/frame at 16 fps, 96 su/s; the designer had suggested 384). At range 6 it lands in about 0.53 s. It is still unguided and can be dodged.

## Implementation impact
Torpedo projectile speed 728 su/s.

## Verification
- A torpedo fired at a target 6 grid units away lands about 0.53 s after it leaves the turret.
