# 0734 — Batch-1 infantry damage per shot settled; Q0290 note wording

- **Date**: 2026-12-16T16:30:00Z
- **Answers**: Q0290
- **Docs**: `systems/units.md > Infantry relationships > Damage per shot`; Damage lines of the Peacekeeper, Guard, Agent, Gunner, Militant, Recruit, Legionnaire (Rifle), Slinger (Rifle); `factions/gdo/units/hornet.md` and `factions/gdo/units/rocketman.md` (area-damage notes)

## What changed and why
- **Settled** (user, 2026-12-16): the damage-per-shot values from 0730/0731 are now real values to playtest, in the README's sense:

  | Unit | Damage per shot |
  |---|---|
  | Gunner | 14 |
  | Legionnaire (Rifle), Slinger (Rifle) | 10 |
  | Peacekeeper, Guard | 8 |
  | Agent | 5 |
  | Militant | 4 |
  | Recruit (unaugmented) | 3 |

- **Q0290** (answered from the docs, wording only): the area-damage share notes for the Hornet (about 8) and the Rocketman (7) now say they are for a round infantry unit, a near-circle 27 su across. Both figures were first worked out for the old 24x24 square. The two shapes have about the same area (`systems/units.md > Infantry by faction`), and the Director's measured 8.01 and 7.12 confirm the figures still hold. Option A, as a doc clarification.

## Implementation impact
- None for damage values beyond 0730/0731. Only the user retunes the settled values.
- Attack timings, upgrade bonuses, and the area and Sabre/Missile damage are still placeholders.
- Q0290: no implementation change. The Damage values of 45 and 40 stand.

## Verification
- As in 0730/0731.
