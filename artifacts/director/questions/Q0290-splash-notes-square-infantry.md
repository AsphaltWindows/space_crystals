# Q0290 — The Hornet's and the Rocketman's damage notes still measure a 24x24 infantry unit

- **Date**: 2026-12-16T16:14:19Z
- **Blocking**: no — proceeding on assumption: the notes are wording only; the Damage values and the shares they give stand
- **Docs**: `factions/gdo/units/hornet.md` (Attack: the Damage 45 note), `factions/gdo/units/rocketman.md` (Normal attack: the Damage 40 note), `systems/units.md > Infantry by faction`

## Question
Should the two Damage notes give the share to a round infantry unit (a near-circle 27 su across) instead of "a 24x24 infantry unit"?

## Context
Infantry are near-circles 27 su across (`systems/units.md > Infantry by faction`). The round-infantry tests measure the shares to such a circle at 8.01 for the Hornet (its note: 8 to a 24x24 infantry unit) and 7.12 for the Rocketman (its note: 7), so the numbers still hold; only the shape named is the old square's.

## Options
- **A**: The notes name the circle ("about 8 to a 27 su infantry unit", "7 to a 27 su infantry unit"). No implementation change.
- **B**: Leave them: they record how the placeholders were first derived. No implementation change.
