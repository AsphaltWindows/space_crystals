# 0585 — Shield Regeneration Aura mechanic; the Shield Battery's field covers ground units and buildings only

- **Date**: 2026-12-12T18:00:00Z
- **Answers**: —
- **Docs**: `systems/mechanics/shield_regeneration_aura.md` (new); `factions/colonists/units/shield_battery.md > Regeneration Field`, Placeholder stats; `systems/combat.md > ShieldRegenRate`; `systems/mechanics/stasis.md` (aura example); `factions/colonists/units/README.md`; `README.md`

## What changed and why
- The Shield Battery's passive Regeneration Field rules move into a **new mechanic, Shield Regeneration Aura**. A second user is coming: the Colonists carrier (in design) gets an aura for own air units. The rules are unchanged by the move:
  - passive, free and always on;
  - the object's centre must be inside the radius;
  - a flat bonus;
  - off while the source is disabled or in stasis.
  - Per source: who it affects, the bonus, and the radius.
- **Auras don't stack** (user), including across different sources: one bonus at most, the largest.
- **The Shield Battery's field now affects own ground units and buildings only** (user). This replaces "all units, ground and air, and buildings" from 0576/0577. Air units will be the carrier's job.

## Implementation impact
- Own **aircraft** no longer get +2/s from a Shield Battery.
- If the aura is implemented per unit, factor it into a shared aura (who / bonus / radius); the carrier will reuse it.
- Placeholders unchanged: +2/s, radius 5 GU.

## Verification
- A damaged own Talon parked by a Shield Battery regenerates at 4/s; a damaged ground unit or own building by it at 6/s.
- Two Batteries together: still +2/s.
