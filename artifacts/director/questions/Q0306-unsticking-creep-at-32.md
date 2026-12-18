# Q0306 — Does a blocked unit's creep keep its speed at 32 frames a second?

- **Date**: 2026-12-17T22:40:00Z
- **Blocking**: no. Proceeding on: yes. The creep keeps the speed it had at 16 frames a second: each frame, a pressed
  unit restarts at the speed that 1/16 s of acceleration gives (one frame at 16), not one frame at 32.
- **Docs**: `systems/units.md > UnitCollision > Collision Response (Un-sticking)`, `core/scale.md > Units in the design
  docs`

## Question
At 32 frames a second, should a unit pressed against an obstacle still creep at the speed it had at 16 (the speed 1/16 s
of acceleration gives)? Or should it creep at one frame's acceleration at 32, which is half that speed?

## Context
`systems/units.md > UnitCollision > Collision Response (Un-sticking)` says a pressed unit restarts from 0 every frame,
so it moves at single-frame-acceleration speed. At 32 frames a second a frame is half as long, so taken literally the
creep is half as fast in space units per second.

At 32, a Shadebringer that meets a Tunnel's corner now creeps at 8 su/s (16 su/s at 16). It turns half as fast a second,
stops making progress, and its Enter order gives up. A Twister on its way to its parking spot jams the same way, so the
Factory waits.

`core/scale.md > Units in the design docs` says numbers a doc still gives in frames are at 16 until the docs are
converted. Read that way, single-frame acceleration means 1/16 s of acceleration.

## Options
- **A. Keep its speed** (proceeding on this): a pressed unit restarts at 1/16 s of acceleration's speed each frame, as
  at 16. Implementation: the restart speed written in seconds; vehicles scrape round corners as before.
- **B. One frame at 32**: the creep halves in real time. Implementation: none, but turning-radius vehicles pressed
  against a corner can stay stuck (the Shadebringer at a Tunnel, a Twister at a Factory's door), so the creep would need
  another remedy.
- **C. Another speed or time** for the creep, given in seconds.
