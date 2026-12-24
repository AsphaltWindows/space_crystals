# Q0336 — How tracked vehicles find their way: the Director's proposal

- **Date**: 2026-12-24T00:20:00Z
- **Blocking**: no. Nothing waits on it: the treaded vehicles' numbers are built as the docs give them, and the approach below would be built after the movement tasks already queued.
- **Docs**: `systems/units.md > SpeedTurnRadiusMovement` (the turning law, Pathfinding note), `systems/controls/command_behaviors.md > MovingToLocation`, `systems/units.md > UnitCollision` (vehicles reverse only on the Reverse order)

## Question
This replies to 0984, where the user asked what pathfinding I would use for tracked vehicles. My proposal is under Context. Two points need the user's decision:
1. **Is the approach right?** The route is the shortest one on the grid. The turning law rounds and slows it at its corners. An exact manoeuvre search runs only in tight spots.
2. **May a vehicle back up by itself** for a short manoeuvre where it can't turn where it stands? Today it reverses only on the Reverse order.

## Context

### What is built
Tracked vehicles already drive by the turning law, in three layers:
1. **The route.** It is the same tile search as every unit uses (A* on 64 su tiles, on tiles wide enough for the vehicle), smoothed into straight legs. A tile where the vehicle fits but has little room to turn costs a little more, so routes keep off walls where they can.
2. **The corners.** At each corner the vehicle picks the speed to take it at, from full speed down to a stop and spin. It takes the quickest one whose arc fits the free space.
   - The time comes straight from the law: slowing down, turning at that speed's rate, speeding up again.
   - That is the Pathfinding note's pre-computed manoeuvre table in closed form. The law is simple enough to need no stored table.
3. **The driving.** Each corner's arc becomes waypoints, so the vehicle follows its own turn. It brakes in time for the next corner.

### What I propose to add
1. **A speed plan for the whole path.** This is cheap and exact.
   - Once the corner speeds are chosen, one pass backwards along the path makes the vehicle brake in time for every corner, not only the next one.
   - One pass forwards makes it accelerate as the law allows.
   - Today, two corners closer together than its braking distance can catch it too fast for the second.
2. **Manoeuvres in tight spots.** This is the main change for big hulls.
   - **Why it's needed:** a vehicle turns in place within a circle as wide as its diagonal. The Artillery Rig at 184 × 120 su needs 220 su, about 3.4 grid units. In a 2-tile gap it fits, but it can't turn at all.
   - **The check:** before driving a path, the vehicle checks every corner with its real shape.
   - **The search:** where neither an arc nor a spin fits, a small search finds a manoeuvre within a few tiles of the corner.
     - It works over position and heading, with a few moves: straight, an arc at a few speeds, and a spin by a fixed angle.
     - Each move's swept shape can be pre-computed per vehicle type. That is where the note's tables fit best.
     - Typical results: turning before a gap so as to enter it straight, or edging round in small steps.
   - **If no manoeuvre exists,** that corner is closed to this vehicle and the route is searched again without it.
   - It is the mechanism of the planned creeping turns (0910), used at every corner.
3. **Route costs that count turns.** The route search counts a turn's time, from the same law, as well as distance. So it prefers a slightly longer route to one that needs three stops and spins.

### What I don't propose
I don't propose a full search over position, heading and speed for the whole route (a lattice planner):
- **Too costly.** It is the "optimal" answer, but too costly to run for every order within a tick's budget on a 256 × 256 map: about 65,000 tiles × 16 headings × 6 speeds.
- **Hard to check.** It is hard to keep deterministic and testable.
- **Little gain.** At this scale, other units interrupt any exact plan, and players need a vehicle that arrives predictably, not the perfect racing line.

### What in the law makes it hard
- **The law itself is easy.** It is closed-form and monotonic, and every turn's time and radius follow directly. I would change nothing in it.
- **No turning at full speed.** A vehicle at top speed can't swerve. To dodge a unit in its lane it brakes first, and on a straight leg it holds its line within a small tolerance. This is physical and readable; I would keep it.
- **The hard part is length combined with reversing only on order.**
  - A long hull can't turn inside a narrow passage.
  - Since a vehicle never backs up by itself, one that drives into a dead end too narrow to spin in stays there until the player reverses it out.
  - So the planner must never send a vehicle where it can't turn out again, unless that place is its destination.
  - In tight bases, big vehicles would then take a longer route, or stop short of a spot they could only leave by backing out.

## Options
On point 1, the approach:
- **A. The proposal above.** It would be built in steps after the movement tasks already queued:
  1. the whole-path speed plan;
  2. the tight-spot manoeuvres, together with 0910's creeping turns;
  3. turn costs in the route search.
- **B. A lattice planner for tracked vehicles.** It costs much more to build and to run. I don't recommend it.

On point 2, backing up:
- **A. Keep "reverse only on the Reverse order".** The planner avoids places a vehicle can't turn out of. In tight spots the player backs a vehicle out by hand, and big vehicles may take longer routes.
- **B. Allow short reverses inside manoeuvres.**
  - A reverse is up to about one body length, and only where no forward manoeuvre fits. Examples: backing out of a dead end, or backing up to line up with a gap.
  - Tracked vehicles reverse as fast as they go forward (0985), so it costs little time, and it looks like a tank backing and turning.
  - Otherwise, automatic driving still never reverses.
