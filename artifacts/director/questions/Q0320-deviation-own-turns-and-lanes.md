# Q0320 — Re-planning on deviation: do a vehicle's own turns, and a unit's lane shifts, count as straying?

- **Date**: 2026-12-22T15:14:00Z
- **Blocking**: no. Proceeding on option B, the rule as written: the distance from the leg counts, whatever moved the unit.
- **Docs**: `systems/controls/command_behaviors.md > MovingToLocation > Algorithm` (step 4, Small vs large deviations);
  `systems/units.md > UnitCollision > Ground Collision` (Moving units steer around blockers themselves);
  `systems/units.md > StrideMovement > Rules` (Turning only between strides, Planning)

## Question
The deviation is the unit's distance from its route, measured square to the leg it is on. Beyond 1 grid unit the unit
computes a new path at once. Two kinds of movement take a unit off its leg without anything pushing it:

1. **A vehicle's own turn at a corner.** A vehicle that turns on a circle swings wide of its next leg as it turns onto
   it. At a right-angle corner the swing is about its turning radius; on a U-turn it is twice that. The Assault Bike's
   radius is 128 su (2 grid units). The Raptor, Twister and Shadebringer have 80 su; the Seeker and Prayer Mobile have
   64 su. Tracked vehicles' radius grows with their speed.
2. **A unit's lane shift.** A moving unit shifts to a clear lane to pass units ahead, both oncoming ones and idle groups
   that make way. Passing a wide idle group can take it more than 1 grid unit to the side.

Do these count as straying from the route, or only movement the unit didn't choose (pushes, slides along walls,
stepping aside for a friendly unit)?

## Context
The measure square to the leg was my proposal in Q0315, written for walkers. With turning only between strides, a
walker's strides are dead straight, so only collisions move it off its line (the Why of Turning only between strides).
0842 applies the rule to every planned movement, and vehicles don't walk straight legs. The Algorithm's own model is
the unit's distance from its ExpectedPosition, where its plan puts it, which for a vehicle would include its turns.

## Options
- **A. Only movement the unit didn't choose counts.** A vehicle's turn and a lane shift are part of its plan, so no
  re-path comes from them. Implementation: the sim tracks which part of the unit's movement its own steering chose.
  This is more work, and a little more each frame.
- **B. The distance from the leg counts, whatever moved it** (as written; proceeding on this). A Bike re-paths at any
  corner sharper than about 60°, and the 80 su vehicles at about 80° or more. Every vehicle re-paths on a U-turn, and
  so does a unit whose lane takes it more than 1 grid unit aside. The new path starts where the unit is and it drives
  on without a pause, so this mostly costs path searches. Now and then the new path takes another way round an
  obstacle.
- **C. The rule for walkers only.** Units that turn on a circle, and DragMovement units, keep the stuck clock
  (`MovingToLocation > Failure`). They re-path only when stuck, as now.
