# 1004 — Suppress: modes allowed, toggles frozen, illusions still mirror

- **Date**: 2026-12-24T16:15:00Z
- **Answers**: Q0337
- **Docs**: `factions/cults/units/prayer_mobile.md > Abilities` (Suppress: Three edge cases), `systems/mechanics/energy_and_effects.md > Timed effects` (Debuffs line), `> Drain toggle` (Suppress freezes toggles)

## What changed and why
The user chose 1 **A**, 2 **B**, 3 **A**:
1. **Mode switches aren't casts.** A suppressed unit can still switch modes: Riot Shield, Convert, Payload, Deploy and Undeploy. This is as built.
2. **Drain toggles are frozen.** A suppressed unit can switch a toggle neither **on nor off**. A Shadebringer's Sludge and Cover stay as they were until Suppress ends. An empty pool still switches them off. **This changes the build**, which allowed switching off.
3. **Illusions still mirror.** A suppressed illusion still mirrors its unsuppressed parent's Shroud. The designer had noted that a watching enemy may spot illusions this way; the user chose A anyway. This is as built.

## Implementation impact
- Only point 2 changes: refuse switching a drain toggle off while the unit is suppressed, with the refusal feedback. Running out of charge still switches it off.
- Points 1 and 3 stay as built.

## Verification
- Suppress a Shadebringer with Sludge on. Pressing Sludge is refused and the trail keeps flowing until Suppress ends, or until the pool runs dry.
- A suppressed Peacekeeper can raise its Riot Shield.
