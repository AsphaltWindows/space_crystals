# Advanced Mechanics
GDO vehicle upgrade structure. Allows the building of more advanced vehicles. Has upgrades for vehicles and buildings (Vehicle Plating, Reinforced Structures, Reinforced Barrels, Advanced Minelaying). Unlocks the **Prospector** (expansion vehicle) and the **Artillery Rig** at the Factory.

## Faction - GlobalDefenseOrganization
## Constructed by - DeploymentCenter
## TechPrerequisite - player owns at least one Factory

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Size 2x2; SymmetryType AAAA; MaxHP 350; PointArmor 1, FullArmor 4; SightRange 4 grid units; Groupable true; Power -20; BuildRadiusExtension 2 grid units.
- **Upgrades per level** (designer placeholders, 2026-12-13): +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +4) (Reinforced Structures).
- Research queue **5** (designer placeholder, as the Arsenal).

## Research
(user, 2026-12-13) Two **armour level lines of 3 levels each** (core/tech_and_research.md > Research), the vehicle and building half of GDO armour (infantry armour is the Arsenal's Field Armor; aircraft armour is the Propulsion Labs' Reinforced Airframes). Also two one-off technologies, Reinforced Barrels and Advanced Minelaying (below).

### Vehicle Plating
(named by the user, 2026-12-13) Raises PointArmor and FullArmor of every GDO **vehicle**: **Raptor, Twister, Artillery Rig, Prospector**.

### Reinforced Structures
(named by the user, 2026-12-13) Raises the armour of every GDO **building**: the Deployment Center, Outposts, every Deployment Center building, Extraction Plates, the Missile Turret, and the Field Engineer's Bunker and First Aid Tent (sites under construction included; designer reading).

### Reinforced Barrels
(named by the user, 2026-12-13) A **one-off** technology (user, answering whether Advanced Mechanics has one-offs; designer reading that it is researched here): **longer Range** for barrel weapons:
- **Artillery Rig**: **+2 grid units** (12 → **14**); its MinRange is unchanged (designer reading).
- **Twister** (machine gun): **+2 grid units** (6 → **8**). Its mines are not affected.
- **Peacekeeper**: **+1 grid unit** (3 → **4**, its Range since 2026-12-16; was written 4 → 5), both forms (Peacekeeper (Shielded) can't attack, so it matters once the shield is lowered).
- Applies at once to every unit on the map (shared research rule 1). A longer Range also widens what the unit engages by itself, since acquisition follows weapon range (systems/controls/behaviors.md).
- **Note** (designer): a researched Twister's Range 8 is beyond its SightRange 6 unless Improved Communications is also researched (SightRange 8); it then needs someone else's vision for its longest shots. The Peacekeeper's Range 5 equals its SightRange 5.
- **Placeholder** (designer, 2026-12-13): **150 Space Crystals + 4 Supplies**, **960 frames (60 s)** (a one-off adds Supplies, per the GDO guidance). Requirement: none beyond Advanced Mechanics (user, 2026-12-14: GDO one-offs need no further requirements).

### Advanced Minelaying
(named by the user, 2026-12-13) A **one-off** technology for the **Twister's mines** (user):
- **Tougher mines**: the mines get **more armour**, including mines **already laid** (shared research rule 1).
- **Faster laying**: the Twister's stop to **lay a mine** is shorter (factions/gdo/units/twister.md > Mines).
- **Placeholder** (designer, 2026-12-13): mine armour **+4 PointArmor** (PointArmor 8 → **12**, the mine's base lowered from 12 by the user, 2026-12-23; FullArmor recalculated by the area rule, about 3.6 → **5.4**; mines follow the rule, user, 2026-12-23; was written +4 / +4, 12 → 16); laying **16 → 8 frames** (1 s → 0.5 s). Cost **150 Space Crystals + 4 Supplies**, **960 frames (60 s)**. Requirement: none beyond Advanced Mechanics (user, 2026-12-14: GDO one-offs need no further requirements).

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
- **Q: Vehicle Plating**, **W: Reinforced Structures**: each shows its line's next level and queues it; greyed with the reason while its requirement is missing or the previous level is queued or in progress; gone once level 3 is queued (core/tech_and_research.md > Research buttons).
- **E: Reinforced Barrels**, **R: Advanced Minelaying**: each queues it; gone once queued and once researched (core/tech_and_research.md > Research buttons).
- **X: Cancel Upgrade**: cancels the last entry in the research queue, full refund.
