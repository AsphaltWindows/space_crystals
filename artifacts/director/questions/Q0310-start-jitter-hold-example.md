# Q0310 — Start jitter: Hold, then Shift-Move, can't happen while Hold never completes

- **Date**: 2026-12-18T10:45:00Z
- **Blocking**: no. Proceeding on option A: the rule stands, the example is read as "a group whose current orders end
  together, then a Shift-queued Move" (tested with Stop, then Shift-Move); a Shift-queued order behind Hold never starts.
- **Docs**: `systems/units.md > StrideMovement > Rules` (Start jitter, Queued orders: its example);
  `systems/controls/command_behaviors.md > HoldingPosition` (Algorithm, step 5)

## Question
The Start jitter's example of a queued order is a group told Hold, then Shift-Move. HoldingPosition never completes (its
Algorithm, step 5: it lasts until a new command), and a Shift-queued order starts only when the order before it completes,
so the units never set off on that Move. Should a Shift-queued order end a Hold, or is the example to be read with
another order?

## Context
Implementing the start jitter, the tests of queued orders need a group whose current orders end on the same frame. The
example comes from the context of my Q0308, where I wrote it without checking HoldingPosition: my mistake, not the
design's. Nothing in the design says a queued order ends a Hold; in the sim a queued Move behind a Hold waits forever.

## Options
- **A. The example is illustrative; no rule changes** (proceeding on this): the example becomes an order that completes,
  such as Stop, then Shift-Move. A Shift-queued order behind Hold still never starts. Implementation: none beyond the
  tests.
- **B. A Shift-queued order ends a Hold**: HoldingPosition completes as soon as an order is queued behind it, so Hold,
  then Shift-Move, sets the group off at once (each unit waiting its 0–2 frames). Implementation: HoldingPosition checks
  the unit's queue each frame; the rule of Shift after Hold changes for every unit, not only the infantry.
