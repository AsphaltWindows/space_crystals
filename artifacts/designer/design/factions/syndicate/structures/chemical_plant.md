# Chemical Plant

Syndicate tech building enabling the Syndicate's explosives and propulsion technologies. Prerequisite for the **Grenadier** (2026-11-25) and the Vehicle Assembly. It **researches** the explosives upgrades (user, 2026-12-14; Research, below).

## Entity Type - Structure Type (Underground)
## Tier Requirement - 1
## TechPrerequisite - None
**Placeholder stats** (designer, 2026-11-25, Q0071; like the Optics Lab):
## Size - 2x2
## Cost - 150 Space Crystals (no Supplies)
## Build Time - 400 frames (25 seconds)
## HP - 400
## PointArmor - 6 (underground expansion, n = 6; README > Tunnel Expansions > High armor underground)
## FullArmor - 24
## Groupable - true
## Commands - research (Research > Panel, below)

## Research
(user, 2026-12-14) **Mirrors the Optics Lab** (factions/syndicate/structures/optics_lab.md > Research): one weapon **level line of 3 levels** (core/tech_and_research.md > Research) and one-offs (below).

### Explosive Weapons
(named by the user, 2026-12-14) Raises the Damage of every Syndicate **explosive** weapon: the **Grenadier**'s grenade, the **Assault Bike**'s mortar and the **Specter**'s bomb (each a total spread over its circle: systems/combat.md > AoEDamage).
- Not the Sonic or EMP Grenade: they deal no damage (designer reading).
- Per-level bonus: in each unit's own stats (**Upgrades per level**; core/tech_and_research.md > Upgrade stats).

### Pressurized Tanks
(user, 2026-12-14; name from the designer's suggestions, picked by the user) A one-off for the **Shadebringer**: a **bigger tank** for Sludge and Cover (factions/syndicate/units/shadebringer.md > Charges and recharging).
- **Requires** (user): a **Vehicle Assembly** and a **Vault** (what the Shadebringer needs to be produced, as the Optics Lab's one-offs).
- **Placeholder** (designer, 2026-12-14): tank **200 → 250** (25 s of one toggle from full, 12.5 s of both). Shadebringers already on the field get the larger tank on completion, the extra **starting empty** and refilling inside the network as usual (as High-Density Batteries; designer reading); new ones start full (250).

### Concussive Charges
(user, 2026-12-14; name from the designer's suggestions, picked by the user) A one-off that **increases the blast radius of both ability grenades**: the Grenadier's **EMP Grenade** and the Guard's **Sonic Grenade** (factions/syndicate/units/grenadier.md > EMP Grenade, guard.md > Sonic Grenade; swapped 2026-12-15). Not the Grenadier's normal grenade.
- **Requires** (user): a **Vault** (the grenades' unlock).
- **Placeholder** (designer, 2026-12-14; accepted by the user): radius **64 → 96 su** (1 → 1.5 grid units; about 2.25× the area) for both. A grenade uses the radius in force when it **bursts** (designer reading).

### Level requirements
(user, 2026-12-14) As every Syndicate weapon line (factions/syndicate/overview.md > Research): each level needs the previous one completed, plus:

| Line | Level 1 | Level 2 | Level 3 |
|---|---|---|---|
| Explosive Weapons | the Chemical Plant | a **Tier 2+ Tunnel** | a **Tier 3 Tunnel** |

### Costs
**Placeholder values** (designer, 2026-12-14, as Laser Weapons; numbers and costs later with unit stats, user):

| Technology | Cost | Time |
|---|---|---|
| Explosive Weapons 1 | 100 Space Crystals | 960 frames (60 s) |
| Explosive Weapons 2 | 175 Space Crystals + 2 Supplies | 1200 frames (75 s) |
| Explosive Weapons 3 | 250 Space Crystals + 4 Supplies | 1440 frames (90 s) |
| Pressurized Tanks | 150 Space Crystals + 2 Supplies | 960 frames (60 s) |
| Concussive Charges | 150 Space Crystals + 2 Supplies | 960 frames (60 s) |

Research queue **5** (designer reading, as the Optics Lab).

### Panel
(designer reading, as the Optics Lab)
- **Q: Explosive Weapons**: shows the line's next level and queues it; greyed with the reason while a requirement is missing or the previous level is queued or in progress; gone once level 3 is queued (core/tech_and_research.md > Research buttons).
- **W: Pressurized Tanks**, **E: Concussive Charges**: each queues its one-off; greyed with the reason while a required building is missing ("Requires a Vault"); gone while queued and once researched.
- **X: Cancel Upgrade**: cancels the last entry in the research queue, full refund.
