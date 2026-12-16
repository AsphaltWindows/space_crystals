# 0730 — Batch-1 infantry damage per shot

- **Date**: 2026-12-16T07:00:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships > Damage per shot` (new); Damage lines in `factions/gdo/units/peacekeeper.md`, `factions/syndicate/units/guard.md`, `factions/syndicate/units/agent.md`, `factions/cults/units/gunner.md`, `factions/cults/units/militant.md`, `factions/cults/units/recruit.md`, `factions/colonists/units/legionnaire_rifle.md`, `factions/colonists/units/slinger_rifle.md`; the cycle notes under the Guard's and Agent's attacks

## What changed and why
Numbers pass, batch 1. The user gave damage per shot for the single-target infantry weapons (before upgrades and armour):

| Unit | Damage | Was |
|---|---|---|
| Gunner | 14 | 16 |
| Legionnaire (Rifle), Slinger (Rifle) | 10 | 10 |
| Peacekeeper | 8 | 10 |
| Guard | 7 | 18 |
| Agent | 5 | 5 |
| Militant | 4 | 4 |
| Recruit (unaugmented) | 3 | 3 |

This matches the earlier burst orderings (Legionnaire (Rifle) > Guard; Peacekeeper > Guard > Militant). Against armour 1 (Peacekeeper, Guard), each hit loses 1, which hurts the Militant and Recruit most.

## Implementation impact
- Set these Damage values. They are user values but **not marked settled** yet.
- **The Guard's placeholder timings no longer fit.** At 7 damage per 24 frames, its DPS is below the Legionnaire (Rifle)'s, but the design needs Guard DPS > Rifle DPS. Attack rates (timings) are the next numbers-pass step and will be published separately. Until then, keep the current placeholder timings.
- The Agent's note "a third of a Guard's DPS" is removed.
- Not yet set: Rocketman and Grenadier area damage, Legionnaire (Sabre), Slinger (Missile). Upgrade per-level bonuses are unchanged (still placeholders).

## Verification
- Point an unupgraded Peacekeeper at an unupgraded Militant: each hit takes 8 HP (45 HP → dead in 6 hits).
- Point a Militant at a Peacekeeper (armour 1): each hit takes 3 HP.
- Point a Gunner at a Guard (armour 1): each hit takes 13 HP.
- Point a Guard at a Rifle Legionnaire: 7 per hit comes off Shields first (15), then HP.
