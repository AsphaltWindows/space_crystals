# Navigation Spire

A tall, lighthouse-like communications structure that provides navigation guidance for large aircraft in this world's skies (see Tech Model > Operability Principle).

## Entity Type - Structure Type
## Faction - Colonists
## TechPrerequisite - None (Colonists buildings have no TechPrerequisites)

## Unlocks
- **Large flying units** (Unit Prerequisite), produced at the Star Portal: the **Carrier** (factions/colonists/units/carrier.md).

## Research
(user, 2026-12-14) Two **one-offs** for the **Carrier**'s service aboard (factions/colonists/units/carrier.md > Service aboard). Requires nothing (factions/colonists/structures/README.md > Upgrade Layout); costs below. (A Carrier capacity upgrade was considered and dropped by the user: capacity stays 6.)

### Charge Accelerators
(user, 2026-12-14; named by the user) The Carrier **charges each Talon faster**: placeholder **8 s → 5 s** (128 → 80 frames). A charge under way when it completes continues at the new rate (designer reading).
- Cost: **100 Essence + 100 Flux** (user, 2026-12-25; no Space Crystals; briefly 100 Alloys + 100 Essence; was the 150 Space Crystals placeholder); time: 960 frames (60 s), placeholder.

### Hangar Fabricators
(user, 2026-12-14; named by the user) The Carrier **repairs faster**: placeholder **10 → 15 HP per second** (a Talon's 100 HP in about 7 s instead of 10).
- Cost: **100 Alloys + 100 Flux** (user, 2026-12-25; no Space Crystals; was the 150 Space Crystals placeholder); time: 960 frames (60 s), placeholder.

**Placeholder stats** (designer, 2026-12-07, Q0230, user's standing permission; tune in the numbers pass):
- Size **2x2**; SymmetryType AAAA; MaxHP **300**; MaxShields **50**; PointArmor **1**, FullArmor **4** (Building armor rule, n = 1 × 4 squares); SightRange **6 grid units**; Groupable true.
- Warp In: **100 Space Crystals + 50 Alloys + 50 Flux** (provisional; was 150 Space Crystals), **640 frames (40 s)** (factions/colonists/economy.md > Warp In > Constructs List; refined resources, as the Tech Model intends: user, 2026-12-25, 1122/1124).
- ObjectInterfaceState (designer reading, 2026-12-14): **Q: Charge Accelerators**, **W: Hangar Fabricators** (gone while queued and once complete), **X: Cancel Upgrade**; research queue **5** (placeholder).
