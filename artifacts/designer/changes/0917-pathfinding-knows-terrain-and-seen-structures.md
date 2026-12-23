# 0917 — Pathfinding uses true terrain and structures as the player knows them

- **Date**: 2026-12-23T15:20:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Ground Collision` (What pathfinding knows)

## What changed and why
The user chose **option B**, following the remark that far blockades are rarely known until seen. A unit plans its path with:
- **terrain as it truly is**, since every player knows the map;
- **structures as its player knows them**:
  - own and allied structures as they are;
  - **enemy and neutral structures as last seen**: the remembered objects in core/vision.md.

Consequences:
- A structure never seen isn't avoided.
- A destroyed structure is still avoided until it's seen gone.
- **Nothing about the real state leaks through a route.**

An unseen blockade is met on arrival and handled by the ordinary rules: deviation, rejoin (0913/0915), stuck (0910) and full re-path. The newly seen structure then becomes part of what the unit knows.

The options not taken were A (the true map) and C (explored areas only, with unexplored terrain treated as open).

## Implementation impact
- The path search's obstacle map is per player: true terrain plus that player's own and allied structures, plus its remembered enemy and neutral structures.
- When a unit sees a structure that wasn't in its plan (or sees a remembered one gone), that's new knowledge. Designer reading: the ordinary rules handle it when it actually blocks; no pre-emptive re-path is required.
- Designer readings: mobile units are handled by collision and steering as now, not put into the path search beyond what is seen. "Allied" applies once teams exist.

## Verification
1. An enemy builds a wall across a pass in the fog. A unit ordered through the pass plans through it, discovers the wall on arrival, and re-paths.
2. A unit's route bends round a remembered enemy building that was secretly destroyed, until a unit sees the empty ground.
