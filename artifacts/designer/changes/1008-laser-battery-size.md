# 1008 — Laser Battery size: 128 × 80

- **Date**: 2026-12-24T17:35:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/laser_battery.md > Placeholder stats` (Silhouette, FullArmor), `factions/syndicate/tunnels.md > Look by tier` (Path widths)

## What changed and why
The user set the Laser Battery's Silhouette to **128 × 80 su** (was 64 × 44).
- The designer reads it as a rectangle. Its area is ×17.9 a light infantry unit, so with its placeholder PointArmor 3, FullArmor is about 53.7.
- At **80 su wide, it doesn't fit one-tile gaps.** It needs the wider Tier 2 Tunnel paths, so **their width must exceed 80 su**. The 80 option is out; the width is still TBD, with 96 and 112 left.
- Turning, designer arithmetic, with track width at ¾ of the width (60 su) at 160 su/s:
  - about 306° per second under today's law;
  - about 124° per second under the F formula being considered.

## Implementation impact
- New silhouette; the FullArmor follows.
- The Tier 2 Tunnel path placeholder of 96 su (1002) still admits it.

## Verification
- A Laser Battery can't pass a one-tile gap.
- It leaves a Tier 2 Tunnel.
