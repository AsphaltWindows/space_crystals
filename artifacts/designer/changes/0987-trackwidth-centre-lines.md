# 0987 — TrackWidth is measured between the treads' centre lines

- **Date**: 2026-12-24T07:20:00Z
- **Answers**: —
- **Docs**: `systems/units.md > SpeedTurnRadiusMovement` (TrackWidth, Placeholder TrackWidth), `factions/gdo/units/artillery_rig.md > Placeholder stats`

## What changed and why
The user pointed out that wider treads put their centres closer together. **TrackWidth is now defined as the distance between the two treads' centre lines.** On the same hull, wider treads give a smaller TrackWidth and a faster spin.

The placeholder of ¾ of the width corresponds to treads about a quarter of the width each, flush with the sides. The Artillery Rig's 90 su means treads about 30 su wide at the edges of its 120 su body.

## Implementation impact
None; it is a definition. If the art gives a vehicle different tread widths, its TrackWidth should follow the centre lines.

## Verification
None.
