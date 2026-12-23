# Field Engineer
GDO specialist infantry, trained at the Barracks once the player owns a Career Campus.

## Entity Type - Unit
## Faction - GlobalDefenseOrganization
## Produced at - Barracks
## TechPrerequisite - player owns at least one Career Campus (see core/tech_and_research.md > Tech Prerequisites > Unit Prerequisites)

## Abilities
- **Repair**: repairs buildings and vehicles. Repair costs Space Crystals (not free). Uses **Restoring HP, Repair** (systems/mechanics/hp_restoration.md): shared rules are there.
- **Build Bunker**: constructs a Bunker (see factions/gdo/structures/bunker.md). Costs Space Crystals.
- **Set up First Aid Tent**: sets up a First Aid Tent (see factions/gdo/structures/first_aid_tent.md). Costs Space Crystals.

## Building
(user, 2026-11-26; Q0163; **Construction, Builder inside**: systems/mechanics/construction.md) The Field Engineer builds **like an Agent builds a Tunnel** (factions/syndicate/units/agent.md > Building): it **goes inside** the site and disappears until the building is complete. **One Engineer per site; no help.**
1. The Engineer receives the order and walks to the site. **Payment**: the cost is deducted when the order is given (the order needs enough Space Crystals then) and refunded in full if the order ends before construction starts (another order, the Engineer killed, placement failing on arrival), as for Recruits (factions/cults/economy.md > Build Command).
2. **Construction begins**: the site appears with the Engineer inside it. The Engineer is **untargetable** and unseen meanwhile. The site follows the **ConstructionHP Rule** (starts at 10% HP; damage taken stays, as the Agent's Tunnel).
3. **Completed**: the Engineer **comes back out** (user: a; it doesn't garrison the Bunker by itself): through the **Bunker's door** (side B), or at the **edge of the Tent** (designer's placeholder: on the side it walked in from). It then idles.
4. **Site destroyed**: the Engineer survives and comes out at the **centre of the footprint**; the cost is lost.
5. **Cancelled** (X: Cancel construction, on the Bunker and the Tent): the Engineer comes out at the centre of the footprint; **75% of the cost is refunded, rounded down** (user: a; as Cults buildings): 75 of the Bunker's 100, 56 of the Tent's 75.
- While under construction the site does nothing but Cancel. It counts as a structure for the Defeat Condition.

The Field Engineer carries **no weapon**.

## Research upgrades
(user, 2026-12-13) Arsenal: **Field Armor**. Career Campus: **Mechanical Expertise**: builds and repairs **+50%** faster, with the same Space Crystals spend per second while repairing, so repairs cost less in total (factions/gdo/structures/career_campus.md > Mechanical Expertise). Lines: factions/gdo/structures/arsenal.md, advanced_mechanics.md, career_campus.md > Research. Per-level bonuses: Upgrades per level, in the stats (core/tech_and_research.md > Upgrade stats).

**Placeholder stats** (designer, 2026-11-26, user's standing permission; tune in the numbers pass):
- UnitBase LightInfantry; Silhouette near-circle, **27 su across** (LightInfantry standard: systems/units.md > Infantry by faction; user, 2026-12-15; was a 24x24 square); MaxHP 50; PointArmor 0, FullArmor 0; SightRange **7 grid units** (user, 2026-12-17: as the basic infantry; was 5); **Groupable false** (user, 2026-11-26; Q0163: only one Engineer can build a site, so, as the Agent, it is Ungroupable: Construct with one, Tab to the next); UnitControlCost 1.
- **Upgrades per level** (designer placeholders, 2026-12-13): +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Field Armor).
- Movement as the Peacekeeper: **MaxSpeed 144 su/s** (tier 3) (user, 2026-12-17; A0005: same as the Peacekeeper; was 4 su/frame = 64 su/s at 16 fps).
- Cost: Barracks, 75 Space Crystals **+ 1 Supply** (user, 2026-11-26; Q0169), 160 frames (10 seconds).
- Panel (rearranged 2026-11-27 (user, 2026-11-27: A is Attack on every unit, systems/controls/interface.md > CommandPanel > Standard Slot Assignments)): **Q** Move; **W** Construct (a menu: **Q** Bunker, **W** First Aid Tent; **Z** back); **D** Repair (targeted: a damaged own building or vehicle); **X** Stop. Right-click a damaged own building or vehicle: Repair (Enter wins on a building it can enter, as for Recruits). Repair works through the same shared rules as the Recruit's.
