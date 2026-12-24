# 1013 — Laser Battery: top speed in 1.0 s, stops in 0.5 s

- **Date**: 2026-12-24T18:20:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/laser_battery.md > Placeholder stats`

## What changed and why
The user accepted the designer's proposals:
- **Acceleration 160 su/s²**: top speed in 1.0 s, lighter than the Rig's 1.5 s;
- **Deceleration 320 su/s²**: stops in 0.5 s.

The old values were 0.4 and 1 su/frame² at 16 fps. This completes the Laser Battery's movement.

## Implementation impact
New acceleration and deceleration.

## Verification
- From a standstill, a Laser Battery reaches 160 su/s in about 1 s and stops in about 0.5 s.
