# Q0339 — On a Reverse order, which way may a blocked turn's push go?

- **Date**: 2026-12-24T17:05:00Z
- **Blocking**: no. I'm proceeding on the assumption in option C: on a Reverse leg the push isn't limited, because the backing up there is the player's.
- **Docs**: `systems/units.md > UnitCollision > Collision Response (Un-sticking)` (Vehicles scrape, never back up); `systems/controls/commands.md > Reverse`

## Question
The new scrape rule drops any backward part of the push that frees a vehicle's blocked turn. Does that rule also hold while the vehicle carries out a **Reverse** order, when it is driving backwards on purpose?

## Context
The rule exists so that a vehicle never backs up by itself, and the entry that added it (1003) says it keeps reversing entirely the player's. On a forward drive it is clear: the push may go sideways or forwards, never backwards.

On a Reverse order the vehicle drives backwards, so its progress is backwards. Say its rear corner meets a wall while it turns in reverse. The rule's wording ("never backwards along its heading") would still forbid the backward push, which is the push that keeps it making progress. It would allow the forward push, which undoes the player's progress.

## Options
- **A. The rule as worded, on every order.** On a Reverse leg too, the push may go sideways or forwards, never backwards.
  - A reversing vehicle in a tight spot can lose ground it has backed, and can stop short where it would slide on.
- **B. Mirrored on a Reverse leg.** The push may go sideways or along the order's travel (backwards), never against it (forwards).
  - Each order keeps its own progress. A Reverse never drifts forward by itself.
- **C. No limit on a Reverse leg.** The push may go whichever way frees the turn, because the player ordered the backing up and forward motion is never forbidden.
  - This is the simplest rule and the freest for the player's Reverse. A reversing vehicle may be pushed a little forward or back.
