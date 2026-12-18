# Q0308 — Start jitter: which orders count as given by the player?

- **Date**: 2026-12-18T08:14:00Z
- **Blocking**: no. Proceeding on option A: every order given by a command (a person's or a computer player's) that
  makes an infantry unit set off now waits the jitter; an order the unit reaches later in its queue doesn't.
- **Docs**: `systems/units.md > StrideMovement > Rules` (Start jitter)

## Question
Which orders get the start jitter of 0, 1 or 2 frames?
1. Do a computer player's orders get it, as a person's do?
2. Does a Shift-queued order get it when the unit reaches it and sets off on it, or only an order that makes the unit
   set off at once?

## Context
The start jitter is next after the move to 32 frames a second. The rule gives it to orders given by the player, and
not to movement a unit starts by itself (chasing a target it acquired). Two cases are not covered:
- A computer player gives its units orders through the same commands as a person, and it also sends groups together.
- A Shift-queued order is given by the player, but the unit sets off on it later, when it finishes the order before.
  Units of a group reach their queued orders at different frames anyway, except when they finish together (a group
  told to Hold, then Shift-Move, for example).

A unit sent by its building to the rally point is movement it starts by itself, so it gets no jitter.

## Options
- **A. Commands from any player; only orders that set the unit off at once** (proceeding on this): a computer player's
  orders wait as a person's do; a queued order doesn't wait when the unit reaches it. Implementation: the delay is
  drawn when a command makes a unit set off.
- **B. As A, and each queued order waits too** when the unit sets off on it. Implementation: the delay is also drawn
  when a unit moves to its next queued order.
- **C. A person's commands only**: a computer player's units set off at once, in lockstep when ordered together.
  Implementation: the delay depends on who gave the command; the computer players' games change less.
