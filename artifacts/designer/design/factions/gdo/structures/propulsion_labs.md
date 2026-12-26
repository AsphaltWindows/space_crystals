# Propulsion Labs
GDO advanced aircraft structure. Allows the building of more advanced aircraft and air units. Unlocks the **Dragonfly** at the Airfield. Researches aircraft armour (Reinforced Airframes), Automated Rearming and Expanded Cargo Bay.

## Faction - GlobalDefenseOrganization
## Constructed by - DeploymentCenter
## TechPrerequisite - player owns at least one Airfield

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Size 2x2; SymmetryType AAAA; MaxHP 350; PointArmor 1, FullArmor 4; SightRange 4 grid units; Groupable true; Power -20; BuildRadiusExtension 2 grid units.
- **Upgrades per level** (designer placeholders, 2026-12-13): +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +4) (Reinforced Structures).
- Research queue **5** (designer placeholder, as the Arsenal).

## Research
(user, 2026-12-13) One **armour level line of 3 levels** and two **one-offs** (Automated Rearming, Expanded Cargo Bay) (core/tech_and_research.md > Research), the aircraft part of GDO armour (infantry: the Arsenal's Field Armor; vehicles and buildings: Advanced Mechanics).

### Reinforced Airframes
(named by the user, 2026-12-13) Raises PointArmor and FullArmor of every GDO **aircraft**: **Hornet, Dragonfly, Supply Chopper**. Not the Drone Operator's drones (designer reading: drones get no upgrades, as for weapons). Each aircraft's per-level bonus is in its own stats (core/tech_and_research.md > Upgrade stats).

### Automated Rearming
(named by the user, 2026-12-13) A **one-off** technology (user): GDO aircraft **rearm faster** at their Airfield (factions/gdo/structures/airfield.md > Aircraft Support): the **Hornet** and the **Dragonfly**, the GDO aircraft with limited ammo.
- **Placeholder** (designer, 2026-12-13): **RearmTimePerAmmo halved**: Hornet 32 → **16 frames** per missile (5 missiles in 5 s), Dragonfly 64 → **32 frames**. Applies at once, to rearming under way too (designer reading). Cost **150 Space Crystals + 4 Supplies**, **960 frames (60 s)**; no extra requirement (user, 2026-12-14: GDO one-offs need no further requirements).

### Expanded Cargo Bay
(named by the user, 2026-12-13) A **one-off** technology (user): the **Supply Chopper carries 6 Unit Control of passengers instead of 4** (user, 2026-12-26; was 8 infantry instead of 4), in any mix of infantry and vehicles, enough for the Artillery Rig alone (factions/gdo/units/supply_chopper.md > Cargo). Supplies are unchanged (no cap).
- Applies at once to every Supply Chopper, including loaded ones (shared research rule 1). One pip per passenger (8 at most).
- **Placeholder** (designer, 2026-12-13): **150 Space Crystals + 4 Supplies**, **960 frames (60 s)**; no extra requirement (user, 2026-12-14: GDO one-offs need no further requirements).

### Level requirements
(user, 2026-12-13) Each level needs the previous one completed, plus: level 1 the Propulsion Labs; level 2 a **Supply Tower**; level 3 an **Industrial Powerplant** (as Advanced Mechanics' lines). Counted and checked as for the Arsenal (factions/gdo/structures/arsenal.md > Level requirements).

### Costs
Level 1 Space Crystals only, levels 2 and 3 add Supplies (GDO guidance: factions/gdo/overview.md > Supplies). **Placeholder** (designer, 2026-12-13): as the Arsenal's lines, **100 SC, 60 s / 175 SC + 4 Supplies, 75 s / 250 SC + 8 Supplies, 90 s**.

### Panel
(designer reading, as the Arsenal)
- **Q: Reinforced Airframes**: shows the next level and queues it; greyed with the reason while its requirement is missing or the previous level is queued or in progress; gone once level 3 is queued (core/tech_and_research.md > Research buttons).
- **W: Automated Rearming**, **E: Expanded Cargo Bay**: each queues it; gone once queued and once researched (core/tech_and_research.md > Research buttons).
- **X: Cancel Upgrade**: cancels the last entry in the research queue, full refund.
