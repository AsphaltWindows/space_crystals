# 0736 — Grenadier area damage: 75 over 48 su

- **Date**: 2026-12-16T17:15:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/grenadier.md` (AttackAttributes: Damage, AoE radius); `systems/units.md > Infantry relationships > Area damage per shot`

## What changed and why
The user set the Grenadier's grenade to **75 total Damage over an AoERadius of 48 su** (0.75 GU). This keeps the earlier orderings: **less per unit than the Rocketman**, and a **larger blast**. The 48 su circle covers 2.25 times the area of the Rocketman's 32 su.

Per grenade, before armour:

| Target | Damage | Hits to kill (unupgraded) |
|---|---|---|
| Light infantry, fully inside | about 6 | Militant, Recruit, Gunner 8; Rocketman 10; Peacekeeper 16 |
| Heavy infantry, fully inside | about 14 | Legionnaire, Slinger 7 (before Shield regeneration); Agent, Grenadier 8; Guard 10 |
| Anything covering the whole blast | 75 | — |

The total is below the Rocketman's 100, so the Grenadier also hits buildings less per shot. The values are not marked settled.

## Implementation impact
- Grenadier normal-grenade Damage changes from **100 to 75**, and the AoE radius from **40 to 48 su**.
- The EMP Grenade is unchanged; it does no damage.
- Timings and the upgrade bonus (+10 per level) are still placeholders.

## Verification
- A grenade bursting with one Militant fully inside takes about 6 HP off it. A clump of Militants inside the 48 su circle each take about 6.
- A grenade on a building larger than the circle deals 75 before armour.
