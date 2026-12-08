# Q0238 — Does an Overcharge survive its unit's transformation?

- **Date**: 2026-12-07T20:05:00-05:00
- **Blocking**: no — proceeding on the assumption in option 1 (M7's M6a); the rule sits in one function, so either answer is a one-line change
- **Docs**: `factions/colonists/units/shield_battery.md > Overcharge`; `systems/mechanics/energy_and_effects.md > Timed effects (buffs and debuffs)`; `factions/colonists/economy.md > Beacon Deployment`

## Question
A unit under Overcharge transforms into another kind, keeping its identity: a Drone deploying into a Beacon (a unit becoming a structure), or a unit converting its weapon (the Slinger's two forms). Does the Overcharge (its raised MaxShields and its remaining time) carry over to the new form?

## Context
Overcharge targets one own unit with Shields. The docs don't say what happens to a timed effect when its holder transforms. For a unit-to-unit conversion keeping the effect seems natural, since it is the same unit. A Drone becoming a Beacon is the unclear case, because Overcharge can't be cast on a structure, yet the Beacon has Shields.

## Options
1. **It carries over to any form with Shields** (as built for now): the Beacon keeps the raise until the time runs out, then its Shields are cut down to its own maximum.
2. **It carries over between unit forms only**: a unit that becomes a structure (a Drone deploying) loses it, its Shields cut down to the new maximum at once.
3. **Any transformation ends it.**
