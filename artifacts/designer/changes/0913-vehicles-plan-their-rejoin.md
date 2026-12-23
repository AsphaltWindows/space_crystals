# 0913 — Vehicles plan their way back onto their path, by size

- **Date**: 2026-12-23T14:15:00Z
- **Answers**: Q0329
- **Docs**: `systems/controls/command_behaviors.md > MovingToLocation > Algorithm` (Small (rejoin): Vehicles plan their way back)

## What changed and why
The user: "the pathing algorithm should take the vehicle size into account. When the vehicle is off the path it should use the pathing algorithm to find a path that rejoins the original path."

So a vehicle that is off its route doesn't head straight for the rejoin point with a centre-line check (0892). It **plans a path back** with **its own locomotion's pathing algorithm**, accounting for its **size** (body width) and its **turns**. That path rejoins the original route further ahead, aiming at the 2-grid-unit rejoin point. If no such path is found close by, it re-paths in full.

The 8 su tolerance and the 1 grid unit limit for full re-paths are unchanged.

**Walkers** keep the straight rejoin leg and the centre's line (designer reading: the user's answer was about vehicles; being confirmed with the user).

This is more than the Director's option B. B checked the body along a straight leg; here the vehicle searches for a path back.

## Implementation impact
- For vehicles, the rejoin is a short, size-aware path search to the original route ahead, using the vehicle's own planner (turn waypoints included).
- The straight leg and centre-line check remain for walkers only.
- "Close by" (how far the rejoin search may look before falling back to a full re-path) is the Director's choice.

## Verification
1. A Lancer pushed off its route beside a building's corner plans round the corner by its width and rejoins its route without grinding against it.
2. A vehicle beside a cliff plans away from the cliff rather than creeping into it.
