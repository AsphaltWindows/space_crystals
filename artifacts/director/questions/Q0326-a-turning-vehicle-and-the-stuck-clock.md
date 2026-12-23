# Q0326 — Does a pressed vehicle turning toward its route count as getting closer?

- **Date**: 2026-12-23T11:48:00Z
- **Blocking**: no. Proceeding on the assumption that it does (option B).
- **Docs**: `systems/controls/command_behaviors.md > MovingToLocation` (Stuck, Re-route attempts, Give up); `systems/units.md > Collision Response (Un-sticking)`

## Question
While a vehicle is pressed against an obstacle and creeping round it, does its heading coming round toward its route count as "getting closer to its target" for the stuck rule?

## Context
The stuck rule calls a unit stuck after 1.5 s without getting any closer to its target. Then come three re-route attempts, and the unit gives up after about 7 s.

The un-sticking rule has a pressed unit creep at one frame's acceleration and keep making its turn until it is free. A wheeled vehicle turns only as fast as it moves forward.

A case from the tests: a Seeker sits along a building's side, facing west, and is ordered somewhere east. It can't reverse by itself, so it must turn about 156° forward. Pressed against the wall, it turns at creep speed, about 0.45° a frame, which takes about 11 s. While it turns it creeps west along the wall, away from its target. It is called stuck after 1.5 s and gives up after about 7 s, still turning, and never reaches the target.

## Options
- **A. As written**: only distance counts. A vehicle that needs a long turn against a wall gives up its move. The player must order it again, or reverse it.
- **B. A turn toward the route counts too, while the vehicle is pressed** (the assumption being built). While contact cuts its turn, the stuck clock also resets whenever the angle between its heading and the direction of its next point on the route is the smallest yet. Once it faces its route, only distance counts. A unit that turns back and forth still runs out its clock, since only a new best counts.
- **C. Pressed vehicles never count as stuck while they are still turning.** This is simpler, but a vehicle jammed for good might never give up.

## Assumption narrowed (2026-12-23)
Option B now applies only while **terrain or a structure** cuts the turn. When the turn is cut by another unit, only distance counts, as written.

Why: in a crowd of moving vehicles, B kept stuck clocks alive while headings came round. A jam of vehicles nose to tail then lasted longer, and fewer moves ended. The design says two moving units never yield to each other, so the stuck rule is what ends such a jam.
