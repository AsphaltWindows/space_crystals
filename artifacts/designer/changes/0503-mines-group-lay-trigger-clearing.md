# 0503 — Mines: group Lay Mine by the magic box; trigger by centre; hard to clear

- **Date**: 2026-11-29T10:35:00-05:00
- **Answers**: Q0210
- **Docs**:
  - `factions/gdo/units/twister.md > Mines` (Lay Mine group rule, Trigger, placeholder stats)
  - `systems/controls/commands.md > Group Destinations (Magic Box)`

## What changed and why
The user's decisions:
1. **A group's Lay Mine follows the magic box.** Every selected Twister with a mine lays one.
   - **Click outside the box:** each lays at the click point plus its own offset, so the mines keep the group's shape.
   - **Click inside the box:** they converge as a Move does. Each lays its mine **where it stops**, as close as the crowd lets it get, by the MovingToLocation stop rule. The mines end up around the point, not stacked.
   - Twisters with no mine don't take part.
2. **Trigger: option (a), as built.** A unit enters the activation radius when its **centre** comes within it.
3. **Clearing: option (a), keep it.** Mines are intended to be hard to clear: about 80 grenades per mine at armour 12/12. The numbers will be tuned only in the final pass.

## Implementation impact
- **Point 1 changes:** Lay Mine is resolved per Twister by the magic box, with the destinations stored at the click as for Move. Converging Twisters lay at their stop point, not at the clicked point.
- **Points 2 and 3:** no change.

## Verification
1. Line up three Twisters and Lay Mine well ahead of them. Three mines appear in a line with the same spacing.
2. Lay Mine on a point among the group. They cluster, and each lays where it stops. There is no stacked pile.
3. A Grenadier needs about 80 grenades to clear one mine.
