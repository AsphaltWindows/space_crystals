# 0764 — Infantry ranges lowered by one; Demolisher back to 8

- **Date**: 2026-12-16T22:20:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships > Base range and speed tiers > Ranges`; Range lines in `factions/gdo/units/{peacekeeper,rocketman}.md`, `factions/syndicate/units/{guard,agent,grenadier}.md`, `factions/cults/units/{militant,gunner}.md`, `factions/colonists/units/{legionnaire_rifle,slinger_rifle,slinger_missile}.md`; `factions/gdo/units/rocketman.md > Target Lock` (LockRange); `factions/cults/structures/gunworks.md > Long Barrels`; `factions/colonists/units/demolisher.md` (Range constraint, stats); `factions/colonists/units/README.md`; `factions/syndicate/units/assault_bike.md > Placeholder stats`

## What changed and why
The user was concerned about range power creep. The 0761 ladder pushed the top infantry past every turret (5–6) and most vehicles (4–6), and up to 2 grid units past their own sight. It had also forced the Demolisher and garrisons up to 9. The whole ladder moves **down by one grid unit**, keeping the 1 grid unit gaps:

| Range (grid units) | Units |
|---|---|
| 7 | Rocketman |
| 6 | Slinger (Missile) |
| 5 | Grenadier, Gunner |
| 4 | Legionnaire (Rifle), Slinger (Rifle), Guard |
| 3 | Peacekeeper, Militant |
| 2 | Agent |
| melee | Sabre, Recruit |

Values that follow from this:
- **Rocketman LockRange: 7.** It stays equal to Range (0763).
- **Gunner with Long Barrels: 6.**
- **Demolisher: back to 8** (from 9 in 0762). A Bunker Rocketman reaches 8, and a Garrison Gunner reaches 7, or 8 with Long Barrels. 8 against 8 still wins through the footprint edges (≥ 64 su against ≤ 49 su). The rule from 0762 is kept: it out-ranges every static defense not on higher ground. Firing uphill at a turret on high ground is 7 against 7 again (Q0244, accepted). Its SightRange of 8 equals its Range again.
- **Assault Bike: 6 (placeholder).** This keeps the user's rule that it is "slightly longer than the Grenadier's".

The user said "let's start with that", so the ladder may be revisited after play.

## Implementation impact
- This **supersedes the range values of 0761, the Demolisher's Range 9 from 0762, and LockRange 8 from 0763.** The rules in those entries still stand.
- The Peacekeeper and Militant go from 4 to 3, and the Agent from 3 to 2.
- Only the Rocketman and Slinger (Missile) now out-range their own sight, by 1 grid unit each; the Gunner joins them with Long Barrels.
- The Bike's MinRange question (Q0292) is still open.

## Verification
- Each unit opens fire when the gap between its centre and the target's edge reaches the table value.
- A Rocketman out-ranges a Slinger (Missile) and a Grenadier by 1 grid unit each.
- On level ground, a Demolisher burns a Bunker holding Rocketmen without taking hits, as long as it has vision.
