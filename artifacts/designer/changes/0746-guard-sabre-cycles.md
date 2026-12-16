# 0746 — Guard cycle 0.75 s, Sabre 0.875 s

- **Date**: 2026-12-16T19:10:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships > Attack feel` (Anchor); `factions/syndicate/units/guard.md` (cycle note); `factions/colonists/units/legionnaire_sabre.md`, `factions/colonists/units/legionnaire_rifle.md` (timing notes)

## What changed and why
The user set the whole attack cycles:

| Unit | Cycle | Damage | DPS before armour |
|---|---|---|---|
| Militant | 0.625 s | 4 | 6.4 |
| Guard | **0.75 s** | 8 | about 10.7 |
| Legionnaire (Sabre) | **0.875 s** | 12 | about 13.7 |
| Peacekeeper | 1 s | 8 | 8 |

This keeps the rate order Militant > Guard > Sabre > Peacekeeper, and the Sabre keeps the highest DPS of these units. For reference, the user compared StarCraft 1's Marine: 6 per 0.63 s, or about 0.31 s with Stim Pack.

## Implementation impact
- **Guard cycle: 0.75 s** (12 frames at 16 fps). Its current placeholder phases add up to 1.5 s and must change. Its phase split is still to set: less Reload, more Cooldown than the Peacekeeper.
- **Sabre cycle: 0.875 s** (14 frames at 16 fps). Its phase split is still to set.
- New constraint: the **Legionnaire (Rifle)**'s cycle must be longer than 0.9375 s.

## Verification
- An unupgraded Guard on an unarmoured dummy deals 8 every 0.75 s.
- A Sabre Legionnaire deals 12 every 0.875 s.
