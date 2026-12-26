# 1159 — Skyhauler boarding: it lands on top of a Prospector or Rig; others drive or walk into its cargo bay

- **Date**: 2026-12-26T05:40:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/skyhauler.md > Unit Transport` (new bullet "How each passenger boards")

## What changed and why
The user set how passengers board, to match the cargo look of 1158.

**A Prospector or an Artillery Rig** is taken aboard by the Skyhauler **landing on top of it**:
- **Load** (Skyhauler selected, right-click the vehicle): it flies to the vehicle and lands on it. A Landing carrier normally lands beside the unit. The ground under the vehicle counts as its landing spot.
- **Enter** (vehicle selected, right-click the Skyhauler; user chose option B, with an addition):
  - the Skyhauler **moves to a spot with room for the vehicle underneath**, and **holds there in the air**;
  - the vehicle **drives beneath it**;
  - it then **lands on top** of the vehicle.
  - Designer reading: "room" means ground the vehicle can drive on, free of buildings and other units, as large as the vehicle's footprint. The Skyhauler takes the nearest such spot, staying put if its own spot qualifies.
  - As with any Enter, the Skyhauler's orders are interrupted.

**Everyone else** (infantry, Raptors, Twisters) **walks or drives into the cargo bay** while it is landed, the Landing carrier's normal loading.

Designer readings:
- **Unloading**: Unload All sets a slung vehicle down beneath the Skyhauler where it lands, and the others come out of the bay around it. It lands only where the slung vehicle's footprint has room, or at the nearest such spot.
- **Landing with a vehicle already slung** (to load more, e.g. a Raptor after a Prospector): it rests on the ground with the vehicle still held beneath it, and the newcomer drives into the bay.

## Implementation impact
- **Two Landing-carrier exceptions, for slung vehicles only**:
  - **Load** lands *on* the vehicle, not beside it.
  - **Enter** sends the carrier to a spot with room, where it hovers, and lands only once the vehicle is beneath it. Normally Enter lands it where it is at once.
- **Unload All** with a slung vehicle needs a landing spot with room for that vehicle.
- **For the Art Director**: a landed Skyhauler may sit on top of a Prospector or Rig. The cargo bay needs an entrance for infantry and vehicles; its look (ramp or doors) is still open with the user.

## Verification
- **Load**: select a Skyhauler and right-click a Prospector. It flies over, lands on top, and lifts off with the Prospector hanging beneath.
- **Enter**:
  1. Hover a Skyhauler over a cliff or a building.
  2. Select a Prospector and right-click the Skyhauler.
  3. The Skyhauler moves to open ground and hovers. The Prospector drives under it, and it lands on top.
- **Cargo bay**: infantry and Raptors given Enter walk or drive into the landed Skyhauler.
- **Unload**: Unload All with a Prospector aboard sets it down under the Skyhauler on a spot big enough for it.
