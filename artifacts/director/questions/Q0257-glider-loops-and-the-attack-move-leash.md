# Q0257 — Does the Attack-move leash cut a Glider's strafing loop?

- **Date**: 2026-12-13T04:05:20-05:00
- **Blocking**: no — proceeding on assumption: the sim as it is (option a): the leash cuts a loop that goes past it, and a test of the strafing runs stays ignored until the answer.
- **Docs**: `systems/controls/command_behaviors.md > AttackMovingToLocation` (its GliderMovement exception: strafing runs on enemies within SightRange, "Leash is measured the same way"; its Algorithm: the leash limits chasing only; AttackMoveLeashDistance 6 grid units), `systems/controls/command_behaviors.md > AttackingObject > GliderMovement exception` (the strafing run's loop), `systems/controls/command_behaviors.md > AttackingObject > Can't aim from where it stands` (auto-acquired targets reposition under the normal leash rules).

## Question
On an Attack-move, does a Glider's loop round for another pass count as chasing, so the AttackMoveLeashDistance cuts it, or is the loop exempt?

## Context
A Talon is a Glider whose turning circle is about 605 su across (a radius of about 302 su, about 4.7 grid units; placeholder stats), wider than the 6 grid unit leash allows on either side of the path. The sim measures the leash for a Glider as for any unit (perpendicular distance from the PathReference) and treats the loop as movement to re-engage, so:
- A target first met **in the turret's arc** gets one firing pass. The loop for a second pass usually takes the Talon past the leash, and it disengages.
- A target first met **abeam** (in range, out of the arc) gets no pass at all. The Talon flies by, loops, leaves the leash, disengages, and re-takes only targets in weapon range, which come up abeam again. In a test, a Talon 300 su north of its Attack-move point among three Rocketmen made **0 hits in 400 ticks**. An explicit Attack on the same Rocketman loops round and hits.
- In the layout first reported, coming in head-on, the Talon does engage and hits 8 to 9 times.

The design's Attack-move exception says Gliders make strafing runs (plural) on enemies in sight, and also that the leash is measured the same way. With this turning circle the two conflict.

## Options
- **(a) As the sim does now**: the leash cuts the loop. A Glider on Attack-move gets at most one pass per target it meets in its arc, and none on a target first met abeam; the player uses an explicit Attack to make it loop. No change.
- **(b) The loop is exempt**: the leash limits only the flight toward a target, not the loop round for another pass, so a Glider keeps making passes on an auto-acquired target until it dies, leaves sight or leaves the Glider's SightRange. Small change in the Attack-move's leash check; the Glider can then end up its turning circle's width off its path.
- **(c) A wider leash for Gliders**: the leash plus the Glider's turning-circle diameter (about 15.5 grid units for a Talon), measured as now. Small change; each Glider type's leash then depends on its stats.
- **(d) The leash measured from the loop's centre** rather than the Glider itself. Moderate change; keeps the 6 grid units but lets a loop centred near the path complete.
