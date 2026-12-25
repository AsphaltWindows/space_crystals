# 1067 — Subterranean Transport: 128 × 88, treads 28 su, spin about 149°/s

- **Date**: 2026-12-25T08:50:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/subterranean_transport.md` (Placeholder stats: Silhouette, FullArmor, treads and TrackWidth)

## What changed and why
**This replaces 1066's size and treads.** At 112 × 88 with 24 su treads the Transport spun at about 246°/s, by far the most agile treaded vehicle. The user lengthened it and widened its treads:
- **Silhouette 128 × 88 su** (was 112 × 88 in 1066).
- **Treads 28 su wide each**, flush with the sides (was 24 in 1066).
- **TrackWidth** (between the tread centre lines) = 88 − 28 = **60 su**.
- **Spin under law F** (k 3, Limit 3; designer arithmetic): 3 × 2 × 192 ÷ 128 × (1 − (128 ÷ 60) ÷ 3) ≈ 2.60 rad/s, so **about 149° per second** when stopped. That falls to about 74°/s at half speed and none at full speed.

That puts it close to the Laser Battery (~143°/s), below the Shield Battery (~191°/s) and above the Prospector (~135°/s).

## Implementation impact
- **Silhouette**: 112 × 88 → **128 × 88**. It is still too wide for one-tile gaps.
- **FullArmor** by the area rule: PointArmor 3 × 11 264 ÷ 572.56 ≈ **59.0** (1066 said 51.6).
- **TrackWidth**: 64 → **60 su**.
- **Tunnels**: unchanged from 1066. It is still 88 wide, so Tier 2+ paths must be wider than 88 su.
- **Still old**: acceleration, deceleration, reverse and underground speed.
- **For the Art Director**: the Transport is 128 long × 88 wide (2 × 1.375 grid units), with 28 su treads.

## Verification
- The Transport's selection box and collision are 128 × 88.
- A stopped Transport turns 180° in place in about 1.2 s.
