# 1146 — Drone: handling written per second; corner-first shape; cost kept

- **Date**: 2026-12-26T01:50:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/drone.md` (Look; Silhouette; UnitBaseAttributes[HoverVehicle]; BeaconCapacityCost)

## What changed and why
This finishes the Drone's numbers pass, after 1145.
- **Handling kept and written per second** (user: "this is fine"); no change in play:
  - TurnRate **720°/s**;
  - ForwardAcceleration **345.6 su/s²**;
  - OmniDirectionalAcceleration **115.2 su/s²**;
  - DragRatio **2.4 per second**;
  - top speed 192 su/s.
  These were per-frame values at 16 fps.
- **Corner first**: the user wants **a corner of the octahedron to be its nose**. Its 36 × 36 square Silhouette is turned **45° to its facing**. Designer reading: one of the four corners around its middle points forward.
  - Travelling straight it is about **51 su across and long** (the square's diagonal).
  - It still fits one-tile gaps.
- **Kept**: size 36 × 36, cost 50 Space Crystals, 10 s, BeaconCapacityCost 1.

## Implementation impact
- **Silhouette**: the Drone's collision square is rotated 45° relative to its facing, a diamond pointing forward. It still rotates with the facing.
- **Movement constants**: switch to the per-second values. Behaviour should be identical.
- **For the Art Director**: the Drone flies with one corner of its octahedron as its nose.

## Verification
- **Shape**: a Drone moving east has a corner leading east, and its selection and collision diamond is about 51 su tall.
- **Handling**: it still reaches about 90% of 192 su/s in about 1 s.
