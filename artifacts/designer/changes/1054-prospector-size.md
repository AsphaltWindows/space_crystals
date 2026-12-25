# 1054 — Prospector: 160 × 104

- **Date**: 2026-12-25T06:50:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/prospector.md` (Placeholder stats: Silhouette, FullArmor)

## What changed and why
The user set the Prospector's Silhouette to **160 × 104 su**, replacing the 64 × 48 placeholder. For comparison:
- it is chunkier than the Laser Battery (128 × 80), in keeping with its lore (packed with electronics, well armoured);
- it is a little narrower than the Bastion (160 × 108);
- it fits inside the 192 × 192 Outpost it deploys into.

## Implementation impact
- **Silhouette**: 64 × 48 → **160 × 104** (rectangle).
  - It is now too wide for one-tile gaps, so its path is planned on tiles wide enough for it.
  - Deploying, it still becomes a 3 × 3 Outpost in place.
- **FullArmor** by the area rule (PointArmor 2 × 16 640 ÷ 572.56) ≈ **58.1**.
- **Still old**: TrackWidth (36 su), acceleration, deceleration and reverse speed, all still per-frame values. They follow in the next entries, once its tread width is set.
- **For the Art Director**: the Prospector's proportions are now 160 long × 104 wide (about 2.5 × 1.6 grid units).

## Verification
- The Prospector's selection box and collision are 160 × 104, about the Bastion's size.
- It can't pass between two buildings one tile apart.
- Deploying, the Outpost appears on a 3 × 3 square that covers where the vehicle stood.
