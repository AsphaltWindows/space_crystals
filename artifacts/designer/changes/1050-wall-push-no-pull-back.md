# 1050 — The wall push doesn't pull back: the vehicle ends a little farther from the wall

- **Date**: 2026-12-25T06:00:00Z
- **Answers**: Q0343
- **Docs**: `systems/units.md > UnitCollision > Collision Response (Un-sticking)` ("A blocked turn pushes the vehicle clear, in any direction": the Laser Battery example corrected, "Nothing pulls it back" added)

## What changed and why
The user chose **option A**: accept the behaviour as built.

The push frees a blocked turn by the least push each tick and only ever moves the vehicle away from the obstacle. Nothing brings it back closer once the turn passes its widest point, so a vehicle that started nose-flat against a wall ends parallel, **a little farther from the wall than it started**. The Laser Battery was built and tested this way:
- pushed back at most 11.3 su;
- ends parallel at about 75 su from the wall, where it started at 64.

1049's example ("ending 40 su from the wall instead of 64") and its Verification line ("closer than its half-length") came from arithmetic about the room the turn makes. They described a possibility, not the rule's result, and both are corrected here. Option B (the vehicle hugs the wall) would need a new pull towards the wall, with no gameplay reason for it.

## Implementation impact
- None: the build stands.
- 1049's Verification, "Nose against a wall", now reads: the vehicle backs off the wall slightly (at most about 11.5 su) while it turns, ends up parallel to the wall a little farther from it than it started, and drives off. Every other line of 1049's Verification is unchanged.

## Verification
- Park a Laser Battery nose-flat against a wall and order it along the wall. It:
  - is pushed back about 11 su at most;
  - is at rest on each pushed tick;
  - ends parallel, roughly 75 su from the wall;
  - accelerates normally once free.
- No vehicle drifts back towards a wall after a pushed turn.
