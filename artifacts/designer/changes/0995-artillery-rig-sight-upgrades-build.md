# 0995 — Artillery Rig: sight 8, upgrades +50 / +1, build 30 s

- **Date**: 2026-12-24T09:00:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/artillery_rig.md > Placeholder stats`, `factions/gdo/structures/factory.md`

## What changed and why
The user set:
- **SightRange 8** (was 6);
- **Barrel Weapons +50 total area damage per level**, so a shell does 900 at level 3 (was +30, set when a shell did 300);
- **Vehicle Plating +1 PointArmor per level**, about +38.6 FullArmor each by the area rule (was +2);
- **Reinforced Barrels** kept at range 12 → 14;
- **build time 30 s**, kept.

## Implementation impact
New sight and upgrade values.

## Verification
- A Rig reveals 8 grid units around it.
- With Barrel Weapons level 3, its shell does 900 total.
