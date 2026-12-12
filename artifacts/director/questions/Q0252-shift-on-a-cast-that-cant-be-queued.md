# Q0252 — What does Shift do to a cast that can't be queued?

- **Date**: 2026-12-12T17:45:00-05:00
- **Blocking**: no — proceeding on assumption: a Shift press (or Shift-click) on a cast that isn't Shift-queueable casts it at once, exactly as without Shift.
- **Docs**: `systems/mechanics/energy_and_effects.md > Casting` (Shift-queueable "when its doc says so"); `systems/mechanics/anchored_teleport.md > Stage 2: teleport` ("Neither stage is Shift-queueable"); `systems/mechanics/disable.md`; `factions/colonists/units/psion.md` (Preserve)

## Question
When the player holds Shift and presses (or Shift-clicks the target of) a cast that its doc doesn't make Shift-queueable, for example the Psion's Disable, Phase Anchor, Phase Shift or Preserve, what happens?

## Context
Building the Psion's buttons. `energy_and_effects.md` makes an instant, direction or unit cast Shift-queueable "when its doc says so" (Mirage, Transport). The Psion's casts aren't (`anchored_teleport.md`: "Neither stage is Shift-queueable"; the Disable's and Preserve's docs don't make them so). The docs don't say what Shift does to such a cast. We built option 1 in the sim (M8-3, M8-5) and now in the client (M8-6a1). Option 1 also keeps the unit's queued orders as they are, since these casts don't touch orders.

## Options
1. **Casts at once, as without Shift** (built): Shift is simply ignored for these casts.
2. **Refused** with the unavailable-command feedback ("can't be queued"): the player must release Shift. Implementation: the gate's Shift path refuses, plus a feedback text.
3. **Queued anyway**, as a step after the current orders. This contradicts "not Shift-queueable", so it's listed only for completeness.
