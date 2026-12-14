# Orbital Command

Syndicate facility allowing for control and coordination of orbital forces.

Prerequisite for **Prisms** (satellites) (user, 2026-11-25). It **researches Prism upgrades** (user, 2026-12-14; Research, below).

## Entity Type - Structure Type (Underground)
## Tier Requirement - 3
## TechPrerequisite - player owns at least one Aerospace Assembly (anywhere in the Tunnel Network)

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Size 2x2; MaxHP 400; PointArmor 6, FullArmor 24 (underground expansion, n = 6); Cost 250 Space Crystals; Build Time 640 frames (40 seconds).
- Commands: research (Research > Panel, below).

## Research
(user, 2026-12-14) One-off technologies for the **Prism** (factions/syndicate/units/prism.md).

### Reserve Boosters
(named by the user, 2026-12-14) **Increases the number of thrust charges** a Prism has (factions/syndicate/units/prism.md > Movement). Numbers later, with unit stats (user).
- **Only Prisms created after it is fully researched** (user, 2026-12-14): a Prism gets the extra charges if its production **completes** after Reserve Boosters has completed; Prisms already made (in orbit or still in the network) keep their charges. An **exception** to core/tech_and_research.md > Shared Rules 1 (research applies to existing objects).
- **Requires**: nothing beyond the Orbital Command (designer reading).
- **Placeholder** (designer, 2026-12-14): **+2 thrust charges** (3 → 5); **150 Space Crystals + 2 Supplies**, **960 frames (60 s)**; research queue 5.

### Wide-Field Optics
(user, 2026-12-14; name from the designer's suggestions, picked by the user) **Increases the Prism's SightRange, and with it its DetectionRadius** (the two are the same: factions/syndicate/units/prism.md > Detector).
- **Every Prism** (designer reading: core/tech_and_research.md > Shared Rules 1; unlike Reserve Boosters, which the user limited to new Prisms): Prisms already in orbit gain it when the research completes.
- **Vision only**, as every sight research (systems/controls/behaviors.md; Q0259): it doesn't change how far a unit picks targets by itself. (An armed Prism fires at anything the player sees within its attack Range anyway: factions/syndicate/units/laser_battery.md > Relay.)
- **Requires**: nothing beyond the Orbital Command (designer reading).
- **Placeholder** (designer, 2026-12-14): SightRange and DetectionRadius **6 → 8 grid units**; **150 Space Crystals + 2 Supplies**, **960 frames (60 s)**.

### Panel
(designer reading, as the Optics Lab)
- **Q: Reserve Boosters**, **W: Wide-Field Optics**: each queues its one-off; gone while queued and once researched.
- **X: Cancel Upgrade**: cancels the last entry in the research queue, full refund.
