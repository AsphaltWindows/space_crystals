# 0836 — Start jitter: every player's commands; queued orders as in Brood War

- **Date**: 2026-12-18T10:20:00Z
- **Answers**: Q0308
- **Docs**: `systems/units.md > StrideMovement > Rules` (Start jitter)

## What changed and why
The user decided two points.

**Computer players' orders get the jitter too** (option A). Every player's commands count, so a computer player's groups don't step off in lockstep either.

**Queued orders work as in Brood War.** The designer checked OpenBW's source:
- Every player command, immediate or Shift-queued, marks the unit (a flag).
- The next time a walking unit sets off on a new path, it waits a random 0–2 frames, and the mark clears.

The rule:
- Each command gives the unit **one wait, at its next set-off**.
- An immediate order waits when the unit sets off.
- A queued order waits when the unit reaches it and sets off, unless the unit has already set off on an order since that command.

(In Brood War itself the computer's own orders don't set the mark. Here they do, by the user's first decision.)

## Implementation impact
- Changed from the Director's option A: queued orders can now wait too.
- Each command marks the units it is given to. Draw the 0–2 frame delay at a marked unit's next set-off, then clear the mark.
- Movement a unit starts by itself (acquisition, rally points) is not marked.

## Verification
1. At 32 fps, select 12 Peacekeepers, order Hold, then Shift-Move. They set off on the Move over 0–2 frames, not in lockstep.
2. A computer player's group ordered to move sets off staggered.
3. A Move followed later by a Shift-Move given while the units walk: each unit waits 0–2 frames when it reaches the queued Move.
