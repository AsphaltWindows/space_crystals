# 0744 — Slinger (Missile): 5 per missile

- **Date**: 2026-12-16T18:40:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/slinger_missile.md` (Salvo numbers; Damage; Upgrades per level); `systems/units.md > Infantry relationships > Damage per shot`

## What changed and why
From 0743, the derived missile damage was about 5.3. The user rounded it to **5 per missile**, which makes **15 per salvo**. At about the Peacekeeper's rate, that gives about **2.3 times the Militant's DPS**.

## Implementation impact
- Slinger (Missile) Damage changes from **6 to 5 per missile**. HitCount stays 3.
- The cycle should match the Peacekeeper's once the attack-rate step sets it. Until then, keep the placeholder timings.
- Upgrade +1 per missile (placeholder) now gives 15 → 18 per salvo.

## Verification
- A salvo on an unarmoured aircraft deals 15.
- Against PointArmor 1, a salvo deals 12.
