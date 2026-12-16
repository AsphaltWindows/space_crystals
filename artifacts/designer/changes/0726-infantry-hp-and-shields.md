# 0726 — Infantry HP and Shields set by the user

- **Date**: 2026-12-16T05:30:01Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships > Toughness`; `factions/gdo/units/peacekeeper.md`; `factions/syndicate/units/agent.md`, `grenadier.md`, `guard.md`; `factions/colonists/units/legionnaire_sabre.md`, `legionnaire_rifle.md`, `slinger_missile.md` (MaxHP, MaxShields)

## What changed and why
The user set the HP values and the Colonists' Shields. Units shouldn't just be given a lot of Shields.

| Unit | MaxHP | MaxShields | Was |
|---|---|---|---|
| Peacekeeper | **75** | — | 50 |
| Agent | **100** | — | 75 |
| Grenadier | **100** | — | 70 |
| Guard | **120** | — | 80 |
| Legionnaire (both forms) | **80** | **15** | 70 + 10 |
| Slinger (both forms) | **80** | **15** | 40 + 20 |

**HP chain**: Guard 120 > Agent = Grenadier 100 > Legionnaire = Slinger 80 (+15 Shields) > Peacekeeper 75 (armour 1) > Rocketman 50–55 > Recruit = Militant = Gunner 45.

Armour is unchanged from 0725. These values are **not marked settled**; only the Cults infantry's 45 HP / 0 armour is.

## Implementation impact
Update the six units' MaxHP and the Colonists' MaxShields as in the table. The Slinger is no longer frailer than the Legionnaire: they're equal. No rule changes.

## Verification
In game, the HP bars match the table. A fresh Legionnaire or Slinger shows 15 Shields over 80 HP.
