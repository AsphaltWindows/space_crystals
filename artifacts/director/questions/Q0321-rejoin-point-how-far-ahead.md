# Q0321 — Rejoin further ahead: how far ahead, and which line must be clear (a proposal)

- **Date**: 2026-12-22T18:51:00Z
- **Blocking**: no. Answered by 0892 (the proposal accepted).
- **Docs**: `systems/controls/command_behaviors.md > MovingToLocation > Algorithm` (deviation rules: Two kinds of
  re-path, Small (rejoin), Lane shifts, Large)

## Question
The rejoin point is further along the unit's route, and how far ahead is left to set, with a Director proposal
welcome. Is this one right?

## Proposal
- **The rejoin point**: the point on the unit's route **2 grid units (128 su) further along it** than the point of
  the route nearest the unit, measured along the route (through its waypoints), and at most the route's end.
- **Chosen once**, when the unit is found off its route (beyond the 8 su tolerance, within 1 grid unit, and nothing
  solid between it and that point). It heads straight for it and then carries on along its route as planned. Pushed
  off again on the way, it chooses again the same way.
- **Nothing solid between** is checked on the line from the unit's centre to the rejoin point: terrain or a
  structure across that line means a full re-path.

## Why these values
- **2 grid units** takes it past a small group it stepped round (a few bodies), and it merges back at a gentle angle:
  at most about 27° from 1 grid unit off.
- **Chosen once**: the way back is a straight leg like any planned leg. A walker turns only between strides as usual,
  and a second push is measured against that leg.
- **The centre's line**: a unit grazing a wall in a crowd keeps its route, and only a unit whose centre is behind a
  wall's end or a structure plans again. Measured with the rule built before this entry (the next waypoint, and a
  line its whole body could walk), walkers in the movement benchmark planned again about 4,900 times a run, most of
  its path searches. Much of that came from crowds pressed beside walls.

## Options
- **As proposed.**
- **Another distance.** 1 grid unit gives a sharper merge, up to 45°. 3 grid units gives a longer merge, which is
  more often blocked by something solid and so re-paths more.
- **Re-chosen every frame**: a point that moves ahead with the unit gives a smoother merge, but there is no fixed leg
  to measure a second push against.
- **The body's line instead of the centre's**: more full re-paths beside walls and structures.
