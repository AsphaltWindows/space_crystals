# 0816 — Basic infantry and the Rocketman see 7

- **Date**: 2026-12-17T07:45:00Z
- **Answers**: —
- **Docs**: SightRange in `factions/gdo/units/{peacekeeper,rocketman}.md`, `factions/syndicate/units/{guard,agent,grenadier}.md`, `factions/cults/units/{militant,gunner,recruit}.md`, `factions/colonists/units/{legionnaire_rifle,legionnaire_sabre,slinger_missile}.md` (the Slinger (Rifle) shares it); `factions/cults/structures/gunworks.md > Long Barrels`; `systems/units.md > Infantry relationships > Base range and speed tiers`

## What changed and why
The user raised **SightRange to 7 grid units** for all basic infantry and the Rocketman:
- Peacekeeper, Guard, Agent, Grenadier, Militant, Gunner, Recruit, Legionnaire (both forms), Slinger (both forms): from 5;
- Rocketman: from 6.

With this, no batch-1 infantry out-ranges its own sight. The Rocketman's Range of 7 equals its sight, and the Gunner with Long Barrels (6) sees its targets.

**Not changed:** the Field Engineer, Drone Operator, Disciple (6), Psion (7), the Drone and all vehicles, aircraft and structures.

## Implementation impact
SightRange changes from 5 to 7 for the units listed, and from 6 to 7 for the Rocketman. Fog of war reveals more around infantry. **Acquisition reach widens too.** It is the larger of base sight − 1 and weapon Range (systems/controls/behaviors.md > Acquisition reach), so it goes from 4 to **6 grid units** for these units. Idle and attack-moving infantry will therefore notice, and walk toward, enemies 6 grid units away. For example, a Peacekeeper with Range 3 now engages an enemy 6 away instead of 4.

## Verification
- A lone Peacekeeper reveals 7 grid units around itself.
- A lone Rocketman can see and fire at an enemy 7 grid units away.
