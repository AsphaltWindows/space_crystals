# Structural Analyzer

A facility that analyzes this world's local materials and conditions and transmits the results home, so the homeworld can fabricate armor and structures optimized for the surface. Everything is still built off-world; the Structural Analyzer supplies the local knowledge (see Tech Model > Operability Principle).

## Entity Type - Structure Type
## Faction - Colonists
## TechPrerequisite - None (Colonists buildings have no TechPrerequisites)

## Unlocks
- **Treaded vehicles** (TrackedVehicle base) at the Heavy Portal (Unit Prerequisite) — their treads and armor must be adapted to this world's terrain. The **Shield Battery** (which also needs a Fusion Core) and the **Demolisher**.

## Research
- **Armor upgrades** — all Colonists armor upgrades are researched here: separate lines (3 levels each; named by the user, 2026-12-14): **Adaptive Suits** (infantry), **Adaptive Plating** (vehicles), **Adaptive Spaceframes** (flying units). Costs, each line (user, 2026-12-25): Level 1 **100 Space Crystals**, Level 2 **100 Space Crystals + 100 Alloys**, Level 3 **100 Space Crystals + 100 Alloys + 100 Flux**; times: placeholders (factions/colonists/structures/README.md > Upgrade Layout). Coverage: Adaptive Suits: Legionnaire (both forms), Slinger (both forms), Psion. Adaptive Plating: Lancer, Warden, Demolisher, Shield Battery, and the **Drone** (user, 2026-12-14). Adaptive Spaceframes: Talon, Carrier, Observer, Transporter. Per-unit bonuses: each unit's Upgrades per level. Buildings get no armor upgrades (their upgradeable protection is shield regeneration, via the Fusion Core). Costs and times: placeholders in factions/colonists/structures/README.md > Upgrade Layout (Q0264).

### Compact Storage
(user, 2026-12-14; named by the user) A **one-off** economic upgrade: Drones **carry 10 per load** instead of 8 (every resource type). Mining time grows with the load (40 frames for 10, 32 with Plasma Drills), so a patch's output is unchanged by it alone but **fewer Drones saturate a patch**; with Plasma Drills, saturation returns to about the original number at +25% output (factions/colonists/units/drone.md > gathering table).
- **Requires**: nothing (Colonists research has no building requirements; gated by resource costs: factions/colonists/structures/README.md > Upgrade Layout). Cost: **100 Space Crystals + 100 Alloys** (user, 2026-12-25; was the 150 Space Crystals placeholder); time: 960 frames (60 s), placeholder.

### Rationale: why armor is not researched at the Alloy Furnace
The refineries stay purely economic buildings. Refinery placement is driven by Drone logistics (near patches and Egress Nodes), while research buildings want safe placement; a refinery that also researched would force a bad trade-off, and a raid on it would cost both economy and research (Research rule 7). Every player builds an Alloy Furnace anyway, so armor there would come free with the economy — whereas every other Colonists upgrade or unlock is a commitment to a dedicated building.

**Placeholder stats** (designer, 2026-12-07, Q0230, user's standing permission; tune in the numbers pass):
- Size **3x3**; SymmetryType AAAA; MaxHP **450**; MaxShields **50**; PointArmor **1**, FullArmor **9** (Building armor rule, n = 1 × 9 squares); SightRange **4 grid units**; Groupable true.
- Warp In: **100 Space Crystals + 50 Alloys** (provisional; was 150 Space Crystals), **640 frames (40 s)** (factions/colonists/economy.md > Warp In > Constructs List; refined resources, as the Tech Model intends: user, 2026-12-25, 1122/1124).
- ObjectInterfaceState (designer reading, 2026-12-14): research buttons **Q: Adaptive Suits**, **W: Adaptive Plating**, **E: Adaptive Spaceframes**, **R: Compact Storage** (a level line's button shows and queues its next level, greyed until the previous one completes; a one-off, or a line's level 3, is gone once queued: core/tech_and_research.md > Research buttons), **X: Cancel Upgrade**; research queue **5** (placeholder). More buttons if more research is added.
