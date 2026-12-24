# 1027 — Bastion movement: 1.5 s to top speed, 0.5 s stop, reverse 160

- **Date**: 2026-12-24T21:00:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/bastion.md > Placeholder stats` (SpeedTurnRadiusMovement)

## What changed and why
The user accepted the designer's proposals:

| | Value | Was (16 fps) |
|---|---|---|
| Acceleration | about 106.7 su/s² (top speed in 1.5 s, heavy like the Rig) | 0.3 su/frame² |
| Deceleration | 320 su/s² (stops in 0.5 s) | 1 su/frame² |
| ReverseMaxSpeed | 160 su/s (the treaded default) | 1.75 su/frame |

This completes the Bastion's movement.

## Implementation impact
New acceleration, deceleration and reverse.

## Verification
- A Bastion reaches 160 su/s in about 1.5 s and stops in about 0.5 s.
- It reverses at up to 160 su/s.
