# 1108 — Demolisher: 128 × 80

- **Date**: 2026-12-25T17:35:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/demolisher.md` (Placeholder stats: Silhouette, FullArmor)

## What changed and why
The user set the Demolisher to the **Laser Battery's size, 128 × 80 su**, replacing the 80 × 56 placeholder. The 80 × 56 placeholder was smaller than every light vehicle but the Assault Bike. The Demolisher is a siege vehicle built around a long beam tube (1103). "Relatively compact" was the Shield Battery's trait.

## Implementation impact
- **Silhouette**: 80 × 56 → **128 × 80** (rectangle). It is too wide for one-tile gaps.
- **FullArmor** by the area rule at the still-provisional PointArmor 3: about **53.7**.
- **Treads, TrackWidth and spin**: still to set, next.
- **Range constraint affected**: since it aims nose-first (0°, 1104), Rocketmen in a Bunker reach its nose, 64 su ahead of its centre. That equals the Bunker's own 64 su half-width, so head-on the "8 against 8 is still a win" band of 1105 shrinks to **about 0**. The designer is raising this with the user (with Q0346), and the Range constraint paragraph will be updated then.
- **For the Art Director**: the Demolisher is 128 long × 80 wide (2 × 1.25 grid units).

## Verification
- The Demolisher's selection box and collision are 128 × 80.
