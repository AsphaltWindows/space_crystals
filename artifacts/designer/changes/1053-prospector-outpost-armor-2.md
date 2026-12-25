# 1053 — Prospector and Outpost: PointArmor 2 each

- **Date**: 2026-12-25T06:41:00Z
- **Answers**: —
- **Docs**:
  - `factions/gdo/units/prospector.md` (Placeholder stats: PointArmor)
  - `factions/gdo/structures/outpost.md` (Placeholder stats: PointArmor, FullArmor)

## What changed and why
The user: "give both 2 armor".
- The **Prospector keeps PointArmor 2**, now a user value, matching its "well armoured" lore.
- The **Outpost goes from PointArmor 1 to 2**, so the vehicle doesn't lose armour by deploying.

## Implementation impact
- **Outpost**: PointArmor 1 → **2**.
  - FullArmor is set by the area rule (`systems/units.md > FullArmor`): 2 × 7.15 per grid square × 9 squares ≈ **128.7**.
  - The doc's old "FullArmor 9" came from the superseded per-square rule. If the build still uses 9, it is out of date either way.
- **Prospector**: PointArmor 2, unchanged.
  - FullArmor by the area rule is about **10.7** at the 64 × 48 placeholder size. It will be recalculated when its size is set.
  - The doc's old "FullArmor 2" is dropped.
- The upgrades are unchanged: +1 PointArmor per level from Vehicle Plating and Reinforced Structures. All upgrade bonuses will be reviewed at the end of the pass.
- No change to looks.

## Verification
- **Single-target**: a single-target hit on an Outpost does 2 less damage than before (minimum damage 0.5 still applies).
- **AoE**: a blast on an Outpost subtracts about 128.7 × the fraction of the blast circle it covers.
- **Prospector**: it takes 2 less per single-target hit, as before.
