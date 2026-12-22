# 0863 — Lancer Silhouette: a near-ellipse, 84 × 64

- **Date**: 2026-12-22T17:30:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/lancer.md` (placeholder stats: Silhouette, Look)

## What changed and why
The user gave the Lancer a **near-elliptical** shape, "near circular" but "somewhat elongated": **84 su long, 64 su wide**. It was a 48 × 32 rectangle.

Area is about 4222 su², ×7.37 a light infantry unit, so its FullArmor is 7.37 × PointArmor (0860). It still has a facing for its 30° beam arc.

**Look references** (user, for the Art Director): something like the Millennium Falcon, but not as flat or obvious; or Battlezone II's Warrior.

## Implementation impact
New elliptical Silhouette mask. Collision, crowding and blast overlap use it.

## Verification
In the debug view, the Lancer's outline is an 84 × 64 oval, long axis along its facing.
