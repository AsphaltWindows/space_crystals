# 0740 — Slinger (Missile) numbers deferred; target about 2.5× the Militant's DPS

- **Date**: 2026-12-16T17:55:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/slinger_missile.md` (AttackAttributes: Numbers deferred); `systems/units.md > Infantry relationships > Damage per shot`

## What changed and why
The Slinger (Missile) shoots air only. The user is putting off its salvo size and damage per missile until the aircraft are tuned. The target for now is **about 2.5 times the Militant's DPS**, before armour.

## Implementation impact
- No change to the current placeholders: 3 missiles of 6, with placeholder timings.
- The Militant's rate of fire is still to be set in the attack-rate step. Once it is, the Slinger (Missile)'s placeholder DPS should be about 2.5 times the Militant's.

## Verification
—
