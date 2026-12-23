# 0939 — Twister size and toughness

- **Date**: 2026-12-23T23:30:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/twister.md > Placeholder stats`, `systems/units.md > Non-treaded vehicle relationships`

## What changed and why
The user set:
- **Silhouette 104 × 60 su**, the same as the Shadebringer, for the APC-like body (was 52 × 36). The designer reads it as a rectangle. It fits one-tile gaps with 2 su a side, and its area is ×10.90 a light infantry unit.
- **MaxHP 175** (was 140), **PointArmor 1** (was 2).
- **FullArmor about 10.9** by the area rule.

That makes it the toughest of the light and non-treaded vehicles so far (Shadebringer 150, Raptor 125).

## Implementation impact
New silhouette, HP and armour values. The larger body makes it an easier target for blasts.

## Verification
- A Twister shows 175 HP and passes through a one-tile gap.
