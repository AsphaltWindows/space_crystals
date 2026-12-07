# Q0236 — Does a new Attack order on the same target reset the damage ramp?

- **Date**: 2026-12-07T16:15:00-05:00
- **Blocking**: no — proceeding on assumption: an Attack order on the target the attack is already held on keeps the ramp (the attack doesn't leave its target); a new Attack on any other target resets it
- **Docs**: `systems/mechanics/damage_ramp.md > Rules` (the resets: "a new Attack" among the orders that end the attack; not a reset: the target staying the same through an AttackMove or Patrol)

## Question
A Demolisher has ramped up on an enemy tank, and the player right-clicks (or presses A and clicks) **the same tank** again. Does the ramp start again from ×1?

## Context
Building the damage ramp (M4). The resets list "the unit is given any other order that ends the attack (Stop, Move, a new Attack, …)". In the game as built, an Attack order on the target the unit is already attacking doesn't interrupt its attack: the sequence runs on (`systems/combat.md > Aiming`: a different command interrupts an attack aimed at *another* target). Players often click their target again (to make sure the unit is on it, or after a Shift-queued step), so the reading matters in play.

## Options
1. **Keep the ramp (the working assumption):** the attack doesn't leave its target, as with an AttackMove or Patrol that keeps it; "a new Attack" in the list means one on another target (which is also a target switch). A re-click costs nothing.
2. **Reset:** every Attack order given restarts the ramp, even on the same target. Clicking the target again throws away the ramp, which a player may do by habit.
