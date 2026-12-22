# Q0319 — The per-hit Damage Ramp and attack upgrades: added to each hit, or multiplied?

- **Date**: 2026-12-22T14:30:00Z
- **Blocking**: no. Proceeding on: an attack upgrade's bonus is added to each hit's ramped damage, for the Demolisher
  as for the Lancer.
- **Docs**: `systems/mechanics/damage_ramp.md > Rules` (Upgrades and armor); `factions/colonists/units/demolisher.md`
  (Upgrades per level); `factions/colonists/units/lancer.md` (Upgrades per level)

## Question
With the ramp counting hits (a starting damage, a step per hit, a cap), does an attack upgrade add its bonus to each
hit, or does the ramp still multiply the upgraded damage?

## Context
The Lancer's Energy Weapons add +1 to each hit, its hits doing 2, 3, 4 … at level 1. The mechanic's Upgrades and
armor rule still says the ramp multiplies the weapon's Damage including upgrades, and the Demolisher's upgrade line
says its +1 is multiplied by the ramp. Both lines date from the ramp as a multiplier over time held. One
implementation serves both units.

## Options
- **Added to each hit, for both** (proceeding on this): damage = starting damage + step × (hits − 1), capped, plus the
  upgrade's bonus.
- **Added for the Lancer, multiplied for the Demolisher**: each unit's own rule; the Demolisher's bonus scaled by its
  ramp's progress (start to cap).
