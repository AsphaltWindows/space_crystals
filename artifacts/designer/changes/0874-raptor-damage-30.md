# 0874 — Raptor burst damage 30 (replaces 0873's 40); fires a little more often

- **Date**: 2026-12-22T20:05:00Z
- **Answers**: — (refines Q0317's answer)
- **Docs**: `factions/gdo/units/raptor.md` (AttackAttributes TargetType; placeholder stats Attack); `systems/units.md > Light vehicle relationships > Damage`

## What changed and why
The user lowered the Raptor's burst from 40 (0873) to **30 damage**. The radius stays **24 su**. That's about 9.5 to a light infantry unit fully inside.

The Raptor will also **fire a little more often** than its current one missile every 2 s. The exact cycle follows in the next entry.

## Implementation impact
- Raptor missile Damage 40 → 30. AoERadius 24 su as in 0873.
- Timings unchanged for now.

## Verification
A lone light infantry unit hit squarely by a Raptor missile takes about 9.5 before armour.
