# 0578 — Regeneration Field stops while the Battery is disabled or in stasis

- **Date**: 2026-12-12T15:50:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/shield_battery.md > Regeneration Field`; `systems/mechanics/disable.md > Rules`; `systems/mechanics/stasis.md > Rules`

## What changed and why
While a Shield Battery is **disabled** or in **stasis**, its passive Regeneration Field gives **nothing**. It comes back when the Battery is released (user, option a). Disable means fully shut down; stasis means frozen in time. It also gives the opponent a way to cut the Battery's support.
- General rule, added to both mechanics: a unit's **passive auras stop** while it is disabled or in stasis. In stasis this is distinct from "effects it has on others keep going", which covers effects already placed on another unit (a Disable it cast). An aura is produced continuously by the frozen unit.

## Implementation impact
- The +2/s Regeneration Field bonus is suspended for the duration of a Disable or stasis on its Battery; nothing else about the field changes (0576, 0577).
- Applies to any future passive aura.

## Verification
- Put a Shield Battery in stasis (own Stasis Shield) next to a damaged Lancer: during the 8 s the Lancer regenerates at 4/s, then 6/s again after.
- An enemy Psion Disables the Battery: the nearby units drop to 4/s for the Disable's duration.
