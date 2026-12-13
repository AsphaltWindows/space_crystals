# 0600 — Per-level upgrade bonuses are part of each unit's and building's stats

- **Date**: 2026-12-13T14:30:00Z
- **Answers**: —
- **Docs**: `core/tech_and_research.md > Research > Upgrade stats (every unit)` (new); `factions/gdo/structures/arsenal.md > Costs` (per-level table removed, pointer); `factions/gdo/structures/advanced_mechanics.md > Costs and values`; "Upgrades per level" stat added to every upgraded GDO unit (peacekeeper, rocketman, drone_operator, field_engineer, raptor, twister, artillery_rig, prospector, hornet, dragonfly) and every GDO building (all `factions/gdo/structures/*.md` buildings, plus Generator, ExtractionFacility, ExtractionPlate, SupplyTower in `factions/gdo/economy.md`); `> Research upgrades` sections reworded

## What changed and why
(user) A level line's bonus is **not one number per line**: each unit (and each building, user: "same with the GDO building upgrades") has in its own stats **+x Damage per weapon level** (for each applicable weapon) and **+y PointArmor / +z FullArmor per armour level**. Some vehicles may get more than +1 FullArmor, perhaps more PointArmor. A line's doc only says which objects it upgrades. This is a general research rule (all factions).

## Implementation impact
- Data model: per-object upgrade values (Damage per level per weapon line; PointArmor/FullArmor per level per armour line) instead of per-line values. Level N = N × the per-level bonus.
- Same weapon values as 0594 (now in the unit docs). **Changed from 0599**: Vehicle Plating placeholders are now per vehicle: Raptor +1/+1, Twister +1/+2, Prospector +1/+2, Artillery Rig +2/+2 (were all +1/+1). Field Armor +1/+1 every infantry unit. Reinforced Structures: each building's own value, starting at the building armor rule (+1 PointArmor, +1 FullArmor per grid square: e.g. DC +1/+16, Barracks +1/+6, 3x3 +1/+9, 2x2 +1/+4, 1x1 +1/+1). Values are placeholders.

## Verification
- Each GDO unit's and building's stats show an "Upgrades per level" entry matching its doc.
- Vehicle Plating 1: a Twister's armour reads 3 / 4 (was 2 / 2), a Raptor's 2 / 2.
- Reinforced Structures 2: the Deployment Center reads 3 / 48 (1 / 16 base).
