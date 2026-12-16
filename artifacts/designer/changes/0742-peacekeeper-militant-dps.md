# 0742 — Peacekeeper DPS = 1.5× the Militant's; Slinger missile about 4.4

- **Date**: 2026-12-16T18:20:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships` (Attack feel; Damage per shot, the Slinger (Missile) sentence); `factions/gdo/units/peacekeeper.md` and `factions/cults/units/militant.md` (timing notes); `factions/colonists/units/slinger_missile.md` (Salvo numbers)

## What changed and why
The user set the **Peacekeeper's DPS to 1.5 times the Militant's**. 1.75 was considered first and dropped: with the settled 8 vs 4 per shot, it would have left the Militant firing only about 1.14 times as often as the Peacekeeper.

The consequences:
- With 8 vs 4 per shot, the **Militant fires 4/3 as often as the Peacekeeper** (the Peacekeeper fires 3/4 as often).
- The Guard and Sabre fire faster than the Peacekeeper (Guard > Sabre > Peacekeeper), so they fit between the Peacekeeper and the Militant.
- **Slinger (Missile)** (0741): missile damage = 10/3 × 4/3 ≈ **4.4**, about 13.3 per salvo. Rounding is the user's call.

## Implementation impact
- The rate ratio is **Militant : Peacekeeper = 4 : 3**. Absolute rates are not set yet; the current placeholder timings stay until the attack-rate step sets them.
- The Slinger (Missile) missile damage is about 4.4 (the placeholder is 6). Wait for the attack-rate entry before changing it.

## Verification
- Once rates are set: over the same time, a Peacekeeper deals 1.5 times the damage of a Militant to an unarmoured target, and a Slinger (Missile) deals 2.5 times a Militant's to an unarmoured aircraft.
