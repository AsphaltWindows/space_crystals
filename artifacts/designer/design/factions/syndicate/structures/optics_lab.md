# Optics Lab

Syndicate tech building enabling the Syndicate's laser weaponry. It is the prerequisite for the **Guard** (laser rifle), the **Laser Turret** (2026-11-24), the **Laser Battery** and the **Phantom** (2026-11-25), and it **researches** the laser upgrades, **Refract**, **High-Density Batteries** and **Precision Collimators** (user, 2026-12-14; Research, below).

## Entity Type - Structure Type (Underground)
## Tier Requirement - 1
## TechPrerequisite - None
**Placeholder stats** (designer, 2026-11-25, Q0059; the Hideout's values with a lower cost):
## Size - 2x2
## Cost - 150 Space Crystals (no Supplies)
## Build Time - 400 frames (25 seconds)
## HP - 400
## PointArmor - 6 (underground expansion, n = 6; README > Tunnel Expansions > High armor underground)
## FullArmor - 24
## Groupable - true
## Commands - research (Research > Panel, below)

## Research
(user, 2026-12-14) One **level line of 3 levels** and three **one-off** technologies (core/tech_and_research.md > Research: shared rules, levels as a chain of technologies).

### Laser Weapons
(named by the user, 2026-12-14: "laser weapon upgrades", as the GDO's Missile Weapons and Barrel Weapons) Raises the Damage of every Syndicate **laser** weapon: the **Guard**'s laser rifle, the **Laser Battery**'s surges, the **Phantom**'s laser and the **Laser Turret**.
- **Laser Battery** (user, 2026-12-14): the line raises its **base damage**, the damage of a normal surge with sufficient power. Empty-battery and Amplify surges are worked out from the base damage by the ^(2/3) rule, so they rise in proportion (designer reading; factions/syndicate/units/laser_battery.md > Attack). A Prism armed by a relay deals the sum of the relaying Batteries' surges, so it carries their upgrades (factions/syndicate/units/laser_battery.md > Relay).
- Per-level bonus: in each unit's own stats (**Upgrades per level**; core/tech_and_research.md > Upgrade stats).

### Refract
(user, 2026-12-14) A one-off technology that **unlocks Refract** (needs a **Vehicle Assembly**: the building that produces the Assault Bike and Shadebringer; user) for the **Assault Bike**, the **Shadebringer**, the **Phantom** and the **Specter** (aircraft added by the user, 2026-12-14) (systems/mechanics/refract.md; core/tech_and_research.md > Tech Gates). Until it is researched, their Refract button is greyed ("Requires Refract").

### High-Density Batteries
(named by the user, 2026-12-14) A one-off for the **Laser Battery**: its battery **capacity +20** (user; 100 → **120**). Needs **what the Laser Battery needs to be produced** (user, 2026-12-14): a **Vehicle Assembly** (its producer) and an **Optics Lab** (its prerequisite: this building). (Replaces "a Tier 2+ Tunnel"; the Vehicle Assembly is a Tier 2 expansion.)
- **Batteries already on the field** (designer reading; core/tech_and_research.md > Shared Rules 1): they get the larger capacity when the research completes; the extra 20 **starts empty** and charges at the normal rate. New Batteries start full (120).
- So it fires more normal surges before running low, and **Amplify from full** spends 120 instead of 100.

### Precision Collimators
(named by the user, 2026-12-14) A one-off that increases the **Relay** range **by 1 grid unit** (user). Needs **what the Prism needs to be produced** (user, 2026-12-14): an **Aerospace Assembly** (its producer) and an **Orbital Command** (its prerequisite). (Replaces "a Tier 3 Tunnel"; both are Tier 3 expansions.)
- **Which range** (user, 2026-12-14): **Prism to Prism** only (8 → **9**), so relay chains reach further. Battery to Prism is the deployed Battery's anti-air weapon Range (factions/syndicate/units/laser_battery.md > Relay), and the armed Prism's own attack range (6), are unchanged.
- Applies to the player's existing and future Prisms (Shared Rules 1).

### Level requirements
(user, 2026-12-14) Each level needs the previous level completed (core/tech_and_research.md > Research Prerequisites), plus the **Tunnel tier** of the Syndicate weapon lines (factions/syndicate/overview.md > Research):

| Line | Level 1 | Level 2 | Level 3 |
|---|---|---|---|
| Laser Weapons | the Optics Lab | a **Tier 2+ Tunnel** | a **Tier 3 Tunnel** |

One-offs (user, 2026-12-14): each needs the buildings behind the units it upgrades (replacing Tunnel tiers for the one-offs; the weapon line keeps its tiers):

| One-off | Requires (besides the Optics Lab) |
|---|---|
| Refract | a **Vehicle Assembly** |
| High-Density Batteries | a **Vehicle Assembly** (the Laser Battery's producer and prerequisite) |
| Precision Collimators | an **Aerospace Assembly** and an **Orbital Command** (the Prism's producer and prerequisite) |

Required buildings count once finished, anywhere in the network (core/tech_and_research.md > Counting Rule).

Checked only when queued; losing the Tunnel (or its tier) later cancels nothing.

### Costs
**Placeholder values** (designer, 2026-12-14, user's standing permission; tune in the numbers pass; the GDO's times, with Supplies in the Syndicate's smaller amounts, as Tunnel costs):

| Technology | Cost | Time |
|---|---|---|
| Laser Weapons 1 | 100 Space Crystals | 960 frames (60 s) |
| Laser Weapons 2 | 175 Space Crystals + 2 Supplies | 1200 frames (75 s) |
| Laser Weapons 3 | 250 Space Crystals + 4 Supplies | 1440 frames (90 s) |
| Refract | 150 Space Crystals + 2 Supplies | 960 frames (60 s) |
| High-Density Batteries | 150 Space Crystals + 2 Supplies | 960 frames (60 s) |
| Precision Collimators | 150 Space Crystals + 2 Supplies | 960 frames (60 s) |

Research queue **5** (designer reading, as the GDO research buildings).

### Panel
(designer reading, as factions/gdo/structures/arsenal.md > Research > Panel)
- **Q: Laser Weapons**: shows the line's **next level** (e.g. "Laser Weapons 2") and queues it; greyed with the reason while a requirement is missing or the previous level is still queued or in progress; gone once level 3 is queued (core/tech_and_research.md > Research buttons).
- **W: Refract**, **E: High-Density Batteries**, **R: Precision Collimators**: each queues its one-off; greyed with the reason while a required building is missing ("Requires a Vehicle Assembly"); gone while queued and once researched.
- **X: Cancel Upgrade**: cancels the last entry in the research queue, full refund (core/tech_and_research.md > Shared Rules 6).
