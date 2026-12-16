# 0748 — Gunner cycle 1.625 s

- **Date**: 2026-12-16T19:35:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships > Attack feel` (Anchor); `factions/cults/units/gunner.md` (timing note)

## What changed and why
The user set the Gunner's whole attack cycle to **1.625 s**.

| | Paper DPS | Against armour 1 |
|---|---|---|
| Gunner (14 per shot) | about 8.6 | 8 |
| Militant, for comparison | 6.4 | 4.8 |

Its real DPS is lower than the paper figure because of overkill and re-aiming, as designed. The user briefly considered lowering the Rifle's damage to 9 and then kept it at 10, so nothing changed there.

## Implementation impact
- **Gunner cycle: 1.625 s** (26 frames at 16 fps).
- The phase split is still to set, with a relatively long Aim. Its Firing phase is at least long enough that a walking infantry unit can step off the spot (Q0126).

## Verification
- An unupgraded Gunner on an unarmoured dummy deals 14 every 1.625 s.
