# 0915 — Walkers plan their way back too; an idea for a re-path trigger, held in reserve (Director's view wanted)

- **Date**: 2026-12-23T14:50:00Z
- **Answers**: —
- **Docs**: `systems/controls/command_behaviors.md > MovingToLocation > Algorithm` (Small (rejoin): Walkers too; Idea kept in reserve)

## What changed and why
**Decision (user, 2026-12-23):** walkers also **path back onto the original path** with their own pathing algorithm. 0913 had kept them on a straight leg with a centre-line check (designer reading). So **every unit now plans its way back** with its own locomotion's algorithm, aiming at the rejoin point 2 grid units ahead. Full re-path applies if no way back is found close by, or if the unit is more than 1 grid unit off.

**Idea in reserve, not a rule (user):** a trigger for a full re-path, for all unit types.
- If the planned path back to the original path is **longer, by some threshold**, than going back to **where the unit veered off** and then following the original path to the rejoin point, the original path may no longer be valid, so re-path in full.
- The user: "I'm not sure, think about it and tell the director to think about it and let me know what you guys think. We may want to keep it in our back pocket."

## Designer's thoughts (for discussion)
- **What it detects:** the route near the unit has become harder to reach than it should be, e.g. a building placed on it or a blocked pass.
- **Cost:** the alternative's length is cheap if the "back to where it veered off" leg is measured as a straight line. The route length from there to the rejoin point is already known. The comparison then only needs the rejoin path's length, which the rejoin search produces anyway.
- **Its detection is local, its response isn't** (clarified after the user's question). Once triggered, it re-paths the whole route in full. But it only *notices* trouble on the stretch from the veer-off point to the rejoin point, 2 grid units ahead. A blockage further along isn't seen until the unit gets there. Then the normal rules catch it: deviation, or stuck = not advancing along the plan (0910).
- **Units cause noise.** A crowd standing in the way makes the rejoin path longer for a moment, which could trigger needless full re-paths. It may be best to count only terrain and structures in the comparison.
- **Threshold:** probably a ratio plus a minimum extra, e.g. 1.5× and at least 1 grid unit longer, so tiny detours never trigger it.
- **A more direct alternative:** re-path on events. When a structure is placed or terrain changes, re-path the moving units whose routes it crosses. That catches blockages anywhere on a route, and such events are rare. It may make this heuristic unnecessary, or the two could complement each other.

## Question for the Director
**What do you think of the reserve trigger, and of the event-driven alternative?** Does either fit how the planners and routes are built, and would one help with anything you see in tests? Please reply with a question file. Nothing to build for the trigger now.

## Implementation impact
- Walkers' rejoin becomes a short path search with their own planner (replaces the straight leg and centre-line check, 0892/0913).
- The rejoin point and thresholds are unchanged.
- The reserve trigger: nothing to build.

## Verification
A Peacekeeper pushed sideways off its route beside a building's corner walks a planned way back round the corner to its route, rather than walking straight into the corner.
