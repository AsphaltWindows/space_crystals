# 0731 — Guard damage per shot = Peacekeeper's, fires faster

- **Date**: 2026-12-16T07:15:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/guard.md` (Attack profile; AttackAttributes Damage, AimDuration note, cycle note); `systems/units.md > Infantry relationships` (The Guard; Attack feel; Damage per shot)

## What changed and why
The user raised the Guard's damage per shot from 7 (0730) to **8**, the same as the Peacekeeper's. The Guard **fires faster** than the Peacekeeper instead. This replaces the earlier ordering "burst per shot Peacekeeper > Guard" (2026-12-15). The old value of 18 was a leftover placeholder from when the Guard's attack changed from rapid fire to fewer, bigger hits.

Damage per shot is now: Gunner 14 > Legionnaire (Rifle) = Slinger (Rifle) 10 > Peacekeeper = Guard 8 > Agent 5 > Militant 4 > Recruit 3.

## Implementation impact
- Guard Damage is **8** (replaces 7 from 0730; 18 before that). It is not marked settled.
- The Guard's placeholder timings are still waiting for the attack-rate step. That step must make the Guard fire faster than the Peacekeeper and give it more DPS than the Legionnaire (Rifle). It also keeps the Guard less microable than the Peacekeeper (less Reload, more Cooldown).

## Verification
- An unupgraded Guard hits an unupgraded Militant for 8, and a Peacekeeper (armour 1) for 7.
