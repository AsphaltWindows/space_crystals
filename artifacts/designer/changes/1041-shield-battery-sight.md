# 1041 — Shield Battery: sight 6, Beacon Capacity 3 kept

- **Date**: 2026-12-24T23:15:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/shield_battery.md > Placeholder stats`

## What changed and why
The user set the Shield Battery's **SightRange to 6** (was 8) and kept **BeaconCapacityCost 3**. Its casts reach 6 (Overcharge) and 7 (Stasis Shield). On an enemy beyond 6, Stasis Shield needs another unit's vision, since enemy targets must be visible.

## Implementation impact
New sight range.

## Verification
- A Shield Battery reveals 6 grid units around it.
