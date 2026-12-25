# 1049 — A blocked turn pushes the vehicle clear in any direction, backwards included

- **Date**: 2026-12-24T23:59:00Z
- **Answers**: Q0342
- **Docs**:
  - `systems/units.md > UnitCollision > Collision Response (Un-sticking)` (the paragraph "Vehicles scrape, never back up" is replaced by "A blocked turn pushes the vehicle clear, in any direction", with its sub-bullets)
  - `systems/units.md > SpeedTurnRadiusMovement > Tracked pathfinding approach` (Tight spots: planned turns touch nothing)
  - `systems/controls/commands.md > Reverse` (two bullets)
  - `systems/controls/command_behaviors.md > MovingToLocation` (Stuck, the planned creeping turn)

## What changed and why
The user chose **option B**, the Director's proposal.

**The rule.** A vehicle's blocked turn is freed by **the least push that frees it, in whatever direction**:
- sideways or forwards along the obstacle (1003's scrape stays);
- or **backwards** off it.

The push never moves the vehicle into anything else. If no push frees the turn (the vehicle is boxed in), that part of the turn doesn't happen.

**Why.** As built, 1003 stalled routine moves: a vehicle with its nose flat against a wall couldn't turn at all, because only moving its centre away from the wall makes room for a front corner. The user: "I guess we have to have it push itself back against the wall when turning, for basically all vehicles since they're not perfect circles." Option C (cap the backward push at a quarter of the vehicle's length) was not taken. By designer arithmetic, the push needed is naturally small:
- turning from nose-flat to parallel needs about 11.5 su for a Laser Battery and about 18 su for the Artillery Rig;
- both are well under a quarter of their lengths.

**The push kills speed.** Whenever a blocked turn pushes a vehicle, in any direction, its speed drops to nothing and it goes on from rest. This is the existing Consequence rule for every pressed unit, now also stated in the push's own paragraph, as the user asked.

**It is collision handling, not driving.**
- No vehicle drives a route backwards by itself, and Reverse stays the player's alone (0992).
- On a Reverse order (mirrored, 1007) the push is the same: the least push in any direction, so it may go forwards.

**Pathfinding.**
- The planned creeping turn of a vehicle that **starts** pressed against terrain or a structure counts on the push. A vehicle starting nose-flat against a wall creeps round to face away by itself, and following that turn is progress.
- The route's corners and the tight-spot check do **not** count on the push. They keep planning turns that fit without touching anything. The push is the safety net when the plan meets the world: a vehicle starting against a wall, a unit moving into its way, or a turn taken faster than planned.

## Implementation impact
- **Replaces 1003's "any backward part of the push is dropped"** for wheeled, tracked and hover vehicles. All four behaviours from Q0338 may push backwards again, by the least amount that frees the turn:
  - the cut turn;
  - the tracked spin in place;
  - the spin at rest;
  - the creeping turn.
- 1007's mirrored rule for Reverse legs ("never forwards") is superseded: the push may go any direction on a Reverse leg too.
- The speed kill is unchanged in substance (Collision Response > Consequence). Any tick whose turn is cut or whose move is pushed restarts the vehicle from rest.
- The tracked planner (0997) is unchanged: turns that fit without touching anything, forward-only tight-spot manoeuvres, and closing a corner where none fits. The Consequence bullet (big vehicles may take longer routes or stop short) stands.
- Infantry are unaffected.
- No change to any unit's look or footprint.

## Verification
- **Nose against a wall.** Park a Laser Battery nose-flat against a wall and order a move along the wall:
  - it backs off the wall slightly (at most about 11.5 su) while it turns;
  - it ends up parallel to the wall, closer than its half-length;
  - it then drives off;
  - its speed is zero during each pushed tick, then it accelerates normally once free.
- **The seven stalled moves from Q0342** complete, including a Bike entering a Tier 2 Tunnel and Raptors turning past a parked Twister.
- **Boxed in.** A vehicle boxed in so that no push frees its turn turns only as far as it fits and stays there.
- **Ordinary routes.** Routes planned through open bases don't scrape buildings: the push only appears where the plan met an unforeseen contact, or where the vehicle started pressed.
- **Reverse.** On a Reverse order, a blocked turn may push the vehicle slightly forwards to free it.
