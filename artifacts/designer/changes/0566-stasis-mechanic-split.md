# 0566 — Stasis moved to its own mechanic doc

- **Date**: 2026-12-11T10:00:00-05:00
- **Answers**: —
- **Docs**: `systems/mechanics/stasis.md` (new); `factions/colonists/units/shield_battery.md > Stasis Shield` (now the cast only); pointers updated in `transporter.md`, `weapon_conversion.md`, `systems/units.md > Crushing`, `systems/mechanics/hp_restoration.md`, `systems/mechanics/energy_and_effects.md`; `design/README.md`

## What changed and why
The stasis rules (frozen in time, nothing can affect it, orders, transport/crush/channel/Prism cases, look) moved from the Shield Battery's Stasis Shield into `systems/mechanics/stasis.md`, per the user's rule that mechanics live in their own files, because a second source now uses it (the Psion's Preserve, 0567). **No rule changed in the move.** The Shield Battery keeps what is specific to the cast: targets (own or enemy units, visible), refusals, duration/cost/range.

Small additions (designer readings, consistent with the existing rules):
- A unit's **ability cooldowns pause** in stasis (frozen in time).
- **Effects it has on others keep going** unless a rule says otherwise (e.g. a Disable it cast holds: user, 0567).
- **No stacking** stated generally: a unit already in stasis can't be put in stasis again (was "can't be targeted by Stasis Shield").
- A targeted cast on a unit in stasis is refused, costs nothing (already implied by "nothing can affect it", 0562).

## Implementation impact
None beyond the cooldown pause (new with 0567). References to "shield_battery.md > Stasis Shield" now point to the mechanic.

## Verification
As 0538/0539/0552/0561/0562/0563: unchanged behaviour of Stasis Shield.
