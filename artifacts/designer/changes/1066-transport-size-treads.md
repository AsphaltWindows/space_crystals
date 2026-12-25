# 1066 — Subterranean Transport: 112 × 88, treads 24 su, spin about 246°/s

- **Date**: 2026-12-25T08:40:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/units/subterranean_transport.md` (Placeholder stats: Silhouette, FullArmor, treads and TrackWidth)
  - `factions/syndicate/tunnels.md > Look by tier` (Tier 2 path width: more than 88 su)

## What changed and why
The user set the Subterranean Transport to **112 × 88 su**, replacing the 72 × 48 placeholder, with **treads 24 su wide each** (its lore's "large treads"), flush with the sides.
- **TrackWidth** (between the tread centre lines) = 88 − 24 = **64 su**.
- **Spin under law F** (k 3, Limit 3; designer arithmetic): 3 × 2 × 192 ÷ 112 × (1 − 1.75 ÷ 3) ≈ 4.29 rad/s, so **about 246° per second** when stopped. That falls to about 123°/s at half speed and none at full speed.

That makes it the most agile treaded vehicle so far, thanks to its short length and its 192 top speed. For comparison, the Shield Battery spins at about 191°/s and the Laser Battery at about 143°/s.

## Implementation impact
- **Silhouette**: 72 × 48 → **112 × 88** (rectangle). It is too wide for one-tile gaps.
- **FullArmor** by the area rule: PointArmor 3 × 9856 ÷ 572.56 ≈ **51.6**. PointArmor itself is reviewed next in its pass.
- **TrackWidth**: 36 → **64 su**.
- **Still old**: acceleration, deceleration, reverse and underground speed, all per-frame values. They follow in the next entries.
- **Tunnels**: Tier 2+ Tunnel paths must now be **wider than 88 su** (was "more than 80"). The exact width is still TBD, decided once every vehicle's size is set; 96 or 112 remain the options and 80 is ruled out.
- **For the Art Director**: the Transport is short and wide (1.75 × 1.375 grid units), with big 24 su treads, a drill bit at the nose and a rear hatch.

## Verification
- The Transport's selection box and collision are 112 × 88.
- A stopped Transport turns 180° in place in about 0.7 s.
- It fits through a Tier 2 Tunnel path once that width is set above 88.
