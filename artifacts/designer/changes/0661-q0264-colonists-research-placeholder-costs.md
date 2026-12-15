# 0661 — Q0264: Colonists research placeholder costs

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: Q0264
- **Docs**:
  - `factions/colonists/structures/README.md > Tech Model > Upgrade Layout`
  - `factions/colonists/structures/fusion_core.md`, `exophysics_engine.md`, `structural_analyzer.md > Research` (pointer)

## What changed and why
Option 1, under the user's standing permission for placeholder numbers: until the numbers pass, Colonists research costs **Space Crystals only**, priced as the other factions': level lines L1 100 SC / 960 frames, L2 175 SC / 1200 frames, L3 250 SC / 1440 frames; one-offs 150 SC / 960 frames; queue 5. The refined-resource gating (0656) stays the design intent and comes with the numbers pass; no need to build refined-resource costs now.

## Implementation impact
As the Director's assumption. Data only to change later.

## Verification
- Queue Adaptive Suits 1 at a Structural Analyzer: 100 SC deducted, completes in 60 s.
