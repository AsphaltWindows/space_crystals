# 0946 — Mine PointArmor 8; stock, purchase and laying times kept

- **Date**: 2026-12-24T00:40:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/twister.md > Mines` (Stock), `> Research upgrades`, `> Placeholder stats` (mine armour, "Hard to clear"); `factions/gdo/structures/advanced_mechanics.md > Advanced Minelaying`

## What changed and why
- **Mine PointArmor 8** (user: "12 base point armor may actually be too much"; was 12). FullArmor is now **about 3.6** by the area rule. **This replaces 12 and 5.4 from 0945.**
- **Advanced Minelaying: +4 PointArmor**, now 8 → 12, which makes FullArmor about 5.4.
- **Kept**: a stock of 3, starting full; 5 s per purchase; laying 1 s, stopped.

Designer arithmetic for clearing a mine (40 HP) once it is detected:
- the Peacekeeper's and Guard's 8 do the minimum 0.5;
- the Gunner's 14 does 6, so 7 shots;
- a Grenadier's grenade does the minimum 0.5;
- a Rocketman missile does about 4.4, so about 10 missiles.

## Implementation impact
The mine's PointArmor is 8, or 12 with Advanced Minelaying.

## Verification
- A Gunner kills a detected mine in 7 shots.
- A Peacekeeper's shot does 0.5 to it.
