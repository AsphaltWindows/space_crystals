# 0918 — The way-back test decides "close by" (the reserve trigger adopted)

- **Date**: 2026-12-23T16:45:00Z
- **Answers**: Q0331
- **Docs**: `systems/controls/command_behaviors.md > MovingToLocation > Algorithm` ("Close by": the way-back test; Re-routes on discovery)

## What changed and why
The user chose **option A**, the Director's recommendation. The user's trigger from 0915 comes out of reserve and becomes the **"close by" test** for a planned way back.

A unit that strays plans its way back. It **re-paths in full** instead if that way is:
- more than **1.5 ×** the length of (the straight line back to where it left its route + the route from there to the rejoin point), **and**
- at least **1 grid unit** longer.

Both numbers are placeholders. This replaces the Director's 2 × straight distance + 1 GU limit. Following the route round its corners measures the expected way better than a straight line that cuts them.

Units don't count, since path searches plan on terrain and known structures only (0917).

**Re-routes on discovery**, already built, are confirmed in the docs. When the player sees a structure, or sees a remembered one gone, moving units whose remaining route is now blocked plan again. Only what the player has seen counts.

## Implementation impact
- As the Director proposed: note the point where a unit leaves its route.
- Compute the baseline: straight line back to that point + route length from there to the rejoin point.
- Cap the way-back search at the limit. Built with 0915's way back for walkers, after the 32 fps line.

## Verification
1. A unit nudged off its route plans a short way back and rejoins.
2. A unit shoved by a crowd to the far side of a building finds its way back is more than 1.5× the baseline and re-paths in full from where it stands.
