# 0599 — Advanced Mechanics research: Vehicle Plating, Reinforced Structures

- **Date**: 2026-12-13T14:00:00Z
- **Answers**: —
- **Docs**: `factions/gdo/structures/advanced_mechanics.md > Research` (new); `> Research upgrades` in `factions/gdo/units/{raptor,twister,artillery_rig,prospector}.md` and `factions/gdo/structures/missile_turret.md`; `factions/gdo/structures/career_campus.md > Research` (marked complete for now); READMEs

## What changed and why
(user) Advanced Mechanics researches two armour lines of 3 levels each (user's names):
- **Vehicle Plating**: armour for every GDO vehicle (Raptor, Twister, Artillery Rig, Prospector).
- **Reinforced Structures**: armour for every GDO building (Deployment Center, Outposts, all DC buildings, Extraction Plates, Missile Turret, Bunker, First Aid Tent).
Requirements (user): level 2 a **Supply Tower**, level 3 an **Industrial Powerplant**, for both lines.
Also: the Career Campus research is complete for now (Shield Training, Mechanical Expertise, Improved Communications).

## Implementation impact
- New Advanced Mechanics panel: Q Vehicle Plating, W Reinforced Structures (next level, greyed with reason), X Cancel Upgrade; queue 5 (designer readings).
- Placeholders: costs/times as the Arsenal (100 SC 60 s / 175 SC + 4 Supplies 75 s / 250 SC + 8 Supplies 90 s). Vehicle Plating +1 PointArmor +1 FullArmor per level. Reinforced Structures +1 to the building's n per level (core/entities.md > Building armor rule): +1 PointArmor and +1 FullArmor per grid square of its size (2x2: +1 / +4).
- Sites under construction count as buildings (designer reading). Mines and drones are not covered.
- Aircraft armour (Propulsion Labs) and any Advanced Mechanics one-offs are not designed yet.

## Verification
- Research Reinforced Structures 1: a 2x2 Arsenal's armour reads 2 / 8 (was 1 / 4); a Peacekeeper's 10-damage hit on it does 8 instead of 9.
- Vehicle Plating 1: a Raptor's armour reads 2 / 2.
- Level 2 greyed "Requires a Supply Tower"; level 3 greyed "Requires an Industrial Powerplant".
