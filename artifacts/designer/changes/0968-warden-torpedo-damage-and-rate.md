# 0968 — Warden torpedo: 100 every 1.5 s

- **Date**: 2026-12-24T04:20:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/warden.md > Placeholder stats` (Torpedoes)

## What changed and why
The user set the torpedo to fire **every 1.5 s** ("should shoot more often", was every 2.5 s), with **100 total damage** over the 48 su blast. That's about **67 area damage per second** before armour, the heaviest area fire on the ground (Assault Bike and Rocketman 40, Grenadier 50).

Still to set: the phase split, range, minimum range and projectile speed. The designer proposed range 6, minimum range 2 and 384 su/s.

## Implementation impact
New cycle length: 1.5 s instead of 2.5 s. Until the split is set, scale the existing phases to 1.5 s.

## Verification
- A Warden firing at a target fires one torpedo every 1.5 s.
