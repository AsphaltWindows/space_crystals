# 0887 — A pathing algorithm per locomotion type; extra waypoints through vehicle turns

- **Date**: 2026-12-22T23:10:00Z
- **Answers**: Q0320 (the vehicle-turn half; lane shifts still open)
- **Docs**: `systems/controls/command_behaviors.md > MovingToLocation > Algorithm` (deviation rules: Each locomotion type has its own pathing algorithm)

## What changed and why
Q0320 noted that the deviation rule (more than 1 grid unit off the leg means a full re-path) makes vehicles re-path at sharp corners. The cause is that a vehicle drives an arc where its plan has a straight-leg corner.

The user decided:
- **Each locomotion type has its own pathing algorithm**: walkers, wheeled, tracked, and DragMovement units. All DragMovement units share one algorithm (0886).
- **Vehicles get extra waypoints through their turns.** Where a vehicle's path turns, waypoints are placed along the turn to guide it through. Its legs then follow the arc it actually drives, so its own turning doesn't take it off route.

The deviation rule stays as written (measured square to the leg, 8 su tolerance, rejoin up to 1 grid unit, full re-path beyond) and applies to every unit. Only movement the unit didn't plan takes it off course.

Designer reading: the turn waypoints are spaced closely enough that a vehicle driving its planned turn stays within the 8 su tolerance. The spacing is the Director's choice.

## Implementation impact
- Vehicle planners emit dense waypoints along every turn they plan.
- A vehicle following its own turn should never trigger a rejoin or re-path. This replaces option B's "re-paths at every sharp corner".
- **Still open from Q0320: lane shifts** (a unit stepping aside into a clear lane to pass others). Proceed as now until answered.

## Verification
1. A Bike driving a right-angle corner on open ground follows its arc with no re-path.
2. A Bike bumped more than 1 grid unit off its route by a collision re-paths.
