# 1038 — Shield Battery movement: 1.0 s to top speed, 0.5 s stop, reverse 160

- **Date**: 2026-12-24T22:55:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/shield_battery.md > Placeholder stats` (SpeedTurnRadiusMovement)

## What changed and why
The user accepted the designer's proposals:

| | Value | Was (16 fps) |
|---|---|---|
| Acceleration | 160 su/s² (top speed in 1.0 s) | 0.3 su/frame² |
| Deceleration | 320 su/s² (stops in 0.5 s) | 1 su/frame² |
| ReverseMaxSpeed | 160 su/s (the treaded default) | 2 su/frame |

## Implementation impact
New acceleration, deceleration and reverse.

## Verification
- A Shield Battery reaches 160 su/s in about 1 s, stops in about 0.5 s, and reverses at up to 160.
