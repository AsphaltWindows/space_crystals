# Q0329 — A wide vehicle rejoining its route past a corner

- **Date**: 2026-12-23T13:34:00Z
- **Blocking**: no. Proceeding on option B for vehicles only.
- **Docs**: `systems/controls/command_behaviors.md > MovingToLocation` (Small vs large deviations: the rejoin, "Nothing solid between"); `systems/units.md > Collision Response (Un-sticking)`

## Question
When a vehicle is pushed off its route next to a building's corner, should its rejoin check its whole body for a clear way, or only the line from its centre as written?

## Context
A unit pushed 8 su to 1 grid unit off its route rejoins it at a point 2 grid units further along, provided nothing solid lies between. The design checks that on the **line from the unit's centre**, so that a unit grazing a wall in a crowd keeps its route.

For a vehicle 52 to 60 su wide, the centre's line often clears a corner its body can't. In the tests:
- A Lancer turning into a one-tile gap is sent along a rejoin leg that cuts the corner of the building beside it. Pressed against the corner, it slides at a fraction of its creep and is still stuck there when its time is up.
- A Raptor and a Seeker do the same. Each re-path sends them back to the corner.
- A vehicle rounding a cliff corner is sent along a leg into the cliff. It creeps 0.017 su a tick for about 30 s. That slow creep counts as getting closer to its target, so the stuck rule never fires and it never re-plans.

Walkers don't show the problem. They are narrow, and they turn on the spot.

## Options
- **A. As written**: the centre's line for every unit. Wide vehicles grind against corners after being pushed.
- **B. A vehicle checks its whole body** along the rejoin leg (and its turn, where it turns). A leg its body can't drive counts as something solid between, so the vehicle re-paths in full, and the path planned by its width takes it round. Walkers keep the centre's line. This is consistent with each locomotion type having its own pathing algorithm, but it is a new rule for vehicles. **The assumption being built.**
- **C. No rejoin while pressed**: a unit that terrain or a structure is pressing on re-paths in full instead of rejoining, whatever its size.
