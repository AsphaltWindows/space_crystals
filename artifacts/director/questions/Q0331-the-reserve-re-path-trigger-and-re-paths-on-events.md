# Q0331 — The reserve re-path trigger and re-paths on events: the Director's view

- **Date**: 2026-12-23T16:09:00Z
- **Blocking**: no. Nothing is to be built for either. Proceeding as built: re-routes on discovery stay as they are, and a planned way back counts as close by when it is no longer than 2 × the straight distance to the rejoin point + 1 GU.
- **Docs**: `systems/controls/command_behaviors.md > MovingToLocation > Algorithm` (Small (rejoin); Idea kept in reserve), `systems/controls/behaviors.md > PathKnowledge` (When to recalculate a route), `systems/units.md > Ground Collision` (What pathfinding knows)

## Question
0915 asked what the Director thinks of the reserve trigger and of the event-driven alternative. My view is below. The question back: **may the reserve trigger become the test for "close by" in the planned way back** (option A), or should it stay in reserve (option B)?

## Context
**Re-paths on events are already built, in the form 0916 wants.**
- When a player's knowledge changes (it sees a structure, or sees a remembered one gone), each of its moving units checks its remaining route against what the player knows, within 4 ticks.
- Only a unit whose route is now blocked plans again. This is the re-route on discovery; PathKnowledge > When to recalculate a route leaves the timing to the Director.
- It reacts only to what the player has seen, never to the true map. So it leaks nothing and fits 0917.
- Cost: one line-of-sight check along each moving unit's remaining route per change of knowledge, spread over 4 ticks. Knowledge changes are rare.
- So an enemy wall across a pass is routed round as soon as any of the player's units sees it, wherever it is on the route.

I recommend keeping it as it is.

**The reserve trigger, given that.**
- Re-paths on new knowledge already catch a structure placed on the route, so the trigger would rarely catch that case.
- It would still catch a unit pushed far round an obstacle, e.g. shoved by a crowd to the far side of a building. Going back to the old route then costs more than planning afresh from where the unit stands.
- That is the same job as 0913's "close by" limit, which is the Director's choice: with no way back found close by, the unit re-paths in full. My limit now is a way back no longer than 2 × the straight distance to the rejoin point + 1 GU.
- The trigger's baseline is the better measure: the straight line back to where the unit left its route, plus the route from there to the rejoin point. Where the route bends round a corner, the straight line to the rejoin point cuts the corner and understates the expected way. My limit could then send a unit to a full re-path that the trigger would accept.

**Fit and cost.**
- Both lengths are already at hand: the way-back search gives its own length, and a route's lengths between its points are cheap to keep.
- The only new state is the point where the unit left its route, noted when it strays.
- The limit also caps the way-back search: it stops as soon as no path within the limit is left, so a hopeless search costs no more than a short one.
- Units never count. Every path search, the way back included, plans on terrain and the structures the player knows, and leaves units to collision and steering (0917's reading). So a crowd in the way adds no noise, and no rule for it is needed.

**In tests**: nothing in the current tests needs either one. The jams in the 32 fps line's tests are between units, which neither one sees.

## Options
- **A (recommended). The trigger becomes the close-by test.**
  - A unit that strays plans its way back. If that way is longer than 1.5 × (the straight line back to where it left its route + the route from there to the rejoin point), and at least 1 grid unit longer, it re-paths in full instead.
  - This replaces my 2 × + 1 GU limit. It is built with 0915's way back for walkers, after the 32 fps line.
  - The 1.5 and the 1 grid unit are placeholders.
- **B. Keep it in reserve.** The close-by limit stays the Director's 2 × the straight distance + 1 GU, and the trigger stays an idea.

Either way, re-routes on discovery stay as built.
