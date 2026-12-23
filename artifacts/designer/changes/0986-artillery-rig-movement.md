# 0986 — Artillery Rig movement

- **Date**: 2026-12-24T07:10:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/artillery_rig.md > Placeholder stats` (SpeedTurnRadiusMovement)

## What changed and why
The user accepted the designer's proposals for the rest of the Rig's movement:

| | Value | Old (16 fps, converted) |
|---|---|---|
| MaxSpeed | 128 su/s (0981) | 64 |
| ReverseMaxSpeed | 128 su/s (0985) | 32 |
| Acceleration | about 85.3 su/s² (top speed in 1.5 s) | about 102 |
| Deceleration | 256 su/s² (stops in 0.5 s) | 256 |
| TrackWidth | 90 su (¾ of its width) | 36 |

By the turning law, it spins at about **163° per second** when stopped, turns on a 45 su radius at half speed, and can't turn at full speed.

TrackWidth is the distance between the two treads, not how thick they are. The pathfinding approach for tracked vehicles is still awaiting the Director's view (0984).

## Implementation impact
New movement values.

## Verification
- From a standstill, an Artillery Rig reaches 128 su/s in about 1.5 s and stops in about 0.5 s.
- Stopped, it turns around in about 1.1 s.
