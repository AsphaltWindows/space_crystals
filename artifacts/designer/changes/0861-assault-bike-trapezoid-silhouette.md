# 0861 — Assault Bike Silhouette: an isosceles trapezoid, narrow end forward

- **Date**: 2026-12-22T16:50:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/assault_bike.md` (placeholder stats: Silhouette)

## What changed and why
The user gave the Assault Bike a new shape: an **isosceles trapezoid** with the **narrow end forward**, **24 su wide at the front, 36 su wide at the rear, 72 su long**. It was a 56 × 32 rectangle.

Designer arithmetic:
- Area 2160 su², ×3.77 a light infantry unit. So its FullArmor is 3.77 × PointArmor (0860).
- A centred Rocketman missile catches about 57 of 100. A centred grenade catches about 22 of 75.

**Designer reading:** the unit's centre, used for range, rotation and turning, is the middle of its 72 × 36 bounding box, as for other vehicles. The true centroid is 2.4 su further back.

## Implementation impact
- New Silhouette mask: a trapezoid, not a rectangle.
- Collision, crowding and blast overlap use it.
- It's longer than before (72 vs 56 su), so turning sweeps a larger arc.

## Verification
- In the debug view, the Bike's collision outline is a wedge-like trapezoid pointing in its direction of travel.
- It fits through gaps wider than 36 su.
