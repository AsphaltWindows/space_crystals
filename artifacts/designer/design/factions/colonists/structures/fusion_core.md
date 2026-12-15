# Fusion Core

A fusion power-generation facility. Unlocks the Colonists' anti-ground energy-beam defense.

## Entity Type - Structure Type
## Faction - Colonists
## TechPrerequisite - None (Colonists buildings have no TechPrerequisites)

## Unlocks
- **Plasma Turret** Warp In (TechPrerequisite of a defensive structure)
- **Shield Battery** production at the Heavy Portal (Unit Prerequisite, together with a Structural Analyzer; user, 2026-12-06)

## Research
- **Shield Generators** (named by the user, 2026-12-14; 3 levels) — shield upgrades: each level increases ShieldRegenRate (base 4 Shields/second, systems/combat.md > Shields). Does not change MaxShields. Applies to all Colonists units **and buildings** (the same objects that share the base rate). Per-level increase TBD.
- **Energy Weapons** (named by the user, 2026-12-14; 3 levels) — energy weapon upgrades: improve the Colonists' energy weapons: beam/particle weapons such as the Plasma Turret's beam the **Lancer's beam** (user, 2026-12-06), the **Talon's plasma bolts** (user, 2026-12-06), the **Demolisher's beam** (designer reading, 2026-12-07), the **Psion's melee attack** (designer reading, 2026-12-12, as the Sabre's), and both Legionnaire weapons, and the **Slinger (Rifle)'s** plasma rifle (the Legionnaire (Rifle)'s weapon; 2026-12-06) (the Legionnaire (Sabre)'s melee weapon and the Legionnaire (Rifle)'s ranged weapon). Antimatter missiles are excluded (upgraded at the Exophysics Engine).

Levels, costs, and times TBD.

### Plasma Drills
(user, 2026-12-14; named by the user) A **one-off** economic upgrade: Drones **mine faster**: a load of 8 in **25 frames** instead of 32, raising each patch's maximum output (more Drones needed to saturate it). Works with the Structural Analyzer's Compact Storage (factions/colonists/units/drone.md > gathering table).
- **Requires**: nothing (Colonists research has no building requirements; gated by resource costs: factions/colonists/structures/README.md > Upgrade Layout). Cost: numbers pass.

**Placeholder stats** (designer, 2026-12-07, Q0230, user's standing permission; tune in the numbers pass):
- Size **3x3**; SymmetryType AAAA; MaxHP **500**; MaxShields **100**; PointArmor **1**, FullArmor **9** (Building armor rule, n = 1 × 9 squares); SightRange **4 grid units**; Groupable true.
- Warp In: **150 Space Crystals, 640 frames (40 s)** (factions/colonists/economy.md > Warp In > Constructs List). Space Crystals only for now: whether tech buildings cost refined resources (Alloys, Essence, Flux), as the Tech Model intends, is decided in the numbers pass (user, 2026-12-07).
- ObjectInterfaceState: **no commands beyond selection** until its research is designed; research buttons are added then.
