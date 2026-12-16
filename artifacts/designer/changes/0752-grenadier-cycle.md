# 0752 — Grenadier cycle 1.5 s

- **Date**: 2026-12-16T20:10:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships > Attack feel` (Anchor); `factions/syndicate/units/grenadier.md` (AttackAttributes timings)

## What changed and why
The user set the Grenadier's whole attack cycle to **1.5 s**: one grenade, 75 total over 48 su, every 1.5 s. Per target caught, that is about:

| Target | DPS |
|---|---|
| Light infantry | 4.0 |
| Heavy infantry | 9.1 |
| Anything covering the blast | 50 |

Against buildings it out-damages the Rocketman (40), which fits its raider role. Against each unit it hits much less, and it gains the most against clumps.

## Implementation impact
- **Grenadier cycle: 1.5 s** (24 frames at 16 fps). The current placeholder phases add up to 2.5 s and must change; the phase split is still to set.

## Verification
- A Grenadier attacking a building throws a grenade every 1.5 s.
- With no armour, each grenade deals 75 to a building larger than the blast.
