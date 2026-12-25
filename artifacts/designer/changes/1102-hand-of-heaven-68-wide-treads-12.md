# 1102 — Hand of Heaven: 128 × 68, treads 12 su, spin about 123°/s

- **Date**: 2026-12-25T15:45:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/hand_of_heaven.md` (Placeholder stats: Silhouette; treads and TrackWidth; Turret note)

## What changed and why
**This replaces 1084's width and treads.** The user narrowed the Hand of Heaven from 128 × 80 to **128 × 68 su**. With the 16 su treads its spin would have fallen to about 93°/s, so the user chose **12 su treads**, the Shield Battery's and the thinnest in the game.
- **TrackWidth** = 68 − 12 = **56 su**.
- **Spin under law F** (k 3, Limit 3; designer arithmetic): 3 × 2 × 192 ÷ 128 × (1 − (128 ÷ 56) ÷ 3) ≈ 2.14 rad/s, so **about 123° per second** when stopped (was about 172°/s). That falls to about 61°/s at half speed and none at full speed.

Since it aims with its hull, a 90° swing onto a target now takes about 0.7 s, up from about 0.5 s.

## Implementation impact
- **Silhouette**: 128 × 80 → **128 × 68**. It is still too wide for one-tile gaps.
- **TrackWidth**: 64 → **56 su**.
- **FullArmor**: unchanged at 0, since PointArmor is 0.
- **Turret**: 180°/s, still faster than the hull.
- **For the Art Director**: it is now 128 long × 68 wide (2 × 1.06 grid units), with 12 su treads. It is slimmer than the Laser Battery.

## Verification
- The selection box and collision are 128 × 68.
- From rest it turns 180° in place in about 1.5 s.
