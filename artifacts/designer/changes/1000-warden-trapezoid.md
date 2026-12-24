# 1000 — Warden silhouette: a trapezoid, 68 su at the front, 84 at the back

- **Date**: 2026-12-24T10:10:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/warden.md > Look` (Body), `> Placeholder stats` (Silhouette); `systems/units.md > Non-treaded vehicle relationships` (Warden line)

## What changed and why
The user made the Warden **trapezoidal**: **68 su wide at the front and 84 su at the back** (was a 112 × 80 rectangle with rounded corners).
- Designer reading: the length stays **112 su** and the corners stay rounded; the corner radius is the Director's call.
- The area is about 8,512 su² (×14.9 a light infantry unit). With PointArmor 0, its FullArmor stays 0.
- At 84 su at its widest, it still doesn't fit one-tile gaps, which is intended.

The look changes to match: a trapezoidal, flat hover platform, narrower at the front.

## Implementation impact
- A new collision mask, an isosceles trapezoid with its narrow end forward.
- Pathing still needs two-tile gaps.
- The Art Director's model should taper towards the front.

## Verification
- A Warden's collision outline is narrower at the nose than at the tail.
- It can't pass a one-tile gap.
