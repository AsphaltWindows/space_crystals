# 0594 — GDO Arsenal research: Missile Weapons, Barrel Weapons, Field Armor

- **Date**: 2026-12-13T12:00:00Z
- **Answers**: —
- **Docs**: `factions/gdo/structures/arsenal.md > Research` (new, with Level requirements, Costs, Panel); `factions/gdo/overview.md > Supplies` (research Supplies guidance); `## Research upgrades` pointers added to `factions/gdo/units/{rocketman,raptor,hornet,dragonfly,peacekeeper,twister,artillery_rig,drone_operator,field_engineer}.md` and `factions/gdo/structures/missile_turret.md`; `factions/gdo/structures/README.md`, `README.md` (index lines)

## What changed and why
First research design for the GDO (user). The Arsenal researches three level lines of 3 levels each, following the shared research rules (core/tech_and_research.md > Research):
- **Missile Weapons**: +Damage for Rocketman (normal and Target Lock missiles), Raptor, Hornet, Dragonfly, Missile Turret.
- **Barrel Weapons**: +Damage for Peacekeeper, Twister machine gun, Artillery Rig.
- **Field Armor** (user's name): +PointArmor and +FullArmor for every GDO infantry unit (Peacekeeper both forms, Rocketman, Drone Operator, Field Engineer).
Weapons are split by weapon type, not by unit type (user). Twister mines and Drone Operator drones get no upgrades (user). The Bunker upgrades through its occupants' own weapons.

Level requirements (user): level 2 of every line needs a **Supply Tower**; level 3 needs **Propulsion Labs** (Missile Weapons), **Advanced Mechanics** (Barrel Weapons), **Career Campus** (Field Armor). Usual research prerequisite rules (checked on queueing; losing it cancels nothing).

GDO research Supplies **guidance** (user: "hardly a rule, just a guidance"): level 1 tends to cost Space Crystals only; levels 2–3 and one-off technologies tend to add Supplies. Not a rule to enforce: each technology's doc gives its actual cost.

## Implementation impact
- New: the Arsenal's research panel (Q/W/E next level of each line, greyed with reason; X Cancel Upgrade), queue 5.
- Upgrades apply to existing and future units (shared rule 1). Area weapons: the bonus raises the total Damage over the circle.
- Placeholders (designer): costs 100 SC / 175 SC + 4 Supplies / 250 SC + 8 Supplies; times 60 / 75 / 90 s; per-level Damage Rocketman +4, Raptor +2, Hornet +5, Dragonfly +9, Missile Turret +2, Peacekeeper +1, Twister +1, Artillery Rig +30; Field Armor +1/+1 per level.
- Vehicle, aircraft and structure armour and the Career Campus one-offs are not designed yet.
- First GDO research costing Supplies: the overview's "no research costs Supplies" line is replaced.

## Verification
- With an Arsenal, Q/W/E show level 1 of each line; research Missile Weapons 1 and check a Raptor's hit grows from 14 to 16 (existing Raptors too).
- Level 2 is greyed "Requires a Supply Tower" until one is placed, and while level 1 is still in progress; it costs Supplies.
- Barrel Weapons 3 is greyed without Advanced Mechanics, Missile Weapons 3 without Propulsion Labs, Field Armor 3 without a Career Campus.
- Field Armor 1: a Rocketman takes 1 less damage from a single-target hit (PointArmor 1 → 2).
- Twister mines and drones deal the same damage at any level.
- Cancel refunds in full, Supplies included.
