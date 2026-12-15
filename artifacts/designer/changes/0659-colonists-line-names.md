# 0659 — Colonists research lines named

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/structures/fusion_core.md > Research`
  - `factions/colonists/structures/exophysics_engine.md > Research`
  - `factions/colonists/structures/structural_analyzer.md > Research`
  - `factions/colonists/structures/README.md > Upgrade Layout`

## What changed and why
The user named the six Colonists level lines (3 levels each):
- Fusion Core: **Shield Generators** (shield regeneration), **Energy Weapons**.
- Exophysics Engine: **Antimatter Generators** (antimatter weapons: missiles and the Warden's torpedoes).
- Structural Analyzer: **Adaptive Suits** (infantry armour), **Adaptive Plating** (vehicle armour), **Adaptive Spaceframes** (flying armour).

## Implementation impact
Display names for the lines. Per-unit bonuses (Upgrades per level) and panels follow.

## Verification
- Research buttons and tooltips use these names, with the level number (e.g. "Adaptive Suits 2").
