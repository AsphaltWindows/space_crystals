# 0849 — Re-planning thresholds: 8 su tolerance, full re-path beyond 1 grid unit

- **Date**: 2026-12-22T12:20:00Z
- **Answers**: Q0315
- **Docs**: `systems/controls/command_behaviors.md > MovingToLocation > Algorithm` (step 4, Small vs large deviations)

## What changed and why
The user accepted the Director's proposal **with the small/large boundary at 1 grid unit instead of 2**. A unit 1 grid unit off course needs a full re-plan.

- **Deviation** is the distance from the route, measured square to the current leg. Being held back on the line doesn't count.
- **Up to 8 su**: ignored.
- **Over 8 su, up to 1 grid unit (64 su), with a clear line to the next waypoint**: the unit rejoins by heading for that waypoint, with no new path.
- **Over 1 grid unit, or terrain or a structure between the unit and its next waypoint**: a new path at once, without waiting for the stuck clock.

## Implementation impact
Use the proposal with 64 su in place of 128 su. Crowd shoves of about a body length (27–41 su) still only rejoin. Larger shoves re-path.

## Verification
1. A Peacekeeper jostled about 20 su sideways in a crowd heads for its next waypoint without re-pathing.
2. One carried 70 su off its route computes a new path at once.
3. One pushed slightly behind the end of a wall re-paths at once.
