# 1115 — Demolisher: 250 HP, 20 shields, armour 0

- **Date**: 2026-12-25T19:00:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/demolisher.md` (Placeholder stats: MaxHP, MaxShields, PointArmor)

## What changed and why
The user set the Demolisher's toughness:
- **MaxHP 250**, the same as the Laser Battery (was 400);
- **MaxShields 20**, as every other Colonists vehicle has (was 200);
- **PointArmor 0**, so FullArmor 0 (was 3, which gave about 53.7 at 128 × 80).

The placeholder's 600 total with armour 3 was tougher than every settled vehicle but the Bastion.

## Implementation impact
- 400 HP + 200 shields, PointArmor 3 → **250 HP + 20 shields, PointArmor 0**.
- The +1 PointArmor upgrade per level stays as a placeholder (upgrades are re-evaluated at the end).
- It is now much more fragile. Against garrisons it relies on out-ranging them from a corner (1113).

## Verification
- A new Demolisher shows 250 HP and 20 shields, and takes full damage from every hit (no armour reduction).
