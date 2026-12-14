# 0642 — Grease Pit: Welded Armor and Aircraft Plating (Grease Pit now enterable)

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/cults/structures/grease_pit.md > Research` (Welded Armor, Aircraft Plating, Level requirements, Costs, Panel), Placeholder stats
  - `factions/cults/units/recruit.md` (Enter Grease Pit), `systems/controls/commands.md`
  - Upgrades per level: `factions/cults/units/seeker.md`, `hand_of_heaven.md`, `bastion.md`, `prayer_mobile.md`, `sparrow.md`, `pilgrim.md`
  - Indexes: `README.md`, `factions/cults/structures/README.md`

## What changed and why
The user: the Grease Pit researches two armour lines (3 levels each; names by the user): **Welded Armor** (vehicles: Seeker, Hand of Heaven, Bastion, Prayer-mobile) and **Aircraft Plating** (aircraft: Sparrow, Pilgrim). One-offs to follow.

## Implementation impact
- **The Grease Pit becomes enterable** by Recruits (staffing research), with its panel: Q Welded Armor, W Aircraft Plating, A/S/D/F, V Eject All, X Cancel Upgrade. Replaces "not enterable until its research is designed" (0319).
- Per-level placeholders (PointArmor / FullArmor): Seeker, Hand of Heaven, Prayer-mobile +1/+1; Bastion +1/+2; Sparrow +1/+1; Pilgrim +1/+2.
- Costs (placeholders, SC only): 100 / 175 / 250; BaseResearchTime 960 / 1200 / 1440 frames.
- **TBD**: level 2/3 requirements; Grease Pit one-offs.

## Verification
- Recruits right-clicked onto an own Grease Pit enter it; Q queues Welded Armor 1.
- After Welded Armor 1, a Bastion shows PointArmor 4, FullArmor 5; after Aircraft Plating 1, a Sparrow shows 1 / 1.
