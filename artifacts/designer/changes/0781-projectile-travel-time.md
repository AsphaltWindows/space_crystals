# 0781 — Projectile travel time depends on distance

- **Date**: 2026-12-17T01:10:00Z
- **Answers**: —
- **Docs**: `systems/combat.md > AttackAttributes > ProjectileSpeed`

## What changed and why
The user asked for this to be written down explicitly. A projectile flies at its ProjectileSpeed, so its **travel time is distance ÷ speed**, never a fixed flight time. This matters most for projectiles that can miss (DoublyDisjointed: Rocketman, Grenadier, Slinger missiles, the Bike's mortar and others). A shot from farther away arrives later and is easier to dodge.

## Implementation impact
Probably none: a constant-speed projectile already behaves this way. **Check** that no projectile (mortars, lobbed grenades, arcing shells) uses a fixed flight time or a duration-based arc. If one does, change it to constant speed along the ground.

## Verification
Fire a Grenadier at a target 2 grid units away and at one 5 grid units away. The far grenade takes 2.5 times as long to land.
