# 0940 — Twister: sight kept, Barrel Weapons +2

- **Date**: 2026-12-23T23:40:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/twister.md > Placeholder stats` (SightRange, Upgrades per level), `systems/units.md > Non-treaded vehicle relationships`

## What changed and why
- **SightRange 6**, kept by the user. It equals the gun's range of 6, which the user called "fine at start". Improved Communications raises sight to 8, and Reinforced Barrels raises range to 8.
- **Barrel Weapons: +2 damage per shot per level** (user; was +1, a placeholder set when a shot did 4). At level 3 a shot does 18.
- **Vehicle Plating: +1 PointArmor per level**, kept by the user (added just after this entry was first written).

## Implementation impact
The Twister's per-level weapon upgrade is now +2 per shot.

## Verification
- With Barrel Weapons level 3, a Twister's shot does 18 before armour.
