# Fusion Core

A fusion power-generation facility. Unlocks the Colonists' anti-ground energy-beam defense.

## Entity Type - Structure Type
## Faction - Colonists
## TechPrerequisite - None (Colonists buildings have no TechPrerequisites)

## Unlocks
- **Plasma Turret** Warp In (TechPrerequisite of a defensive structure)
- **Shield Battery** production at the Heavy Portal (Unit Prerequisite, together with a Structural Analyzer; user, 2026-12-06)
- **Transporter** production at the Robo Portal (Unit Prerequisite, together with a Relay Array; user, 2026-12-25)

## Research
- **Shield Generators** (named by the user, 2026-12-14; 3 levels) — shield upgrades: each level increases ShieldRegenRate (base 4 Shields/second, systems/combat.md > Shields). Does not change MaxShields. Applies to all Colonists units **and buildings** (the same objects that share the base rate). **One bonus for every object** (designer reading, confirmed by the user 2026-12-14: the base rate is shared, so its upgrade is too), placeholder **+1 Shields per second per level** (4 → 5 / 6 / 7). The user is unsure between +1 and +2 per level (+2 "might be too strong"): settle in the numbers pass. Regeneration bonuses from auras (Shield Battery's Regeneration Field, Carrier's aura) add on top (designer reading).
- **Energy Weapons** (named by the user, 2026-12-14; 3 levels) — energy weapon upgrades: improve the Colonists' energy weapons: beam/particle weapons such as the Plasma Turret's beam the **Lancer's beam** (user, 2026-12-06), the **Talon's plasma bolts** (user, 2026-12-06), the **Demolisher's beam** (designer reading, 2026-12-07), the **Psion's melee attack** (designer reading, 2026-12-12, as the Sabre's), and both Legionnaire weapons, and the **Slinger (Rifle)'s** plasma rifle (the Legionnaire (Rifle)'s weapon; 2026-12-06) (the Legionnaire (Sabre)'s melee weapon and the Legionnaire (Rifle)'s ranged weapon). Antimatter missiles are excluded (upgraded at the Exophysics Engine).

Costs (user, 2026-12-25): Level 1 **100 Space Crystals**, Level 2 **100 Space Crystals + 100 Essence**, Level 3 **100 Space Crystals + 100 Essence + 100 Flux**; times: placeholders (factions/colonists/structures/README.md > Upgrade Layout).

### Power Cells
(user, 2026-12-14; named by the user) A **one-off**: **+50 MaxEnergy** for the **Transporter** and the **Shield Battery** (200 → 250), and **+25% energy regeneration** (0.75 → 0.9375 per second) (user, 2026-12-16: systems/mechanics/energy_and_effects.md > Energy pools). Existing units' current energy is unchanged; they can now fill to the new maximum (designer reading, as Psionic Resonance).
- **Requires**: nothing (Colonists research has no building requirements). Cost: **100 Space Crystals + 100 Essence** (user, 2026-12-25; was the 150 Space Crystals placeholder); time: 960 frames (60 s), placeholder.

### Stasis Shield
(user, 2026-12-14; named by the user, the ability's own name, as Preservation) A **one-off**: **unlocks the Shield Battery's Stasis Shield** (factions/colonists/units/shield_battery.md > Stasis Shield): Tech gate, checked continuously, so existing Shield Batteries gain it. Overcharge needs no research.
- **Requires**: nothing. Cost: **150 Space Crystals + 150 Essence** (user, 2026-12-25; was the 150 Space Crystals placeholder); time: 960 frames (60 s), placeholder.

### Plasma Drills
(user, 2026-12-14; named by the user) A **one-off** economic upgrade: Drones **mine faster**: a load of 8 in **25 frames** instead of 32, raising each patch's maximum output (more Drones needed to saturate it). Works with the Structural Analyzer's Compact Storage (factions/colonists/units/drone.md > gathering table).
- **Requires**: nothing (Colonists research has no building requirements; gated by resource costs: factions/colonists/structures/README.md > Upgrade Layout). Cost: **100 Space Crystals + 100 Essence** (user, 2026-12-25; was the 150 Space Crystals placeholder); time: 960 frames (60 s), placeholder.

**Placeholder stats** (designer, 2026-12-07, Q0230, user's standing permission; tune in the numbers pass):
- Size **3x3**; SymmetryType AAAA; MaxHP **500**; MaxShields **100**; PointArmor **1**, FullArmor **9** (Building armor rule, n = 1 × 9 squares); SightRange **4 grid units**; Groupable true.
- Warp In: **100 Space Crystals + 50 Essence** (provisional; was 150 Space Crystals), **640 frames (40 s)** (factions/colonists/economy.md > Warp In > Constructs List; refined resources, as the Tech Model intends: user, 2026-12-25, 1122/1124).
- ObjectInterfaceState (designer reading, 2026-12-14): research buttons **Q: Shield Generators**, **W: Energy Weapons**, **E: Plasma Drills**, **R: Power Cells**, **A: Stasis Shield** (second row: the panel is a 4x3 grid) (a level line's button shows and queues its next level, greyed until the previous one completes; a one-off, or a line's level 3, is gone once queued: core/tech_and_research.md > Research buttons), **X: Cancel Upgrade**; research queue **5** (placeholder). More buttons if more research is added.
