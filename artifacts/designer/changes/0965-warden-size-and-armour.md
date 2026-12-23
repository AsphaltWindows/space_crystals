# 0965 — Warden: 112 × 80, no armour

- **Date**: 2026-12-24T03:50:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/warden.md > Placeholder stats`, `systems/units.md > Non-treaded vehicle relationships`

## What changed and why
The user set:
- **Silhouette 112 × 80 su** (was 64 × 48), the largest vehicle set so far.
- **PointArmor 0, FullArmor 0** (was 1).

Notes:
- **At 80 su wide it doesn't fit one-tile (64 su) gaps**, which the user confirmed is intended. It needs two tiles. The one-tile rule (Q0324) covers the light vehicles only, so this is allowed, but its paths will avoid one-tile gaps.
- **Shape to confirm.** A rectangle would be ×15.65 a light infantry unit; a near-ellipse like the Lancer's about ×12.3. The designer is asking the user. FullArmor is 0 either way, so the shape only matters for collision and blasts.

## Implementation impact
- New silhouette and armour.
- Path planning must route the Warden around one-tile gaps.

## Verification
- A Warden ordered through a one-tile gap between two buildings goes round instead.
- It takes full damage, with no armour reduction.
