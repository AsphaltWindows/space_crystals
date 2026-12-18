# Q0312 — A turn begun as a curve: walked to its end, or may it become a turn in place partway?

- **Date**: 2026-12-18T11:40:00Z
- **Blocking**: partly: the golden games' re-recording after the turn-in-place rule waits for it, so they are recorded
  once. Proceeding meanwhile on option B, as built: a curve may become a turn in place partway.
- **Docs**: `systems/units.md > StrideMovement > Rules` (Turning: the fastest sequence, its Details; A turn in place,
  once begun, is finished in place)

## Question
The rule makes the choice when a turn starts, keeps a turn in place to its end, and says a turn that starts as a curve
is still walked. Is a curve also kept to its end (the choice made once, for either kind), or may a curve become a turn
in place partway, when turning in place becomes the quicker of the two?

## Context
Measured at 32 frames a second with the rule built: a unit walking a curve sometimes stops partway and turns in place
for the rest. It never happens in the single-unit tests, one to three times in the group-move tests, and hundreds of
times in the long test games. It happens where the stride's step is short: the curve's remaining time then grows past
the turn in place's, and the choice, made again each frame while a curve is walked, switches. Example: a unit of a
group sent to a shore curves toward its spot, then at its stride's last quarter stops and turns in place.

## Options
- **A. The choice is made once, for either kind**: a curve, once begun, is walked to its end; a new order or a new
  destination chooses again. A walking unit never stops mid-curve to turn. Implementation: the curve kept as the turn in
  place is; the golden games recorded once, with it.
- **B. A curve may become a turn in place** (as built): while a curve is walked the choice is made again each frame; once
  a turn in place starts it is kept. A walking unit sometimes stops partway through a curve and turns in place.
  Implementation: none.
