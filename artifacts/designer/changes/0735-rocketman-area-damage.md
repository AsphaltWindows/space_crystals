# 0735 — Rocketman area damage: 100 over 32 su; area weapons set per light infantry unit

- **Date**: 2026-12-16T17:00:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships > Area damage per shot` (new) and `> Damage per shot` (the "not yet given" list); `factions/gdo/units/rocketman.md` (Placeholder stats: Normal attack)

## What changed and why
**Method** (user, 2026-12-16): an area weapon is set by **what one light infantry unit fully inside the blast takes**, so it compares directly with the single-target values. The total Damage follows from that and the radius, through the existing share rule (`systems/combat.md > AoEDamage`). A heavy infantry unit covers about 2.3 times the area of a light one, so it takes about 2.3 times the share.

**Rocketman**: the user first set **20 to a light infantry unit** with an **AoERadius of 32 su**, about 112 in total. After seeing what that meant for heavy infantry (about 46 per hit) and for anything covering the whole blast (all 112), the user **scaled the total down to 100**.

Result per missile, before armour:

| Target | Damage | Hits to kill (unupgraded) |
|---|---|---|
| Light infantry, fully inside | about 18 | Militant, Recruit, Gunner 3; Rocketman 4; Peacekeeper 5 |
| Heavy infantry, fully inside | about 41 | Legionnaire, Slinger, Agent, Grenadier 3; Guard 3 (just) |
| Anything covering the whole blast | 100 | — |

The values are not marked settled.

## Implementation impact
- Rocketman normal-attack Damage changes from **40 to 100** total. The AoERadius stays **32 su** and is now a user value.
- Target Lock missiles use the same Damage (unchanged rule), so they also become 100.
- Timings are still placeholders, so the rate is 50 total area damage per second until the attack-rate step.
- The upgrade bonus (+4 per level, Missile Weapons) is still a placeholder.

## Verification
- A Rocketman missile bursting with a Militant fully inside the circle takes about 18 HP off it. Three missiles kill it.
- A missile on a Legionnaire takes 15 Shields and about 26 HP.
- A missile on a building larger than the circle deals 100 before armour.
