# 0967 — Warden drag: 4 per second

- **Date**: 2026-12-24T04:10:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/warden.md > Placeholder stats` (UnitBaseAttributes[HoverVehicle])

## What changed and why
The user accepted **DragRatio 4 per second**, the designer's proposal. With thrust of 640 (512 forward, 128 omnidirectional), it:
- levels off at 160 su/s, reaching 95% of it in about 0.75 s;
- on Stop or Hold Position, brakes from 160 su/s in about 0.45 s over about 26 su, without turning.

The Warden's movement is now complete.

## Implementation impact
DragRatio 4 per second for the Warden.

## Verification
- A Warden at top speed ordered to Stop halts in about half a second, keeping its facing.
