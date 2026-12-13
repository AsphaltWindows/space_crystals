# Advanced Mechanics
GDO vehicle upgrade structure. Allows the building of more advanced vehicles. Has upgrades for vehicles and buildings (Vehicle Plating, Reinforced Structures). Unlocks the **Prospector** (expansion vehicle) and the **Artillery Rig** at the Factory.

## Faction - GlobalDefenseOrganization
## Constructed by - DeploymentCenter
## TechPrerequisite - player owns at least one Factory

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Size 2x2; SymmetryType AAAA; MaxHP 350; PointArmor 1, FullArmor 4; SightRange 4 grid units; Groupable true; Power -20; BuildRadiusExtension 2 grid units.
- **Upgrades per level** (designer placeholders, 2026-12-13): +1 / +4 armour (Reinforced Structures).
- Research queue **5** (designer placeholder, as the Arsenal).

## Research
(user, 2026-12-13) Two **armour level lines of 3 levels each** (core/tech_and_research.md > Research), the vehicle and building half of GDO armour (infantry armour is the Arsenal's Field Armor; aircraft armour is planned at the Propulsion Labs, not designed yet). One-off technologies here: not decided yet.

### Vehicle Plating
(named by the user, 2026-12-13) Raises PointArmor and FullArmor of every GDO **vehicle**: **Raptor, Twister, Artillery Rig, Prospector**.

### Reinforced Structures
(named by the user, 2026-12-13) Raises the armour of every GDO **building**: the Deployment Center, Outposts, every Deployment Center building, Extraction Plates, the Missile Turret, and the Field Engineer's Bunker and First Aid Tent (sites under construction included; designer reading).

### Level requirements
(user, 2026-12-13) Each level needs the previous level completed, plus:

| Line | Level 1 | Level 2 | Level 3 |
|---|---|---|---|
| Vehicle Plating | Advanced Mechanics | a **Supply Tower** | an **Industrial Powerplant** |
| Reinforced Structures | Advanced Mechanics | a **Supply Tower** | an **Industrial Powerplant** |

Counted and checked as for the Arsenal (factions/gdo/structures/arsenal.md > Level requirements).

### Costs and values
Level 1 Space Crystals only, levels 2 and 3 add Supplies (following the GDO guidance: factions/gdo/overview.md > Supplies).

**Placeholder values** (designer, 2026-12-13, user's standing permission; tune in the numbers pass):
- Costs and times as the Arsenal's lines: **100 SC, 60 s / 175 SC + 4 Supplies, 75 s / 250 SC + 8 Supplies, 90 s**.
- **Per-level bonus**: in each upgraded object's own stats ("Upgrades per level"; core/tech_and_research.md > Upgrade stats). Vehicle Plating placeholders: Raptor +1 / +1, Twister +1 / +2, Prospector +1 / +2, Artillery Rig +2 / +2.
- **Reinforced Structures**: each building lists its own (user, 2026-12-13); starting placeholders **+1 to the building's n** per level in the building armor rule (core/entities.md > Building armor rule): **+1 PointArmor and +1 FullArmor per grid square of its size** (e.g. a 2x2 Arsenal at 1 / 4 becomes 2 / 8 at level 1; an Extraction Plate 2 / 2 becomes 3 / 3), so every covered square gains the same armour against a blast.

### Panel
(designer reading, as the Arsenal)
- **Q: Vehicle Plating**, **W: Reinforced Structures**: each shows its line's next level and queues it; greyed with the reason while its requirement is missing or the previous level is queued or in progress; gone after level 3.
- **X: Cancel Upgrade**: cancels the last entry in the research queue, full refund.
