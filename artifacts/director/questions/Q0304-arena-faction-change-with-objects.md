# Q0304 — What happens to a side's placed objects when its faction changes in the Arena's setup?

- **Date**: 2026-12-17T09:55:00Z
- **Blocking**: no. Proceeding on: changing a side's faction removes that side's placed objects (and its research) in the same step, which Undo brings back.
- **Docs**: `core/arena.md > Setup` (Two sides, Placement by hand, What can be placed)

## Question
In the Arena's setup, when the player changes a side's faction while that side has objects placed, what happens to them?

## Context
`core/arena.md > Setup` gives each side a faction and lets the player place that side's units and defensive structures. A side's objects must be of its faction (the setup's validation refuses others). The design doesn't say what changing the faction does to what is already placed. The setup screen keeps one undo history for the ground and the objects.

## Options
- **A. Clear them** (as being built): the side's objects and research go in the same step as the change; Undo brings back the faction and everything with it.
- **B. Refuse the change** while the side has objects: the status line says to remove them first.
- **C. Keep them**, shown as problems until removed; Start stays disabled while any remain.
