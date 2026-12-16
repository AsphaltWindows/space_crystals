# 0728 — What "settled" means; infantry toughness values settled

- **Date**: 2026-12-16T05:32:36Z
- **Answers**: —
- **Docs**: `design/README.md` (Numbers are placeholders: What "settled" means); `systems/units.md > Infantry relationships > Toughness`; MaxHP, MaxShields and armour in `factions/gdo/units/peacekeeper.md`, `rocketman.md` (armour only), `factions/syndicate/units/agent.md`, `grenadier.md`, `guard.md`, `factions/colonists/units/legionnaire_sabre.md`, `legionnaire_rifle.md`, `slinger_missile.md`

## What changed and why
The user defined **settled**. A settled number is a **real value, to be playtested for what it is** (for balance). It is not a stand-in used only to check that the mechanics work, as earlier numbers were. Playtesting may still lead the user to change it; nobody else retunes it.

**Now settled** (values from 0725/0726):

| Unit | HP | Shields | Armour (Point / Full) |
|---|---|---|---|
| Peacekeeper | 75 | — | 1 / 1 |
| Guard | 120 | — | 1 / 1 |
| Agent | 100 | — | 0 / 0 |
| Grenadier | 100 | — | 0 / 0 |
| Legionnaire (both forms) | 80 | 15 | 0 / 0 |
| Slinger (both forms) | 80 | 15 | 0 / 0 |
| Rocketman | — | — | 0 / 0 |

The Recruit, Militant and Gunner (45 HP, 0 / 0) were already settled. The **Rocketman's HP stays a range**, 50–55 (60 at most); 55 is the designer's pick and is not settled.

## Implementation impact
None beyond 0725/0726's values. From now on, treat these as balance values in playtests and report how they play. Don't change them to make a test pass; raise a question instead.

## Verification
—
