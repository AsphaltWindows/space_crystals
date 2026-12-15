# Forge

Syndicate facility for developing advanced alloys and materials. Prerequisite for the **Subterranean Transport** (2026-11-25). It **researches the Syndicate's armour** (user, 2026-12-14; Research, below).

## Entity Type - Structure Type (Underground)
## Tier Requirement - 2
## TechPrerequisite - player owns at least one Vehicle Assembly (anywhere in the Tunnel Network)

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Size 2x2; MaxHP 400; PointArmor 6, FullArmor 24 (underground expansion, n = 6); Cost 200 Space Crystals; Build Time 480 frames (30 seconds).
- Commands: research (Research > Panel, below).

## Research
(user, 2026-12-14) **All three Syndicate armour lines**, 3 levels each (core/tech_and_research.md > Research), one per kind of unit. Each raises PointArmor and FullArmor; what each unit gets per level is in its own stats (**Upgrades per level**; core/tech_and_research.md > Upgrade stats).

### Combat Suits
(named by the user, 2026-12-14) **Infantry armour**: every Syndicate infantry unit: **Agent**, **Guard**, **Grenadier**.

### Armored Chassis
(named by the user, 2026-12-14) **Vehicle armour**: every Syndicate ground vehicle: **Assault Bike**, **Shadebringer**, **Laser Battery** (both modes), **Subterranean Transport**.

### Hardened Fuselages
(named by the user, 2026-12-14) **Aircraft armour**: every Syndicate aircraft: **Phantom**, **Specter**, and the **Prism** (satellite; designer reading, proposed to the user without objection).

### Not upgraded here
Structures (the Tunnel, expansions, the Laser Turret) get no armour line (none designed).

### Level requirements
(user, 2026-12-14) As the weapon lines (factions/syndicate/overview.md > Research): each level needs the previous one completed, plus:

| Line | Level 1 | Level 2 | Level 3 |
|---|---|---|---|
| Combat Suits, Armored Chassis, Hardened Fuselages | the Forge | a **Tier 2+ Tunnel** | a **Tier 3 Tunnel** |

(The Forge itself stands in a Tier 2+ Tunnel, so in practice level 2 is available at once.)

### Costs
**Placeholder values** (designer, 2026-12-14, as the weapon lines; numbers and costs later with unit stats, user): level 1 **100 Space Crystals**, 960 frames (60 s); level 2 **175 Space Crystals + 2 Supplies**, 1200 frames (75 s); level 3 **250 Space Crystals + 4 Supplies**, 1440 frames (90 s). The same for all three lines. Research queue **5**.

### Panel
(designer reading, as the Optics Lab)
- **Q: Combat Suits**, **W: Armored Chassis**, **E: Hardened Fuselages**: each shows its line's next level and queues it; greyed with the reason while a requirement is missing or the previous level is queued or in progress; gone once level 3 is queued (core/tech_and_research.md > Research buttons).
- **X: Cancel Upgrade**: cancels the last entry in the research queue, full refund.
