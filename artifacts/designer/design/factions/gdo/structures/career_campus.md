# Career Campus
GDO advanced personnel structure. Allows the use of more advanced personnel — unlocks new units and ability research (Shield Training, Mechanical Expertise, Improved Communications). Unlocks the **Drone Operator** and **Field Engineer** at the Barracks.

## Faction - GlobalDefenseOrganization
## Constructed by - DeploymentCenter
## TechPrerequisite - player owns at least one Barracks

**Placeholder stats** (designer, 2026-11-26, user's standing permission; tune in the numbers pass):
- Size 2x2; SymmetryType AAAA; MaxHP 300; PointArmor 1, FullArmor 4; SightRange 4 grid units; Groupable true; Power −20; BuildRadiusExtension 2 grid units.
- **Upgrades per level** (designer placeholders, 2026-12-13): +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +4) (Reinforced Structures).
- Cost: 150 Space Crystals, 320 frames (20 seconds), at the Deployment Center.
- Research queue **5** (designer placeholder, as the Arsenal).

## Research
(user, 2026-12-13) The Career Campus researches **one-off technologies** for GDO personnel (no level lines). **Complete for now** (user, 2026-12-13): Shield Training, Mechanical Expertise, Improved Communications.

### Shield Training
(named by the user, 2026-12-13) **Enables the Peacekeeper's Riot Shield** (factions/gdo/units/peacekeeper.md > Riot Shield: Tech gate: Shield Training). Without it, Peacekeepers can't raise their shields.
- **Possible alternative later** (user, 2026-12-13): depending on where its balance lands, Shield Training may instead become a **damage-reduction buff** for Peacekeepers. For now it is the unlock.
- **Placeholder** (designer, 2026-12-13, user's standing permission): **150 Space Crystals + 4 Supplies**, **960 frames (60 s)** (a one-off adds Supplies, per the GDO guidance: factions/gdo/overview.md > Supplies).

### Mechanical Expertise
(named by the user, 2026-12-13) The **Field Engineer builds and repairs faster** (factions/gdo/units/field_engineer.md), and **mines and drones are built faster** (user, 2026-12-13).
- **Building**: its Bunker and First Aid Tent sites go up faster; their price doesn't change.
- **Repair**: it restores HP faster, but **its Space Crystals spend per second stays the same** (user, 2026-12-13, option a), so **repairs cost less in total**: the cost per HP falls by the same factor as the rate rises. An exception to the repair rate and cost (systems/mechanics/hp_restoration.md > Archetype: Repair).
- **Mines and drones** (user, 2026-12-13): the **Twister's Buy Mine** and the **Drone Operator's Build Drone** take less time (factions/gdo/units/twister.md > Mines; factions/gdo/units/drone_operator.md > Drone Stock). Their price doesn't change (designer reading).
- Applies at once to sites under construction, purchases under way and repairs under way (designer reading; shared research rule 1).
- **Placeholder** (designer, 2026-12-13): **+50% speed**: construction time ×⅔ (Bunker, Tent), Buy Mine and Build Drone time ×⅔ (mine 80 → 53 frames, drone 160 → 107 frames), repair rate ×1.5, so a full repair costs **⅓ of the target's price** instead of ½ (same spend per second). Cost **150 Space Crystals + 4 Supplies**, **960 frames (60 s)**.

### Improved Communications
(named by the user, 2026-12-13) **Longer sight** for the **Raptor**, the **Twister** and the **Drone Operator's drones**, and a **longer leash range** (the drone's operational radius) for the drones (user).
- Applies at once to units on the map, drones in flight included (designer reading; shared research rule 1). The Drone Operator itself keeps its sight (user's list).
- **Vision only** (user, 2026-12-13; Q0259, option a): the unit and its owner **see** farther; the unit **engages as before**. Its acquisition reach keeps using its unresearched SightRange (systems/controls/behaviors.md > Acquisition reach), as with a sight buff (e.g. the Null Chamber's). Rationale: Improved Communications is scouting and information, not more aggressive auto-engagement. (Range research, e.g. Reinforced Barrels, does widen the reach, through the weapon part.)
- **Placeholder** (designer, 2026-12-13): **+2 grid units** of SightRange each: Raptor 7 → **9**, Twister 6 → **8**, drone 5 → **7**; drone leash range 8 → **10 grid units**. Cost **150 Space Crystals + 4 Supplies**, **960 frames (60 s)**.

### Not here
The **Rocketman** gets nothing at the Career Campus (user, 2026-12-13); it belongs to the Arsenal (its unlock).

### Requirements
(user, 2026-12-14) **None beyond the Career Campus**: GDO one-offs need no further requirements (each GDO research building already requires its units' producer).

### Panel
(designer reading, as the Arsenal)
- **Q: Shield Training**: queues it; gone once queued and once researched (core/tech_and_research.md > Research buttons).
- **W: Mechanical Expertise**, **E: Improved Communications**: same behaviour.
- **X: Cancel Upgrade**: cancels the last entry in the research queue, full refund.
