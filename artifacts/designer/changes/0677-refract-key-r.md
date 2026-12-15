# 0677 — Refract on R; the Shadebringer's Sludge on C

- **Date**: 2026-12-15T13:50:02-05:00
- **Answers**: Q0271
- **Docs**: `factions/syndicate/units/assault_bike.md` (Refract hotkey; ObjectInterfaceState), `factions/syndicate/units/specter.md` (Panel), `factions/syndicate/units/phantom.md` (Refract hotkey; ObjectInterfaceState), `factions/syndicate/units/shadebringer.md` (toggle hotkeys; Refract hotkey; ObjectInterfaceState)

## What changed and why
(user, 2026-12-15) **Refract is on R on all four Refract units** (Assault Bike, Specter, Phantom, Shadebringer), so it is in the same place on each one. **D stays Attack Ground**, as `systems/controls/interface.md > BasicCombatUnitInterfaceState` gives it. The Shadebringer's **Sludge moves from R to C** to free R. Its Cover stays on F.

The user expects hotkeys to be redone later; these keys are placeholders.

## Implementation impact
- Assault Bike: R Refract; D Attack Ground, as before.
- Specter: R Refract, F Return to Base, D Attack Ground.
- Phantom: R Refract; D stays greyed, as before (its laser can't target the ground).
- Shadebringer: R Refract, C Sludge, F Cover; D is now empty.
- This changes panel layouts and their snapshot only. There is no sim change.

## Verification
- Select an Assault Bike or a Specter: D enters Attack Ground targeting, and R makes it invisible.
- Select a Phantom: R casts Refract.
- Select a Shadebringer: C toggles Sludge, F toggles Cover, and R casts Refract.
