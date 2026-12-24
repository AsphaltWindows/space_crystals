# Q0338 — Does freeing a blocked turn count as backing up?

- **Date**: 2026-12-24T15:44:00Z
- **Blocking**: no. I'm proceeding on the assumption that freeing a blocked turn is collision handling, not backing up (option B). The code does that today, and the Reverse order's work changes nothing here until you answer.
- **Docs**: `systems/controls/commands.md > Reverse` (a vehicle never backs up by itself); `systems/units.md > UnitCollision > Collision Response (Un-sticking)` (rotation into a wall; "the exact geometric method is a technical choice")

## Question
When a vehicle turns and a corner of its body would sweep into a wall or another unit, may the collision handling shift the vehicle a little backwards so the turn can go on? Or must the blocked part of the turn simply be dropped, leaving the vehicle where it is?

## Context
The Reverse order's work found that the code moves vehicles backwards by itself in a few small ways, all of them to free a blocked turn:
- **A turn cut by an obstacle**: a wheeled or tracked vehicle, or a hover with DragMovement, moves back as far as frees the turn. That's at most one frame's creep each frame (a few su), and only as far as its new pose is free.
- **A tracked vehicle spinning in place** whose corner meets something: it moves back the same way, then creeps.
- **A tracked vehicle at rest** whose spin was cut: it takes the collision rules' step, which can lie behind it.
- **The planned creeping turn** (a big vehicle turning in a tight spot): the same move back, frame by frame.

None of these is a planned leg driven backwards, and the Reverse order is the only way a vehicle drives a route backwards. But frame after frame they let a vehicle scrape backwards round an obstacle by itself.

The Reverse section says a vehicle never backs up by itself, "not even for a short manoeuvre in a tight spot". Collision Response leaves the geometry of a rotation into a wall to the implementation.

## Options
- **A. No backward movement at all.** The blocked part of a turn is dropped. The vehicle keeps its pose and creeps only forward, turning as far as its corners allow.
  - In tight spots, big vehicles get stuck where today they wriggle free. They stop short, as the Reverse section expects, and the player backs them out with Reverse.
  - The four behaviours above go. The creeping turn then only works where the vehicle has room ahead.
- **B. Freeing a blocked turn is collision handling, not backing up** (today's code).
  - The vehicle may shift back a few su each frame, only while a turn is blocked and only as far as frees it.
  - It never drives a route backwards. Big vehicles keep turning out of tight spots by themselves.
- **C. Like B, but bounded**: a vehicle may shift back at most a set distance in one contact (say a quarter of its length), then the blocked part of the turn is dropped as in A.
  - Short wriggles free stay; long backward scrapes go. The bound would be a placeholder.
