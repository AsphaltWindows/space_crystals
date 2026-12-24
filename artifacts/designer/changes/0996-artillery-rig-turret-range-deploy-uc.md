# 0996 — Artillery Rig: turret 135°/s, range kept, deploy kept, Unit Control 6

- **Date**: 2026-12-24T09:10:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/artillery_rig.md > Placeholder stats`

## What changed and why
The user set:
- **Turret TurnRate 135° per second** ("should be faster"; was 48° per second);
- **Range 12, MinRange 3**, kept;
- **Deploy 3 s, Undeploy 3 s**, kept;
- **UnitControlCost 6** (was 3).

This completes the Artillery Rig's numbers pass.

## Implementation impact
New turret rate and Unit Control.

## Verification
- A deployed Rig's turret turns a full circle in about 2.7 s.
- A Rig uses 6 Unit Control.
