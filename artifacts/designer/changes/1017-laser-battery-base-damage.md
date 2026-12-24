# 1017 — Laser Battery: base damage 18 per normal surge (10 charge)

- **Date**: 2026-12-24T19:15:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/laser_battery.md > Placeholder stats` (Base damage, Upgrades)

## What changed and why
The user set a **normal surge to 18 damage, using 10 charge** (was 18.6).
By the ^(2/3) rule (designer arithmetic):
- an empty-battery surge (5 charge) does about **11.3**;
- Amplify from a full 100 does about **83.6**, or about 94.4 from 120.

The surge interval (1 s), charge rate (5 per second) and capacity (100) are unchanged for now. Laser Weapons still adds +2 per level: 20, 22, 24.

## Implementation impact
New base damage. Other surges follow by the ^(2/3) rule.

## Verification
- A full Laser Battery's surges do 18 each.
- Once the battery is empty, they do about 11.3.
