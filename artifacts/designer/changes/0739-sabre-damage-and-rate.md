# 0739 — Legionnaire (Sabre): 12 per hit; attack rate between Peacekeeper and Guard

- **Date**: 2026-12-16T17:45:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/legionnaire_sabre.md` (AttackAttributes: Damage, timing note); `systems/units.md > Infantry relationships` (Damage per shot; Attack feel)

## What changed and why
The user set the Sabre at **12 damage per hit**, down from 15. The swings are **not too slow**: the Sabre's attack rate is **a little faster than the Peacekeeper's and a little slower than the Guard's**.

This adds a new attack-rate ordering: **Guard > Legionnaire (Sabre) > Peacekeeper**. With 12 per hit against the Guard's 8 at a slightly lower rate, the Sabre keeps the highest DPS of these units, as designed.

Single-target damage per shot is now: Gunner 14 > Sabre 12 > Rifle 10 > Peacekeeper = Guard 8 > Agent 5 > Militant 4 > Recruit 3. The Sabre's 12 is not marked settled yet; the others are.

## Implementation impact
- Sabre Damage changes from **15 to 12**.
- The timings are still placeholders. The attack-rate step must satisfy Guard rate > Sabre rate > Peacekeeper rate.
- The upgrade bonus (+2 per level) is still a placeholder.

## Verification
- A Sabre Legionnaire hits a Militant for 12, and a Peacekeeper or Guard for 11.
