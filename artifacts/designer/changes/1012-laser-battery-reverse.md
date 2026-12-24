# 1012 — Laser Battery reverses at full speed

- **Date**: 2026-12-24T18:15:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/laser_battery.md > Placeholder stats`, `systems/units.md > SpeedTurnRadiusMovement` (Reversing note)

## What changed and why
The Laser Battery was flagged in 0985 for review because of its narrow forward turret arc. The user kept the treaded default: **ReverseMaxSpeed 160 su/s**, equal to forward (was 36 su/s). It can back away at full speed while firing forward, limited by its battery, which fits the lore's "fight, then retreat to recharge". The Demolisher is still to be reviewed.

## Implementation impact
New reverse speed.

## Verification
- Ordered to Reverse, a Laser Battery backs up at up to 160 su/s and keeps firing at targets within its arc.
