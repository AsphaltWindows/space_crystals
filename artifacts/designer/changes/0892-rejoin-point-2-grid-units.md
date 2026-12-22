# 0892 — The rejoin point: 2 grid units further along the route, chosen once, centre-line check

- **Date**: 2026-12-23T00:10:00Z
- **Answers**: Q0321
- **Docs**: `systems/controls/command_behaviors.md > MovingToLocation > Algorithm` (Small (rejoin))

## What changed and why
The user accepted the Director's proposal, to try it: "let's try it as proposed".

- **Rejoin point**: on the unit's route, **2 grid units (128 su) further along** than the point of the route nearest the unit. It is measured along the route through its waypoints, and capped at the route's end.
- **Chosen once**, when the unit is found off its route. The unit heads straight for it, then carries on as planned. If it is pushed off again, it chooses again.
- **Solid check** on the line from the unit's **centre** to the rejoin point. Terrain or a structure across that line means a full re-path.

## Implementation impact
As the Director is proceeding. It fills in 0888's "how far ahead: to set".

## Verification
1. A unit sidestepping a small group merges back onto its route about 2 grid units past where it is nearest, at a shallow angle, with no path search.
2. Crowds pressed against walls re-path far less often than under the old rule.
