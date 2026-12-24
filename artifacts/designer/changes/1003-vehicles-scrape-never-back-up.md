# 1003 — Blocked turns: vehicles scrape along obstacles, never back up

- **Date**: 2026-12-24T16:00:00Z
- **Answers**: Q0338
- **Docs**: `systems/units.md > UnitCollision > Collision Response (Un-sticking)` (new paragraph "Vehicles scrape, never back up")

## What changed and why
This is a new option, **D**, from the user's own point. A vehicle that doesn't quite make a turn should scrape along the wall.
- When a vehicle's turn is blocked, it is **pushed clear and slides along** the obstacle, keeping its forward progress.
- **Any backward component of the push is dropped**: it can move sideways or forwards, never backwards along its heading.
- Where only moving backwards would free the turn (spinning in a tight spot, or a corner meeting something ahead), **that part of the turn doesn't happen**. The vehicle turns as far as it can, and the player backs it out with Reverse.

This keeps reversing entirely the player's (0992).

## Implementation impact
- **Replaces today's backward nudges.** The four behaviours listed in Q0338 all lose their backward component:
  - the cut turn;
  - the tracked spin-in-place;
  - the at-rest spin step;
  - the creeping turn.
- Sideways and forward sliding along obstacles stays.
- The creeping turn (0910, 0997) works only with room ahead or to the side.
- In tight spots, big vehicles will stop short where they used to wriggle free.
- Applies to wheeled, tracked and hover vehicles. Infantry are unaffected.

## Verification
- A vehicle turning along a wall scrapes forward along it.
- A big tracked vehicle asked to spin where its corners touch walls ahead and behind turns only as far as it fits, and doesn't creep backwards.
- Reverse backs it out.
