# 1021 — Laser Battery: Laser Weapons +3 per level

- **Date**: 2026-12-24T20:05:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/laser_battery.md > Placeholder stats` (Upgrades per level)

## What changed and why
The user set **Laser Weapons to +3 base damage per level** (was +2), so a normal surge does 18 → 21 / 24 / 27. Armored Chassis is unchanged at +1 PointArmor.

The user also noted that **all upgrade bonuses will be re-evaluated together at the end** of the numbers passes. Treat every per-level bonus as provisional.

## Implementation impact
New per-level value. Other surges follow by the ^(2/3) rule from the upgraded base.

## Verification
- With Laser Weapons level 1, a normal surge does 21.
