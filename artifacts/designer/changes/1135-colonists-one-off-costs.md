# 1135 — Colonists research: one-off costs

- **Date**: 2026-12-25T23:55:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/structures/README.md > Upgrade Layout` (One-off costs)
  - cost lines under each one-off in `factions/colonists/structures/{fusion_core,exophysics_engine,structural_analyzer,relay_array,navigation_spire,psionic_amplifier}.md`

## What changed and why
The user set each Colonists one-off's cost, one at a time. They replace the 150 Space Crystals placeholders (Q0264).

| One-off | Building | Cost |
|---|---|---|
| Plasma Drills | Fusion Core | 100 Space Crystals + 100 Essence |
| Power Cells | Fusion Core | 100 Space Crystals + 100 Essence |
| Stasis Shield | Fusion Core | 150 Space Crystals + 150 Essence |
| Field Catalysts | Exophysics Engine | 100 Space Crystals + 100 Alloys |
| Compact Storage | Structural Analyzer | 100 Space Crystals + 100 Alloys |
| Low-Latency Control | Relay Array | 150 Space Crystals + 150 Essence |
| Wideband Sensors | Relay Array | 100 Space Crystals + 100 Essence |
| Charge Accelerators | Navigation Spire | **100 Essence + 100 Flux** (briefly 100 Alloys + 100 Essence) |
| Hangar Fabricators | Navigation Spire | **100 Alloys + 100 Flux** |
| Psionic Resonance | Psionic Amplifier | **100 Essence + 100 Flux** |
| Preservation | Psionic Amplifier | 150 Space Crystals + 150 Essence |

The three in bold cost no Space Crystals.

## Implementation impact
- Charge these costs. Each resource is deducted, and the button is unavailable without enough of every one.
- **Times unchanged** (placeholder): 60 s each.
- **Research queue**: still 5.
- All Colonists research now has resource costs (level lines in 1134).

## Verification
- **Stasis Shield**: researching it at a Fusion Core deducts 150 Space Crystals and 150 Essence.
- **Hangar Fabricators**: with 0 Space Crystals but 100 Alloys and 100 Flux, it can be researched.
