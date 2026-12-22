# 0873 — Raptor missile burst: 40 damage over 24 su

- **Date**: 2026-12-22T19:50:00Z
- **Answers**: Q0317
- **Docs**: `factions/gdo/units/raptor.md` (AttackAttributes TargetType; placeholder stats Attack); `systems/units.md > Light vehicle relationships > Damage`

## What changed and why
The user set the Raptor's homing area burst (0866) to **40 total damage over a 24 su radius**. That's about 12.7 to a light infantry unit fully inside (designer arithmetic).

It is smaller and weaker than the Rocketman's 100 over 32 su, since the Raptor's missiles always home and the Rocketman's normal missiles can be dodged.

## Implementation impact
- Raptor missile: AoE burst on its target, Damage 40, AoERadius 24 su (was Damage 14, single target).
- The burst's domain follows what it was fired at (0866 designer reading).
- Timings unchanged (one missile every 2 s, placeholder).

## Verification
1. A Raptor missile hitting a light infantry unit in a tight clump also damages neighbours within 24 su of the burst.
2. A lone light infantry unit hit squarely takes about 12.7 before armour.
