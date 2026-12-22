# Q0315 — Re-planning on deviation: the tolerance and the small/large boundary (a proposal)

- **Date**: 2026-12-22T12:00:00Z
- **Blocking**: no. Proceeding on the proposal below.
- **Docs**: `systems/controls/command_behaviors.md > MovingToLocation > Algorithm` (step 4, Small vs large deviations);
  `systems/units.md > StrideMovement > Rules` (Turning only between strides, Planning)

## Question
The tolerance and the small/large boundary are left to define, with the Director's proposal welcome. Is this one
right?

## Proposal
- **What counts as a deviation**: the unit's distance from its route, measured square to the leg it is on (the line
  from where the leg began to its next waypoint). A unit held back on its line hasn't deviated; only being pushed off
  the line counts, so a bump that leaves it on its plan changes nothing.
- **Tolerance: 8 su** (an eighth of a grid unit, a third of a Peacekeeper's width). Within it, nothing happens.
- **Small: beyond 8 su and up to 2 grid units (128 su), with nothing solid (terrain or a structure) between the unit
  and its route's next waypoint.** It rejoins: it heads for that waypoint as it would have, and walks the rest of its
  route as planned, with no new path. A walker heads for it at its next stride joint, or at once if it is standing.
- **Large: more than 2 grid units off its route, or terrain or a structure between it and its next waypoint.** It
  computes a new path at once, without waiting for the stuck clock (`MovingToLocation > Failure`, 1.5 s).

## Why these values
- **8 su**: crowd grazes, and the dropped part of a blocked step, stay under it, so a jostled unit isn't even checked.
- **2 grid units**: more than any sidestep or step aside in a crowd (each about a body length). A crowd never makes a
  unit re-path, but a unit carried round a newly placed structure does.
- **The line check**: it makes a unit pushed behind a structure or a wall's end re-path even when the push was short,
  instead of heading for a waypoint it can't walk straight to.

## Options
- **As proposed.**
- **Other distances** for either value.
- **Large by distance only, with no line check**: a short push behind a wall's end leaves the unit heading for its
  waypoint through the wall until the stuck clock re-routes it, about 2 s later.

Implementation: the tolerance check costs one distance per unit per frame; the line check runs only beyond it.
