# 0864 — Light vehicle HP: Raptor 130, Seeker 115, Bike 85, Lancer 80 + 20 Shields

- **Date**: 2026-12-22T17:45:00Z
- **Answers**: —
- **Docs**: MaxHP / MaxShields in `factions/gdo/units/raptor.md`, `factions/cults/units/seeker.md`, `factions/syndicate/units/assault_bike.md`, `factions/colonists/units/lancer.md`; `systems/units.md > Light vehicle relationships > Toughness`

## What changed and why
The user set the light vehicles' toughness:

| Vehicle | New | Was |
|---|---|---|
| Raptor | **130 HP** | 110 |
| Seeker | **115 HP** | 120 |
| Assault Bike | **85 HP** | 100 |
| Lancer | **80 HP + 20 Shields** | 60 + 40 |

PointArmor stays 1 for all four for now. FullArmor follows the area rule (0860).

## Implementation impact
Four MaxHP values and one MaxShields value change.

## Verification
The InfoPanel shows the new values.
