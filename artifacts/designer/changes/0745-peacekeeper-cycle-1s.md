# 0745 — Attack-rate anchor: Peacekeeper cycle 1 s; Militant 0.625 s

- **Date**: 2026-12-16T18:55:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships > Attack feel` (Anchor); timing notes in `factions/gdo/units/peacekeeper.md`, `factions/cults/units/militant.md`, `factions/colonists/units/slinger_missile.md`

## What changed and why
The user set the **Peacekeeper's whole attack cycle to 1 s** (Aim + Firing + Cooldown + Reload). This anchors the rates from 0743 and 0744:

| Unit | Cycle | DPS before armour |
|---|---|---|
| Peacekeeper | 1 s | 8 |
| Militant | 0.625 s (fires 1.6 times as often) | 6.4 |
| Slinger (Missile) | about 1 s | 15 (2.3 times the Militant's) |
| Guard, Legionnaire (Sabre) | between 0.625 s and 1 s; the Guard's shorter | — |

For reference, the user compared StarCraft 1 figures: the Dragoon fires 20 per 1.26 s and the Hydralisk 10 per 0.63 s.

## Implementation impact
- **Peacekeeper cycle: 1 s = 16 frames at 16 fps** (32 at 32 fps). The phase split is still to set; most of it must be Reload.
- **Militant cycle: 0.625 s = 10 frames at 16 fps** (20 at 32 fps).
- **Slinger (Missile) cycle: about 1 s.**
- Until the phase splits are given, the Director may apply these cycle lengths by scaling the current placeholder phases proportionally, or wait for the per-phase entry.
- The Guard, Sabre, Rifle and the others come in later entries.

## Verification
- An unupgraded Peacekeeper attacking a dummy with no armour deals 8 damage per second.
- A Militant deals 4 every 0.625 s.
