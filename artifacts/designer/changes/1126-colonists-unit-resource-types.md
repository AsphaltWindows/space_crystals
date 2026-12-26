# 1126 — Colonists units: which resources each costs (amounts to set)

- **Date**: 2026-12-25T22:00:00Z
- **Answers**: —
- **Docs**:
  - cost lines in `factions/colonists/units/{observer,transporter,demolisher,talon,psion,carrier}.md`
  - unit lists in `factions/colonists/structures/{robo_portal,heavy_portal,star_portal,bio_portal}.md`

## What changed and why
The user set **which resources** each Colonists unit costs:

| Unit | Resources | Before |
|---|---|---|
| Legionnaire, Slinger, Drone, Lancer | Space Crystals | unchanged |
| Observer | Space Crystals + **Essence** | 75 Space Crystals |
| Transporter | Space Crystals + **Essence** | 125 Space Crystals |
| Shield Battery | Space Crystals + **Essence** | unchanged (100 + 100) |
| Warden | Space Crystals + **Alloys** | unchanged (175 + 50) |
| Demolisher | Space Crystals + **Alloys** | 250 Space Crystals |
| Talon | Space Crystals + **Essence + Alloys** | 175 Space Crystals |
| Psion | **Essence + Flux**, no Space Crystals | 50 Space Crystals + 150 Flux |
| Carrier | **Alloys + Flux**, no Space Crystals | 400 Space Crystals |

**Amounts are still to set** for the six that changed. They are being set with the user next.

## Implementation impact
- None yet. Keep the current costs until amounts arrive in the next entry.

## Verification
- None until amounts are set.
