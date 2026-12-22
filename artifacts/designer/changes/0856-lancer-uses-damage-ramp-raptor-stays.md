# 0856 — The Lancer uses the existing Damage Ramp mechanic; the Raptor stays as designed

- **Date**: 2026-12-22T14:30:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/lancer.md` (intro, AttackAttributes); `systems/mechanics/damage_ramp.md` (header); `factions/gdo/units/raptor.md` (intro)

## What changed and why
**Lancer.** The ramping beam from 0838/0839 is the **Damage Ramp** mechanic that already exists for the Demolisher (`systems/mechanics/damage_ramp.md`). The docs already cover it; the designer missed this in 0838.
- The ramp grows with **time held** on the target, not with hit count. This **corrects 0839's implementation note** ("a count of consecutive hits").
- It **resets instantly** on a switch of target, the target leaving range, vision or the turret's arc, or the target being destroyed. This matches the user's "any break resets".
- Its parameters are RampTime and RampCap, numbers later.

**Raptor.** It **stays as designed**: guided (homing) missiles at ground and air (user). The designer's anti-vehicle striker idea is not taken.

## Implementation impact
- Build the Lancer's beam with the Demolisher's Damage Ramp implementation, with its own RampTime and RampCap (still to set). Until then, keep its current placeholder numbers.
- No change for the Raptor beyond 0852.

## Verification
A Lancer holding its beam on one target deals more per hit as time passes, the same way the Demolisher does. If the target leaves its arc for an instant, the next hit is back at the base damage.
