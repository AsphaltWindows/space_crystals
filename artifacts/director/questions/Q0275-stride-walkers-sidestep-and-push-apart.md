# Q0275 — Do infantry stride their sidestep and their push-apart nudge?

- **Date**: 2026-12-15T14:58:51Z
- **Blocking**: no — proceeding on assumption: option 3 (as today: a constant speed, the facing kept), the two moves marked in the code until the answer.
- **Docs**: `systems/units.md > StrideMovement > Rules` (Real movement, Turning, Collisions); `systems/units.md > UnitCollision` (Friendly yielding: the one short sidestep; Units that already overlap: Idle units push apart)

## Question
An idle infantry unit makes two short moves without an order: the sidestep it takes when a moving unit of its owner asks it to make way, and the nudge that pushes it off a unit it overlaps. Under StrideMovement, does it make these moves in its stride, and does it turn to make them?

## Context
StrideMovement says the sim moves an infantry unit by its stride's steps, and that each frame it turns toward where it must go and then steps along its new facing. Today both short moves go sideways or backwards at a constant MaxSpeed and keep the unit's facing, so a unit making way glides. Implementing strides, the Director put every walk in the stride: walking a path, walking out of an exit doorway, and the moving unit's 90° contact step (the stride's step for that frame, taken sideways). These two idle moves are the only ones left. Facing is continuous in the sim and drives directional armour, so turning to make way also changes which side a unit shows.

## Options
1. **Stride, facing kept**: the moves keep their direction and the unit's facing, but advance by the stride's steps (two quick footfalls, two slow parts) instead of gliding. Small change; reads as shuffling sideways.
2. **Walk them**: the unit turns toward the move's direction at its TurnRate (1440°/s, 2 frames for a U-turn) and walks it in strides like any walk; it ends facing where it went. Small change; the unit visibly turns to make way.
3. **As today**: both stay short corrective moves at a constant speed with the facing kept, like collision handling rather than walking. No change.
