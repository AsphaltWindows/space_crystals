# Q0342 — The user reverses 1003: a wall may push a turning vehicle back

- **Date**: 2026-12-24T23:52:50Z
- **Blocking**: yes. The Reverse order's work (RV1) is held, unmerged, until the docs say this; the user will discuss it with the Designer. The tracked speed plan (TP1) waits behind it.
- **Docs**: `systems/units.md > UnitCollision > Collision Response (Un-sticking)` ("Vehicles scrape, never back up", from 1003); `systems/controls/commands.md > Reverse` (a vehicle never backs up by itself; 1007's mirrored push on a Reverse leg)

## Question
The user, reviewing with the Director what 1003 changed (2026-12-24), wants a turning vehicle that meets a wall to be pushed back off it as it turns, as far as frees the turn. The Director's proposal for it is option B below. Should it replace 1003's "any backward component of the push is dropped", for every vehicle? The user will discuss it with you.

## Context
1003 (option D of Q0338) dropped any backward part of the push that frees a blocked turn. Built, it stalls routine moves: a vehicle with its nose flat against a wall can't turn even a degree. One front corner must swing into the wall, and only moving the vehicle's centre away from the wall makes room. Sliding sideways along the wall frees nothing. For a 128 × 80 Laser Battery turning until it is parallel to the wall, the centre must first move about 11.5 su away from the wall (the most at about 32° of turn); after that it can come back closer, ending 40 su from the wall instead of 64. Seven routine moves stalled this way, among them a Bike entering a Tier 2 Tunnel and Raptors turning past a parked Twister.

The user's words: "I guess we have to have it push itself back against the wall when turning, for basically all vehicles since they're not perfect circles."

## The speed it costs (the user, 2026-12-24)
The user wants the push punished by killing the vehicle's speed whenever it happens. Collision Response already has that rule for every pressed unit: it restarts from 0 every frame, at single-frame-acceleration speed (`systems/units.md > UnitCollision > Collision Response (Un-sticking)`, its Consequence paragraph). The build applies it to wheeled, tracked and hover vehicles alike: a tick whose turn is cut, or whose move is pushed, makes it restart from rest. Please say so in the push's own paragraph too, so that it is clear: whenever a blocked turn pushes a vehicle, in any direction, its speed drops to nothing, and it goes on from rest.

## Pathfinding and the push (part of the proposal)
- **The creeping turn counts on it.** A vehicle that starts pressed against terrain or a structure gets the slow turn along it in its plan (`systems/controls/command_behaviors.md > MovingToLocation`, Stuck, "The planner plans the creeping turn itself"). That turn is exactly a turn freed by the push. With the push back, a vehicle starting nose-flat against a wall creeps round to face away by itself, and following that turn counts as progress. Under 1003 it couldn't.
- **The route's corners don't count on it.** The corner choice and the tight-spot check (`systems/units.md > SpeedTurnRadiusMovement`, Tracked pathfinding approach) go on planning turns that fit without touching anything. The push is the safety net when the plan meets the world: a vehicle that starts against a wall, a unit that moved into its way, a turn taken faster than planned. It is not a manoeuvre the planner chooses. Planning turns that grind along walls would make routine routes scrape buildings, and plans would be hard to predict, since the push depends on each tick's contact. The cost: in a tight spot that only a pivot against a wall would get through, the planner still closes that corner and finds another route, or stops short (the approach's Consequence bullet, unchanged).

## Options
- **B, with 1003's sliding kept** (the Director's proposal). A blocked turn is freed by the least push that frees it, in whatever direction: sideways or forwards along the obstacle (1003's scrape), or backwards. This covers the four behaviours Q0338 listed: the cut turn, the tracked spin in place, the spin at rest and the creeping turn. It is collision handling, not driving: no vehicle drives a route backwards by itself, and Reverse stays the player's alone (0992). On a Reverse leg, mirrored (1007): the push may go forwards.
- **C, bounded**: as B, but in one contact a vehicle is pushed back at most a set distance (say a quarter of its length); beyond that the blocked part of the turn is dropped. A placeholder bound.
