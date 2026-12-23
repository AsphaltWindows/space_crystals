# Arsenal
GDO combat research structure. Researches weapon upgrades (Missile Weapons, Barrel Weapons) and infantry armour (Field Armor). Also unlocks the **Rocketman** (missile infantry) at the Barracks.

## Faction - GlobalDefenseOrganization
## Constructed by - DeploymentCenter
## TechPrerequisite - player owns at least one Barracks

**Placeholder stats** (designer, 2026-11-26, user's standing permission; tune in the numbers pass):
- Size 2x2; SymmetryType AAAA; MaxHP 350; PointArmor 1, FullArmor 4; SightRange 4 grid units; Groupable true; Power −20; BuildRadiusExtension 2 grid units.
- **Upgrades per level** (designer placeholders, 2026-12-13): +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +4) (Reinforced Structures).
- Cost: 150 Space Crystals, 320 frames (20 seconds), at the Deployment Center.
- Research queue **5** (designer placeholder, as the Cults research buildings).

## Research
(user, 2026-12-13) The Arsenal researches **three level lines of 3 levels each** (core/tech_and_research.md > Research: shared rules, levels as a chain of technologies). GDO research also has one-off technologies elsewhere (Career Campus; user, 2026-12-13); the Arsenal has none.

**Weapons are upgraded by weapon type** (user, 2026-12-13): every GDO weapon is either a **missile** weapon or a **barrel** weapon, and each kind has its own line, whatever unit carries it (infantry, vehicle, aircraft or structure).

### Missile Weapons
Raises the Damage of every GDO **missile** weapon (user): the **Rocketman** (normal and Target Lock missiles alike), **Raptor**, **Hornet**, **Dragonfly** and **Missile Turret**.

### Barrel Weapons
Raises the Damage of every GDO **barrel** weapon (user): the **Peacekeeper**'s gun, the **Twister**'s machine gun and the **Artillery Rig**'s shell.

### Field Armor
(named by the user, 2026-12-13) **Infantry armour**: raises PointArmor and FullArmor of every GDO **infantry** unit: Peacekeeper (both forms), Rocketman, Drone Operator, Field Engineer.

### Not upgraded here
- The **Twister's mines** and the **Drone Operator's suicide drones** get **no weapon upgrades** (user, 2026-12-13): they are explosives bought into a stock, big one-shot hits with fixed damage. (Any improvement for them would be a one-off technology, not designed.)
- The **Bunker** has no weapon of its own; its occupants fire their own weapons (factions/gdo/structures/bunker.md), so they hit with whatever their own line gives them.
- Unarmed units (Field Engineer, Prospector, Supply Chopper) have nothing to upgrade; vehicle and structure armour are Advanced Mechanics' (factions/gdo/structures/advanced_mechanics.md > Research); aircraft armour is the Propulsion Labs' Reinforced Airframes (factions/gdo/structures/propulsion_labs.md > Research).

### Level requirements
(user, 2026-12-13) Each level needs the previous level completed (core/tech_and_research.md > Research Prerequisites), plus:

| Line | Level 1 | Level 2 | Level 3 |
|---|---|---|---|
| Missile Weapons | the Arsenal | a **Supply Tower** | **Propulsion Labs** |
| Barrel Weapons | the Arsenal | a **Supply Tower** | **Advanced Mechanics** |
| Field Armor | the Arsenal | a **Supply Tower** | **Career Campus** |

A required building counts once it is placed (core/tech_and_research.md > Counting Rule) and is checked only when the level is queued; losing it later cancels nothing (Research Prerequisites).

### Costs
Level 1 costs **Space Crystals only**; levels 2 and 3 **add Supplies** (user, 2026-12-13; follows the GDO research Supplies guidance, factions/gdo/overview.md > Supplies).

**Placeholder values** (designer, 2026-12-13, user's standing permission; tune in the numbers pass):

| Level | Cost | Time |
|---|---|---|
| 1 | 100 Space Crystals | 960 frames (60 s) |
| 2 | 175 Space Crystals + 4 Supplies | 1200 frames (75 s) |
| 3 | 250 Space Crystals + 8 Supplies | 1440 frames (90 s) |

The same for all three lines.

**Per-level bonus**: in each upgraded unit's own stats ("Upgrades per level"; core/tech_and_research.md > Upgrade stats). Designer placeholders: weapons about 10% of the weapon's base Damage, rounded, at least +1; Field Armor +1 / +1 for every infantry unit.

### Panel
(designer reading, as factions/cults/structures/temple.md's research panel)
- **Q: Missile Weapons**, **W: Barrel Weapons**, **E: Field Armor**: each button shows the line's **next level** (e.g. "Missile Weapons 2") and queues it. It is greyed with the reason while its requirement is missing ("Requires a Supply Tower") or while the previous level is still queued or in progress; a line whose level 3 is queued has no button (core/tech_and_research.md > Research buttons).
- **X: Cancel Upgrade**: cancels the last entry in the research queue, full refund (core/tech_and_research.md > Shared Rules 6).
