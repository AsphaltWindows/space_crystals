# 1119 — Demolisher ramp: no cap

- **Date**: 2026-12-25T19:50:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/demolisher.md` (Placeholder stats: Ramp); `systems/mechanics/damage_ramp.md > Rules` (Parameters)

## What changed and why
The user confirmed the Demolisher's damage ramp has **no cap**, as the Lancer's: hits run 2, 4, 6, … for as long as the beam is held on one target. This completes 1118.

Designer arithmetic, from the first hit, before armour:

| Target HP | Time to destroy |
|---|---|
| 270 | 11.25 s |
| 500 | 15.75 s |
| 1,000 | 23.25 s |
| 2,000 | 33 s (the 45th hit does 90) |

## Implementation impact
- Ramp parameters: start 2, step 2, **no cap**.

## Verification
- A Demolisher held on a large building keeps adding 2 per hit without limit, e.g. its 30th hit does 60.
