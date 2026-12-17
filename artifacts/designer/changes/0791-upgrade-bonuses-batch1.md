# 0791 — Batch-1 weapon upgrade bonuses per level

- **Date**: 2026-12-17T03:05:00Z
- **Answers**: —
- **Docs**: Upgrades per level in `factions/gdo/units/rocketman.md`, `factions/syndicate/units/{grenadier,guard,agent}.md`, `factions/cults/units/{gunner,militant}.md`, `factions/colonists/units/{psion,legionnaire_sabre,legionnaire_rifle,slinger_rifle,slinger_missile}.md`

## What changed and why
The user reviewed the per-level weapon bonuses for batch 1 (3 levels each). Four values changed:

| Unit | Per level | At level 3 | Was |
|---|---|---|---|
| Rocketman | **+20 total area** (normal and locked missiles) | 100 → 160 | +4, set when its missile did 40 |
| Grenadier | **+15 total area** | 75 → 120 | +10 |
| Gunner | **+3** | 14 → 23 | +2 |
| Psion | **+4** | 25 → 37 | +3 |

The user confirmed these designer placeholders as they stand:
- Guard +2, Militant +1, Legionnaire (Sabre) +2, Rifle (Legionnaire and Slinger) +1, Slinger (Missile) +1 per missile;
- the Agent gets no weapon upgrades;
- armour is +1 PointArmor / +1 FullArmor per level for every non-Cults unit.

The **Peacekeeper's** bonus is awaiting the user (+1 as written, or +2). Keep +1 until a follow-up entry.

## Implementation impact
Change the four per-level values above. Everything else is unchanged.

## Verification
- After Missile Weapons level 3, a Rocketman missile does 160 in total over its 32 su blast, about 29 to a light infantry unit fully inside it.
- After Gun Tuning level 3, a Gunner hits for 23.
