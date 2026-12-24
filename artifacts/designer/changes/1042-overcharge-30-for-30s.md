# 1042 — Overcharge: +30 Shields for 30 s

- **Date**: 2026-12-24T23:25:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/shield_battery.md > Placeholder stats` (Overcharge), `factions/colonists/units/carrier.md` (Charging: Overcharge values)

## What changed and why
The user set **Overcharge to +30 MaxShields and Shields for 30 s** (was +50 for 20 s). The Carrier's Talons get the same values, since they use the Shield Battery's Overcharge. Cost (50 energy) and range (6) are unchanged.

## Implementation impact
New Overcharge values for both sources.

## Verification
- An Overcharged Legionnaire gains 30 Shields above its maximum.
- The extra 30 lasts 30 s, then its Shields are cut back to the normal maximum.
