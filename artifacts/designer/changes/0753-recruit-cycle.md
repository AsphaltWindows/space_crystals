# 0753 — Recruit cycle 0.75 s

- **Date**: 2026-12-16T20:20:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships > Attack feel` (Anchor); `factions/cults/units/recruit.md` (AttackAttributes timing note)

## What changed and why
The user set the Recruit's unaugmented melee cycle to **0.75 s**, "as a starting point". That gives:

| | Damage per hit | Attack speed | DPS |
|---|---|---|---|
| Unaugmented | 3 | — | about 4 |
| Fully augmented (Constitution and Metabolism both at Level 3) | 7 | +60% | about 14.9 |

This finishes the whole-cycle pass for the batch-1 infantry:

| Unit | Cycle |
|---|---|
| Militant | 0.625 s |
| Guard | 0.75 s |
| Recruit | 0.75 s |
| Sabre | 0.875 s |
| Agent | 0.875 s |
| Peacekeeper | 1 s |
| Slinger (Missile) | about 1 s |
| Rifle | 1.25 s |
| Gunner | 1.5 s |
| Grenadier | 1.5 s |
| Rocketman | 2.5 s |

## Implementation impact
- **Recruit cycle: 0.75 s** (12 frames at 16 fps), unaugmented. Augmentation's attack speed applies on top, as before (`systems/combat.md > AttackSpeed`). The phase split is still to set.
- The phase splits for every batch-1 unit come next.

## Verification
- An unaugmented Recruit attacking an unarmoured dummy deals 3 every 0.75 s.
