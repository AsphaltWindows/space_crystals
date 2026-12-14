# 0603 — Propulsion Labs research: Reinforced Airframes

- **Date**: 2026-12-13T15:15:00Z
- **Answers**: —
- **Docs**: `factions/gdo/structures/propulsion_labs.md > Research` (new); "Upgrades per level" and `> Research upgrades` in `factions/gdo/units/{hornet,dragonfly,supply_chopper}.md`; pointers in `arsenal.md`, `advanced_mechanics.md`; READMEs

## What changed and why
(user) The Propulsion Labs researches the aircraft armour line, **Reinforced Airframes** (user's name), 3 levels: Hornet, Dragonfly, Supply Chopper. Level 2 needs a **Supply Tower**, level 3 an **Industrial Powerplant** (user, as Advanced Mechanics' lines). This completes GDO armour: infantry (Field Armor), vehicles (Vehicle Plating), buildings (Reinforced Structures), aircraft (Reinforced Airframes).

## Implementation impact
- New Propulsion Labs panel: Q Reinforced Airframes, X Cancel Upgrade; queue 5 (designer readings).
- Placeholders: costs/times as the Arsenal lines; per level Hornet +1/+2, Dragonfly +1/+1, Supply Chopper +1/+1. Drones excluded (designer reading).

## Verification
- Reinforced Airframes 1: a Hornet's armour reads 2 / 3 (was 1 / 1), a Dragonfly's 2 / 2. Level 2 greyed "Requires a Supply Tower", level 3 "Requires an Industrial Powerplant".
