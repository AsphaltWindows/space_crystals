# 0858 — Light vehicle movement orderings

- **Date**: 2026-12-22T15:20:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Light vehicle relationships > Speed`

## What changed and why
The user set the movement orderings of the four light vehicles. ">" means more, ">>" much more, ">>>" far more. The Lancer is a HoverVehicle, so it has no reverse and no turning radius.

| | Ordering |
|---|---|
| Max forward speed | Assault Bike >> Lancer > Raptor = Seeker |
| Forward acceleration | Assault Bike >> Raptor > Seeker >> Lancer |
| Max reverse speed | Seeker > Raptor >> Assault Bike |
| Reverse acceleration | Assault Bike >> Raptor > Seeker |
| Braking | Assault Bike >> Raptor > Seeker >>> Lancer (floaty) |
| Turning radius (larger = wider) | Assault Bike >> Raptor > Seeker |

All are above 192 su/s top speed (0857).

## Implementation impact
None yet. Numbers follow. Note what the orderings change from today's placeholders:
- the Seeker's top speed rises to match the Raptor's;
- the Lancer becomes faster than the Raptor in a straight line, but slower to accelerate and to stop;
- the Bike's reverse becomes the slowest.

## Verification
To follow with the numbers.
