# 0647 — Shrine energy regeneration also affects Prayer-mobiles

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/cults/structures/shrine.md > Abilities` (table), intro, Placeholder stats
  - `factions/cults/units/prayer_mobile.md` (Placeholder stats note)

## What changed and why
The user: the Shrine's energy regeneration ability affects own **Disciples and Prayer-mobiles**, but **not other Shrines**. (Previously Disciples only.) The ability's name and its Temple unlock follow in the next entry.

## Implementation impact
- Prayer-mobiles whose centre is in the circle at the cast get +1 energy/s for 20 s (same buff, same no-stacking/recast rules). Shrines are never affected.

## Verification
- Cast it over a Disciple and a Prayer-mobile: both regenerate energy faster for 20 s; another Shrine inside the circle does not.
