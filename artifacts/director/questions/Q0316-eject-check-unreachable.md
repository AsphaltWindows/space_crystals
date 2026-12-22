# Q0316 — Start jitter: the eject check can't arise, since boarding uses the mark

- **Date**: 2026-12-22T14:28:00Z
- **Blocking**: no. Proceeding on: the check is tested as far as it can arise (the boarding uses the mark; a unit aboard takes no command).
- **Docs**: `systems/units.md > StrideMovement > Rules` (Start jitter; Whose orders; Queued orders)

## Question
The check for an eject (a unit marked by a command it didn't set off on waits its 0, 1 or 2 frames when a transport
ejects it) can't happen under the rules as they stand. Is that as intended, or should a mark survive boarding?

## Context
A unit is marked only by a player's command it doesn't set off on (a Stop, a Hold, an attack on a target in range).
Boarding is itself an order the unit sets off on: the transport's Load gives it an Enter order, and any order uses
the mark (Q0311, option A). Once aboard, a unit takes no command, so it can't be marked there either. So no unit is
ever ejected while marked. The test written checks those two facts in place of the eject's wait.

## Options
- **As is**: boarding uses the mark, and the eject check is moot. Implementation: none.
- **A mark survives boarding**: an Enter order the game gives for a Load doesn't use the mark, which then waits for
  the eject. Implementation: the Enter order skips the jitter; the eject's set-off reads the mark.
