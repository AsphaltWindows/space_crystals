# 0741 — Slinger (Missile): 3 missiles, Peacekeeper's rate, 2.5× Militant DPS

- **Date**: 2026-12-16T18:05:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/slinger_missile.md` (AttackAttributes: Salvo numbers); `systems/units.md > Infantry relationships > Damage per shot`

## What changed and why
The user decided not to defer the Slinger (Missile) after all, so this **replaces 0740**.

The salvo is now defined as:
- **3 missiles per salvo**.
- A salvo **about as often as the Peacekeeper fires**.
- DPS of **about 2.5 times the Militant's**, before armour.

The damage per missile follows from these. For 3 × missile damage × the Peacekeeper's rate to equal 2.5 × 4 × the Militant's rate, missile damage = 10/3 × (Militant's rate ÷ Peacekeeper's rate). For example, if the Militant fires twice as often as the Peacekeeper, it is about 6.7 per missile. This will be pinned down in the attack-rate step.

## Implementation impact
- HitCount stays 3.
- The Slinger's cycle length should be about the Peacekeeper's.
- Damage per missile stays at the current placeholder until the attack-rate step sets the Militant's and Peacekeeper's rates. A later entry will give the value.

## Verification
- With the final rates, a Slinger (Missile) should fire salvos at about a Peacekeeper's rate. Against an unarmoured aircraft, it should deal about 2.5 times the damage per second of a Militant.
