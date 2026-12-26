# 1134 — Colonists research: level line costs (crystals, then the building's resource, then Flux)

- **Date**: 2026-12-25T23:35:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/structures/README.md > Upgrade Layout` (Level line costs; one-offs paragraph)
  - `factions/colonists/structures/fusion_core.md`, `exophysics_engine.md`, `structural_analyzer.md` (research cost lines)

## What changed and why
The user set the costs of the Colonists' three-level research lines. Each level costs the previous level's cost plus one more resource:
- **Level 1 (+1)**: 100 Space Crystals;
- **Level 2 (+2)**: 100 Space Crystals + **100 of the building's resource**, the refined resource its building costs;
- **Level 3 (+3)**: 100 Space Crystals + 100 of the building's resource + **100 Flux**.

| Line | Building | Level 2 adds | Level 3 adds |
|---|---|---|---|
| Energy Weapons, Shield Generators | Fusion Core | 100 Essence | 100 Essence + 100 Flux |
| Antimatter Generators | Exophysics Engine | 100 Alloys | 100 Alloys + 100 Flux |
| Adaptive Suits, Adaptive Plating, Adaptive Spaceframes | Structural Analyzer | 100 Alloys | 100 Alloys + 100 Flux |

This applies the 2026-12-14 rule that higher research is gated by refined resources rather than buildings. Level 2 needs that building's refinery, and Level 3 needs the whole refining chain.

## Implementation impact
- **Replaces the Space Crystals-only placeholders** for the level lines: 100 / 175 / 250 Space Crystals.
- **Times unchanged** (placeholders): 60 / 75 / 90 s.
- **One-offs keep their placeholder** (150 Space Crystals, 60 s) until their resources are set.

## Verification
- **Energy Weapons Level 2**: unavailable without 100 Essence, even with plenty of Space Crystals.
- **Adaptive Plating Level 3**: deducts 100 Space Crystals, 100 Alloys and 100 Flux.
