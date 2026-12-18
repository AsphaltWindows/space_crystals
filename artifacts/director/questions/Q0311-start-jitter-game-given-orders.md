# Q0311 — Start jitter: does an order the game gives use a mark left by a player's command?

- **Date**: 2026-12-18T11:05:00Z
- **Blocking**: no. Proceeding on option A: the next set-off on any order uses the mark, an order the game gives
  included.
- **Docs**: `systems/units.md > StrideMovement > Rules` (Start jitter; Whose orders; Queued orders)

## Question
A player's command that doesn't set its unit off (a Stop, a Hold, an attack on a target in range) leaves the unit
marked. If the next order the unit sets off on is one the game gives it (an eject from a transport, a supply run, a
landing), does the unit wait its 0, 1 or 2 frames and the mark clear, or does that set-off neither wait nor clear the
mark?

## Context
The rule's first lines give the jitter to orders given by a player, and not to movement a unit starts by itself; the
sub-rule on queued orders says a marked unit waits the next time it sets off on an order. A unit the game gives an
order to falls between the two. The case is rare (a unit has to be marked by a command it didn't set off on, then be
given an order by the game first), and the wait is at most two frames.

## Options
- **A. Any order uses the mark** (proceeding on this): the unit waits when it sets off on the game's order, and the
  mark clears. Implementation: as built, the mark is read at every order's set-off.
- **B. Only orders from commands**: a set-off on an order the game gives neither waits nor clears the mark; the mark
  waits for an order from a command. Implementation: each order carries whether a command gave it; the set-off reads
  it.
