# 0889 — Assault Bike armour 0

- **Date**: 2026-12-22T23:40:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/assault_bike.md` (placeholder stats); `systems/units.md > Light vehicle relationships > Toughness`

## What changed and why
The user set the Assault Bike's **PointArmor to 0**, so **FullArmor is 0** too, whatever its area. It was 1 / 1. The Raptor, Seeker and Lancer stay at PointArmor 1.

With 85 HP and no armour, the Bike is the frailest light vehicle.

## Implementation impact
Bike PointArmor 1 → 0, FullArmor 1 → 0.

## Verification
A Seeker bullet (5) does a full 5 to a Bike, and 4 to a Raptor.
