# 1107 — Transport's lowered ramp may overhang while it unloads (replaces 1106)

- **Date**: 2026-12-25T17:15:00Z
- **Answers**: A0010
- **Docs**:
  - `factions/syndicate/units/subterranean_transport.md > Look` (rear door sub-bullet, rewritten)
  - `core/art_direction.md > Drawn Size` (new exemption bullet)

## What changed and why
**This replaces 1106.** The user reconsidered A0010 ("units have to go up the ramp anyways") and chose **option a**, the Art Director's recommendation.
- While the Transport loads or unloads, its **lowered rear ramp** lies from the hinge at the bottom of its rear face to the ground behind it, about **23 su** past the Silhouette.
- It is drawn **under** the units walking over it and **collides with nothing**: an exemption from the 8 su overhang, like the raised barrels'.
- Closed, the ramp is the rear face, within the Silhouette.

## Implementation impact
- **Art Director**: the approved ramp and concept stand. 1106's steep stairs are void.
- **Director**:
  - the render canvas must fit the lowered ramp, which was cut by about 15 px at facings 0 and 24 in round 2's test;
  - the ramp is drawn below units on it, in the drawing order;
  - no gameplay change: the Silhouette and the rear hatch rules (1063) are unchanged.

## Verification
- While a Transport unloads, its ramp lies on the ground behind it, uncut at every facing.
- Infantry walk down it, drawn on top of it.
- Nothing collides with the ramp.
