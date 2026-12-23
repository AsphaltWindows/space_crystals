# 0951 — Prayer-mobile size and toughness

- **Date**: 2026-12-24T01:30:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/prayer_mobile.md > Placeholder stats`, `systems/units.md > Non-treaded vehicle relationships`

## What changed and why
The user set:
- **Silhouette 88 × 52 su** (was 56 × 40). The designer reads it as a rectangle; its area is ×7.99 a light infantry unit, and it fits one-tile gaps.
- **MaxHP 90** (was 150).
- **PointArmor 0, FullArmor 0** (was 1).

It's a frail caster. Among the vehicles, only the Assault Bike (85) and the Lancer (80 + 20 shields) have less.

## Implementation impact
New silhouette, HP and armour values. Its Welded Armor upgrade (+1 PointArmor per level) now starts from 0.

## Verification
- A Prayer-mobile shows 90 HP.
- It takes full damage from every hit, with no armour reduction.
