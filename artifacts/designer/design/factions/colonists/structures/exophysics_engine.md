# Exophysics Engine

A computing facility that models the physics of this planet's surface — gravity, atmosphere, terrain — for the Colonists, to whom Earth is the alien world. Researches upgrades and unlocks the Colonists' antimatter-missile technology.

## Entity Type - Structure Type
## Faction - Colonists
## TechPrerequisite - None (Colonists buildings have no TechPrerequisites)

## Unlocks
- **Slinger** production at the Bio Portal (Unit Prerequisite; it comes out as a Slinger (Missile) and can convert to a Slinger (Rifle))
- **Warden** production at the Heavy Portal (Unit Prerequisite; user, 2026-12-06)
- **Skysling** Warp In (TechPrerequisite of a defensive structure)

## Research
**Antimatter Generators** (named by the user, 2026-12-14; 3 levels) — antimatter weapon upgrades: improve antimatter weapons (Slinger (Missile), Skysling; the **Warden's** torpedoes, user, 2026-12-06; its missiles were removed 2026-12-22). Costs (user, 2026-12-25): Level 1 **100 Space Crystals**, Level 2 **100 Space Crystals + 100 Alloys**, Level 3 **100 Space Crystals + 100 Alloys + 100 Flux**; times: placeholders (factions/colonists/structures/README.md > Upgrade Layout).

### Field Catalysts
(user, 2026-12-14; named by the user) A **one-off** economic upgrade: the **Alloy Furnace, Essence Refinery and Flux Reactor convert faster** (factions/colonists/economy.md > Refining). Placeholder (designer): **+25% conversion speed** (base 8 per second for every refinery, user 2026-12-25, so 10 per second).
- **Requires**: nothing (Colonists research has no building requirements; gated by resource costs: factions/colonists/structures/README.md > Upgrade Layout). Cost: **100 Space Crystals + 100 Alloys** (user, 2026-12-25; was the 150 Space Crystals placeholder); time: 960 frames (60 s), placeholder.

**Placeholder stats** (designer, 2026-12-07, Q0230, user's standing permission; tune in the numbers pass):
- Size **3x3**; SymmetryType AAAA; MaxHP **450**; MaxShields **50**; PointArmor **1**, FullArmor **9** (Building armor rule, n = 1 × 9 squares); SightRange **4 grid units**; Groupable true.
- Warp In: **100 Space Crystals + 50 Alloys** (provisional; was 150 Space Crystals), **640 frames (40 s)** (factions/colonists/economy.md > Warp In > Constructs List; refined resources, as the Tech Model intends: user, 2026-12-25, 1122/1124).
- ObjectInterfaceState (designer reading, 2026-12-14): research buttons **Q: Antimatter Generators**, **W: Field Catalysts** (a level line's button shows and queues its next level, greyed until the previous one completes; a one-off, or a line's level 3, is gone once queued: core/tech_and_research.md > Research buttons), **X: Cancel Upgrade**; research queue **5** (placeholder). More buttons if more research is added.
