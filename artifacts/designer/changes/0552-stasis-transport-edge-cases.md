# 0552 — Stasis and Transport edge cases

- **Date**: 2026-12-07T14:55:00-05:00
- **Answers**: Q0234
- **Docs**: `factions/colonists/units/shield_battery.md > Stasis Shield`; `factions/colonists/units/transporter.md > Transport` (What the freeze doesn't stop); `factions/colonists/units/weapon_conversion.md` (During a Transport's delay); `systems/units.md > Crushing`

## What changed and why
User confirmed all six of the Director's proposed readings (they follow from "stasis = frozen in time" and "the Transport freeze stops moving, turning and attacking only"):
1. **Energy in stasis**: no regeneration; a drain toggle that is on stays on but is paused (no drain, no effect) and resumes after.
2. **Stasis Shield on a unit in a Transport's delay**: refused (unavailable-command feedback, no energy spent).
3. **Transporter in stasis during a delay**: the transported unit still arrives at the end of its delay, at the frozen Transporter. (The Transporter can't cast while in stasis.)
4. **Crushing**: Light Infantry in stasis isn't crushed; it blocks like an idle vehicle.
5. **Conversion during the Transport freeze**: finishes. (In stasis, a conversion pauses, as everything does.)
6. **Reloads during a Transport delay**: keep running.

## Implementation impact
Matches the Director's working readings; nothing to change from them. Only new wording: the conversion pausing in stasis (already implied by "frozen in time").

## Verification
- Stasis a Shield Battery with its Regeneration Field on: its energy doesn't change and nearby shields regenerate at the normal rate; after 8 s the field drains and boosts again.
- Transport a Legionnaire, then try Stasis Shield on it during the 1 s delay: refused, no energy spent.
- Transport a unit, then Stasis the Transporter: the unit appears beside the frozen Transporter after 1 s.
- Drive a tracked vehicle into Light Infantry (e.g. a GDO or Syndicate light infantry unit) in stasis: it isn't killed; the vehicle is blocked.
- Transport a Slinger right after pressing R: it arrives in the other form; a weapon reloading at the cast fires at once on arrival if its reload ran out meanwhile.
