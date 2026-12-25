# 1084 — Hand of Heaven: 128 × 80, treads 16 su, spin about 172°/s

- **Date**: 2026-12-25T12:05:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/hand_of_heaven.md` (Placeholder stats: Silhouette, FullArmor, treads and TrackWidth)

## What changed and why
The user set the Hand of Heaven to **128 × 80 su**, the Laser Battery's size (its look is laid out like the Laser Battery, 1080), with **treads 16 su wide each**, flush with the sides.
- **TrackWidth** = 80 − 16 = **64 su**.
- **Spin under law F** (k 3, Limit 3; designer arithmetic): 3 × 2 × 192 ÷ 128 × (1 − 2.0 ÷ 3) = 3.0 rad/s, so **about 172° per second** when stopped. That falls to about 86°/s at half speed and none at full speed.

It is faster than the Laser Battery (~143°/s) at the same size because of its 192 top speed. Since it aims by turning its hull (20° arc, 1081), a 90° swing onto a target takes about 0.5 s.

## Implementation impact
- **Silhouette**: 64 × 40 → **128 × 80** (rectangle). It is too wide for one-tile gaps.
- **FullArmor** by the area rule (PointArmor 2 × 10 240 ÷ 572.56) ≈ **35.8**. HP and armour are reviewed next.
- **TrackWidth**: 30 → **64 su**.
- **Still old**: acceleration, deceleration and reverse speed.
- **For the Art Director**: the proportions are 128 long × 80 wide (2 × 1.25 grid units), with 16 su treads.

## Verification
- The Hand of Heaven's selection box and collision are 128 × 80.
- From rest it turns 180° in place in about 1.05 s.
