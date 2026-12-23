# 0926 — Shadebringer size and toughness

- **Date**: 2026-12-23T20:50:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/shadebringer.md > Placeholder stats`, `systems/units.md > Non-treaded vehicle relationships`

## What changed and why
The user set the Shadebringer's size and toughness:
- **Silhouette 104 × 60 su** (was 56 × 40). It's longer than the Raptor (96 × 52) and as wide as the Seeker and Lancer, to suit the new look: six wheels and two large canisters on top. The designer reads it as a rectangle, and it still fits one-tile gaps with 2 su a side.
- **MaxHP 150** (was 160), **PointArmor 1** (was 2).
- **FullArmor about 10.9** by the area rule (area ×10.90 a light infantry unit).

This makes it tougher than any light vehicle (the Raptor has 130 HP), though it has no weapon.

## Implementation impact
New silhouette, HP and armour values. The larger body is an easier target for blasts.

## Verification
- A Shadebringer drives through a one-tile gap between two buildings.
- It shows 150 HP.
- It takes damage after armour as the area rule gives for PointArmor 1 at ×10.9.
