# 0831 — The un-sticking creep keeps its real-time speed at any frame rate

- **Date**: 2026-12-18T00:10:00Z
- **Answers**: Q0306
- **Docs**: `systems/units.md > UnitCollision > Collision Response (Un-sticking)` (wording clarified); `core/scale.md > Units in the design docs` (unchanged, the basis)

## What changed and why
The docs already answer this: option A. `core/scale.md` says the design is written independent of the simulation rate. Numbers still given in frames are at 16 fps. So the "single-frame-acceleration speed" of a pressed unit is **the speed that 1/16 s of acceleration gives**, at any simulation rate. The un-sticking section now says so explicitly.

No design changed. The creep simply doesn't halve when the frame rate doubles.

## Implementation impact
As the Director is proceeding:
- At 32 fps, a pressed unit restarts each frame at the speed of 1/16 s of acceleration.
- Vehicles scrape around corners as they did at 16 fps.

## Verification
- At 32 fps, a Shadebringer whose path meets a Tunnel's corner scrapes round it and enters, as at 16 fps.
- A new Twister reaches its parking spot clear of the Factory's door.
