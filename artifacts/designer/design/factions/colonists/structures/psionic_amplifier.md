# Psionic Amplifier

A facility that amplifies psionic power, allowing the Colonists' psionic units to function on this world's surface (see Tech Model > Operability Principle).

## Entity Type - Structure Type
## Faction - Colonists
## TechPrerequisite - None (Colonists buildings have no TechPrerequisites)

## Unlocks
- **Psion** production at the Bio Portal (Unit Prerequisite; factions/colonists/units/psion.md; 2026-12-11).
- **Psionic air unit** at the Star Portal (Unit Prerequisite) — **pinned** for later (user, 2026-12-13: rosters complete for now; factions/colonists/units/README.md > Roster status).

## Research
(user, 2026-12-14) Two **one-offs** for the **Psion** (factions/colonists/units/psion.md). Require nothing (factions/colonists/structures/README.md > Upgrade Layout); costs below.

### Psionic Resonance
(user, 2026-12-14; named by the user) Raises the Psion's **MaxEnergy**: placeholder **200 → 250**, and its **energy regeneration by 25%** (0.75 → 0.9375 per second) (user, 2026-12-16: systems/mechanics/energy_and_effects.md > Energy pools). Existing Psions' current energy is unchanged; they can now fill to the new maximum (designer reading).
- Cost: **100 Essence + 100 Flux** (user, 2026-12-25; no Space Crystals; was the 150 Space Crystals placeholder); time: 960 frames (60 s), placeholder.

### Preservation
(user, 2026-12-14; named by the user, the ability's own name, as the Cults Shrine's Empowerment) **Unlocks the Psion's Preservation** (self-stasis): Tech gate, checked continuously, so existing Psions gain it.
- Cost: **150 Space Crystals + 150 Essence** (user, 2026-12-25; was the 150 Space Crystals placeholder); time: 960 frames (60 s), placeholder.

**Placeholder stats** (designer, 2026-12-07, Q0230, user's standing permission; tune in the numbers pass):
- Size **3x3**; SymmetryType AAAA; MaxHP **450**; MaxShields **50**; PointArmor **1**, FullArmor **9** (Building armor rule, n = 1 × 9 squares); SightRange **4 grid units**; Groupable true.
- Warp In: **100 Space Crystals + 50 Essence + 75 Flux** (provisional; was 200 Space Crystals), **800 frames (50 s)** (factions/colonists/economy.md > Warp In > Constructs List; refined resources, as the Tech Model intends: user, 2026-12-25, 1122/1124).
- ObjectInterfaceState (designer reading, 2026-12-14): **Q: Psionic Resonance**, **W: Preservation** (gone while queued and once complete), **X: Cancel Upgrade**; research queue **5** (placeholder).
