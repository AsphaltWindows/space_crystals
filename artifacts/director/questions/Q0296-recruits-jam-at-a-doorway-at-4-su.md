# Q0296 — With a 4 su reach, two Recruits at an entrance block each other and give up

- **Date**: 2026-12-17T04:10:00Z
- **Blocking**: no. Proceeding on the design as written: a Recruit enters only with its edge within 4 su of the doorway. The tests that show the jam wait for this answer; the rest of the work goes on.
- **Docs**: `core/entities.md > Entrance and exit (production and research buildings)`; `factions/cults/units/recruit.md > Gathering` (Reach); `systems/controls/command_behaviors.md > MovingToObject` (Blocked near the target; Failure); `systems/units.md > UnitCollision > Ground Collision` (Who yields)

## Question
When several Recruits are sent into a building, two of them can reach the wall on either side of the doorway, shoulder to shoulder. Neither is then within 4 su of it, so neither can go in, and both give up. Is that acceptable, or should Recruits get through a doorway in a crowd?

## Context
A building's entrance is a doorway at one point, the middle of its entrance side. Units go in there one at a time. Since the reach change, a Recruit goes in only when its edge is within 4 su of that point. A Recruit is a 27 su circle, so its centre must be within 17.5 su of the point. Standing against the wall, that leaves it a window of **11.1 su either side** of the doorway. At the shared 8 su it was 16.7 su either side.

Two Recruits that come to the wall from opposite sides stop touching each other, with the doorway between them. Each centre is then 13.5 su from the point: outside the 4 su window but inside the old 8 su one. Neither can go in. Both have orders, so neither yields (Who yields). Each is stuck near its target, so its Enter ends (Blocked near the target, then Failure). The two then stand idle by the door and stop the Recruits behind them.

Measured in the build:
- **10 Recruits ordered into a Shrine from all sides**: 7 get in; the rest stand by the door for 2000 frames, three of them idle 30 to 62 su out.
- **Recruits ejected from one building and ordered into another**: 5 give up by frame 129.
- **A Shrine's second fill**: stuck at 4 of 8 for 3000 frames. The first fill takes 101.

At 8 su these all complete.

## Options
- **A. Entering keeps the shared 8 su.** The Recruit's 4 su covers gathering, its attack, building and repair; entering a building, as for every other unit, is at 8 su. Two Recruits shoulder to shoulder at the door are then both in reach, and one goes in after the other. Implementation: small.
- **B. Units queue at a doorway.** A unit bound for an entrance that is in use waits a body length back and doesn't give up; the one nearer the doorway goes first. Keeps 4 su. Implementation: a new movement behaviour, larger. It would apply to every unit and building.
- **C. The doorway is a span, not a point.** A unit goes in once its edge is within its reach of an opening, for example the middle 32 su of the entrance side. Keeps 4 su. Implementation: moderate.
- **D. Accept it**, as gathering's Crowding does: a crowd at a door can jam, and the player sends Recruits in smaller groups.
