# 0761 — Batch-1 infantry ranges

- **Date**: 2026-12-16T21:40:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships > Base range and speed tiers > Ranges` (new); Range lines in `factions/gdo/units/{peacekeeper,rocketman}.md`, `factions/syndicate/units/{guard,agent,grenadier}.md`, `factions/cults/units/{militant,gunner}.md`, `factions/colonists/units/{legionnaire_rifle,slinger_rifle,slinger_missile}.md`; `factions/cults/structures/gunworks.md > Long Barrels`; `factions/syndicate/units/assault_bike.md > Placeholder stats` (note only)

## What changed and why
The user set a value for each range tier. The tiers are one grid unit apart. Ranges are measured from the attacker's centre to the target's edge, as before:

| Range (grid units) | Units |
|---|---|
| 8 | Rocketman |
| 7 | Slinger (Missile) |
| 6 | Grenadier, Gunner |
| 5 | Legionnaire (Rifle), Slinger (Rifle), Guard |
| 4 | Peacekeeper, Militant |
| 3 | Agent |
| melee | Legionnaire (Sabre), Recruit |

The Gunner's Long Barrels one-off still adds +1, so it now goes from 6 to 7, or 8 inside a Garrison or Bastion.

## Implementation impact
- Changed: Rocketman 6 → 8, Slinger (Missile) 4 → 7, Grenadier 4 → 6, Gunner 5 → 6, Guard 3 → 5, Legionnaire (Rifle) 4 → 5, Slinger (Rifle) 4 → 5, Agent 2 → 3. The Peacekeeper and Militant stay at 4.
- MinRanges are unchanged (Rocketman 2, Gunner 2). They are still placeholders.
- SightRange is still 5 (6 for the Rocketman), so the Grenadier, Gunner, Slinger (Missile) and Rocketman can now fire beyond their own sight and need other vision for their longest shots. This is a consequence of the new ranges, not a new rule.
- **Open, not changed:**
  - The Rocketman's LockRange (7, placeholder) is now shorter than its Range, against the doc's "a bit longer". Keep 7 until the Designer answers.
  - The Assault Bike's Range (5, placeholder) no longer meets "slightly longer than the Grenadier's". Keep 5 until the Designer answers (Q0292 is also open on the Bike).

## Verification
- Order each unit to attack a stationary enemy infantry unit with vision provided. It should stop and fire when the gap between its centre and the target's edge reaches the table value.
- A Rocketman out-ranges a Slinger (Missile) firing at air, by 1 grid unit.
- A Gunner with Long Barrels fires from 7 grid units.
