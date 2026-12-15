# Navigation Spire

A tall, lighthouse-like communications structure that provides navigation guidance for large aircraft in this world's skies (see Tech Model > Operability Principle).

## Entity Type - Structure Type
## Faction - Colonists
## TechPrerequisite - None (Colonists buildings have no TechPrerequisites)

## Unlocks
- **Large flying units** (Unit Prerequisite), produced at the Star Portal: the **Carrier** (factions/colonists/units/carrier.md).

## Research
(user, 2026-12-14) Two **one-offs** for the **Carrier**'s service aboard (factions/colonists/units/carrier.md > Service aboard). Requires nothing (factions/colonists/structures/README.md > Upgrade Layout); placeholder costs there. (A Carrier capacity upgrade was considered and dropped by the user: capacity stays 6.)

### Charge Accelerators
(user, 2026-12-14; named by the user) The Carrier **charges each Talon faster**: placeholder **8 s → 5 s** (128 → 80 frames). A charge under way when it completes continues at the new rate (designer reading).

### Hangar Fabricators
(user, 2026-12-14; named by the user) The Carrier **repairs faster**: placeholder **10 → 15 HP per second** (a Talon's 100 HP in about 7 s instead of 10).

**Placeholder stats** (designer, 2026-12-07, Q0230, user's standing permission; tune in the numbers pass):
- Size **2x2**; SymmetryType AAAA; MaxHP **300**; MaxShields **50**; PointArmor **1**, FullArmor **4** (Building armor rule, n = 1 × 4 squares); SightRange **6 grid units**; Groupable true.
- Warp In: **150 Space Crystals, 640 frames (40 s)** (factions/colonists/economy.md > Warp In > Constructs List). Space Crystals only for now: whether tech buildings cost refined resources (Alloys, Essence, Flux), as the Tech Model intends, is decided in the numbers pass (user, 2026-12-07).
- ObjectInterfaceState (designer reading, 2026-12-14): **Q: Charge Accelerators**, **W: Hangar Fabricators** (gone while queued and once complete), **X: Cancel Upgrade**; research queue **5** (placeholder).
