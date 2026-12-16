# 0743 — Peacekeeper DPS = 1.25× the Militant's (replaces 1.5× from 0742)

- **Date**: 2026-12-16T18:30:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships` (Attack feel; Damage per shot, the Slinger (Missile) sentence); `factions/gdo/units/peacekeeper.md`, `factions/cults/units/militant.md` (timing notes); `factions/colonists/units/slinger_missile.md` (Salvo numbers)

## What changed and why
The user lowered the ratio to **Peacekeeper DPS = 1.25 times the Militant's**. This **replaces 1.5 from 0742**. The goal is to keep the Militant clearly faster-firing.

The consequences:
- With 8 vs 4 per shot, the **Militant fires 1.6 times as often as the Peacekeeper**.
- The Guard and Sabre fit between the two: Militant > Guard > Sabre > Peacekeeper.
- **Slinger (Missile)**: missile damage = 10/3 × 1.6 ≈ **5.3**, about 16 per salvo. Rounding is the user's call.

## Implementation impact
- The rate ratio is **Militant : Peacekeeper = 8 : 5**.
- Absolute rates will come in a later entry; keep the placeholder timings until then.
- Don't apply 0742's 4.4 for the Slinger missile.

## Verification
- Once rates are set: a Peacekeeper deals 1.25 times a Militant's damage per second to an unarmoured target.
