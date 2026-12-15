# Q0271 — Refract's D on the Assault Bike and the Specter, where Attack Ground already is

- **Date**: 2026-12-15T05:26:18-05:00
- **Blocking**: yes — the Refract key on the Assault Bike's and the Specter's panels (the client's Refract key for the Shadebringer and the Phantom, whose D is free, goes ahead).
- **Docs**: `factions/syndicate/units/assault_bike.md > ObjectInterfaceState: BasicCombatUnitInterfaceState, plus **D: Refract** (instant)` (its heading line); `factions/syndicate/units/specter.md` (its Panel line, about line 36); `systems/controls/interface.md` (BasicCombatUnitInterfaceState, about lines 128 and 138); `factions/syndicate/units/assault_bike.md` (CanTargetGround: true, about line 18); `factions/syndicate/units/specter.md` (Attack Ground, about line 25).

## Question
On the Assault Bike and the Specter, which key does Refract take, given that their D is already Attack Ground?

## Context
`systems/controls/interface.md` gives BasicCombatUnitInterfaceState **D: AttackGround** for a unit whose attack can target the ground. The Assault Bike's mortar has CanTargetGround (its page, about line 18) and the Specter can Attack Ground (its page, about line 25), so both show D: Attack Ground today, in the game and in the panels' snapshot. Both pages add **D: Refract** (instant; 2026-12-14). The Shadebringer (no attack) and the Phantom (its laser can't target the ground: D greyed, not for this type) have D free, so their D: Refract fits.

## Options
1. **Refract on another key** for these two (the Assault Bike's R or F are free; the Specter's F is Return to Base, so R): Attack Ground keeps D everywhere, as `interface.md` gives it.
2. **Refract keeps D on all four; Attack Ground moves** for these two (to another free key), an exception to `interface.md`'s rule.
3. **Refract on one key for all four Refract units** (for instance R where free), so the ability sits in the same place on each, D staying Attack Ground's.
Implementation: each is a line in the panel parts and the snapshot; no sim change.
