# 1127 — Colonists unit costs: amounts for the six that changed resource types

- **Date**: 2026-12-25T22:10:00Z
- **Answers**: —
- **Docs**:
  - cost lines in `factions/colonists/units/{observer,transporter,demolisher,talon,psion,carrier}.md`
  - unit lists in `factions/colonists/structures/{robo_portal,heavy_portal,star_portal,bio_portal}.md`

## What changed and why
The user accepted the designer's proposed amounts for 1126's resource types, as **provisional** costs. Each keeps the unit's previous total, since a refined resource is worth one Space Crystal plus the Drone time to refine it.

| Unit | New cost | Was |
|---|---|---|
| Observer | 50 Space Crystals + 25 Essence | 75 Space Crystals |
| Transporter | 75 Space Crystals + 50 Essence | 125 Space Crystals |
| Demolisher | 175 Space Crystals + 75 Alloys (the user is reviewing it in the Demolisher pass) | 250 Space Crystals |
| Talon | 100 Space Crystals + 50 Essence + 25 Alloys | 175 Space Crystals |
| Psion | 50 Essence + 150 Flux | 50 Space Crystals + 150 Flux |
| Carrier | 250 Alloys + 150 Flux | 400 Space Crystals |

Build times are unchanged.

## Implementation impact
- Charge the new costs at the portals. The rules are the same as for buildings: deduct each resource, and the button is unavailable without enough of every one. Cancelling refunds each resource.
- **The Psion and the Carrier cost no Space Crystals at all.**
- **Refined resources needed**:
  - Observer, Transporter and Talon need Essence;
  - Demolisher and Talon need Alloys;
  - Psion and Carrier need Flux.

## Verification
- **Talon**: building one deducts 100 Space Crystals, 50 Essence and 25 Alloys.
- **Carrier**: with 0 Space Crystals but 250 Alloys and 150 Flux, a Carrier can be built.
- **Psion**: unavailable without Essence, even with 150 Flux.
