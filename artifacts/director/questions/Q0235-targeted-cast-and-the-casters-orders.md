# Q0235 — A targeted unit cast and the caster's other orders

- **Date**: 2026-12-07T15:50:00-05:00
- **Blocking**: no — proceeding on assumption: option 1 (in range or with no range, the cast happens at once and the caster's orders stay, as every ability leaves them; out of range, the approach replaces its orders, and after the cast it stands)
- **Docs**: `systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast`; `factions/colonists/units/shield_battery.md > Energy` (the cast range: out of range the Battery moves until in range, as an Attack order approaches); `systems/controls/commands.md > Unit Command` (without Shift, a command replaces the whole queue); `factions/cults/units/disciple.md > Mirage`

## Question
When the player gives a targeted unit cast (Transport, Overcharge, Stasis Shield) **without Shift** to a caster that has orders (e.g. a Shield Battery driving somewhere), what happens to those orders?

## Context
Building the targeted unit cast (M5a). In the game as built, an ability leaves the unit's orders as they are: a Disciple's Mirage is cast at once and the Disciple carries on with what it was doing; toggles likewise. A targeted unit cast in range (or the Transport, which has no range) can be cast the same way, at once. But a ranged cast out of range must first move the caster into range, "as an Attack order approaches", and moving is an order: given without Shift, an order replaces the whole queue (`commands.md`). So the same button would keep the caster's orders when the target is near and drop them when it is far.

## Options
1. **As built now (the working assumption):** in range or with no range, cast at once, orders kept (like Mirage); out of range, the approach replaces the orders, and after the cast the caster stands. Simple; the player sees a difference only for far targets.
2. **Always an order:** the cast replaces the queue in every case; after it, the caster stands (StarCraft's way). Consistent, but a moving Battery stops when it casts on a unit beside it, unlike Mirage.
3. **Never drop the orders:** out of range, the approach is put in front of the queue and the old orders resume after the cast. Keeps the orders in every case; the caster may then walk back to its earlier course.
