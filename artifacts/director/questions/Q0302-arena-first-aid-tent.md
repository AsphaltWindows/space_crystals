# Q0302 — Can the First Aid Tent be placed in the Arena?

- **Date**: 2026-12-17T06:50:00Z
- **Blocking**: no. Proceeding on: out. The Arena's validation follows the design's three kinds of defensive structure, and the First Aid Tent is none of them.
- **Docs**: `core/arena.md > Setup` (What can be placed, Defensive structures), `factions/gdo/structures/first_aid_tent.md`

## Question
Is the First Aid Tent a defensive structure for the Arena's setup?

## Context
`core/arena.md > Setup` lets the player place units and defensive structures. It defines the latter as structures with a weapon of their own, structures whose occupants fire from inside, and energy structures that act on units in a fight. It names the Shield Battery, Laser Battery and Shrine for the third kind, and excludes producers, refineries and research buildings.

The build checks those three kinds. By faction, the placeable structures come out as:
- GDO: the Bunker and the Missile Turret.
- Syndicate: the Laser Turret.
- Cults: the Garrison and the Shrine.
- Colonists: the Plasma Turret and the Skysling.

In the defs the Shield Battery and the Laser Battery are units, so they are placeable anyway.

The First Aid Tent heals own and allied infantry within 3 grid units, continuously, so it acts on units in a fight. But it has no weapon, no occupants and no energy pool, so it falls outside all three kinds. No other structure acts on units in a fight in this way.

## Options
- **A. Out**: the three kinds stand as the whole list. Implementation: none (as built).
- **B. In**: structures that act on units in a fight count, energy or not. Implementation: one entry in the placeable list and its test.
