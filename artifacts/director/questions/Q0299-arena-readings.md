# Q0299 — The Arena: what can be placed, what counts, and nine smaller readings

- **Date**: 2026-12-17T05:56:00Z
- **Blocking**: no. The Arena is being built on the assumptions below (each marked **Assumed**), and they will be revisited when this is answered.
- **Docs**: `core/arena.md` (Setup; Running cost totals; The fight; After a fight; Vision and energy); `factions/cults/augmentation.md`

## Question
The Arena's design leaves the following points open. For each, is the assumed reading right, and if not, what should it be?

1. **What counts as a "defensive structure"?** **Assumed**: the structures that fight. That means those with a weapon of their own (the turrets), those whose occupants fire from inside (the Bunker, the Garrison), and those with an energy pool that acts on units in a fight (the Shield Battery, the Laser Battery, the Shrine). It excludes producers, refineries, research buildings and the like.
2. **Do structures that work only with a parent Tunnel work without one?** A Syndicate Laser Turret fires only when a Tunnel in operation encloses it, and other Syndicate expansions need a parent Tunnel too. **Assumed**: yes, since "placed complete and working" covers it. The same rule that makes the GDO's turrets work with no power plant makes these work without a Tunnel.
3. **Supplies in the cost totals.** Some Syndicate and GDO prices are in Supplies, which the doc doesn't list. **Assumed**: Supplies is listed as its own figure, like Flux and Recruits.
4. **What a Cults unit's "augmentation levels" are.** In the game, a unit's augmentation is per unit: it has Enhanced Constitution, Improved Metabolism, both or neither, bought by an order at an Altar. How strong each one is follows the side's Temple research levels. **Assumed**:
   - in the setup, each placed Cults unit gets its augmentations on or off;
   - the levels are set in the side's research panel;
   - the price of a unit's augmentation orders counts in the **army** total, since it is bought per unit;
   - the Temple's levels count in the **research** total.
5. **What the map brings.** **Assumed**: the map's terrain and its neutral objects (crystal fields and the like) stay. Its Starting Layouts and any owned objects don't apply: the setup's objects are the only armies.
6. **What "nothing left" counts.** **Assumed**:
   - a side's units and structures count, on the map or inside a structure;
   - a Mirage illusion, a launched drone and a mine don't count, since none can win the fight on its own.

   So a side with only mines left has lost.
7. **Hidden objects under full vision.** Normally only a detector reveals underground units, burrowed units, units hidden by Refract and mines. **Assumed**: full vision makes every tile visible, but hidden objects stay hidden as in a normal game, so detection still matters in a test.
8. **Leaving a fight before it ends.** Units on hold position that can't reach each other would stall a fight for good. **Assumed**: the game menu offers Restart, Edit and Quit during a fight too, not only after it.
9. **A caster's energy control.** The Designer asked for the Director's proposal. **Proposed**: clicking a placed caster in the setup selects it and shows its energy as a number. The player types a value from 0 to the caster's maximum. It shows the normal starting energy until changed.
10. **A placed unit's facing.** A unit's facing decides how long it turns before its first shot. **Assumed**:
    - a placed unit faces the way the player turns it, as structures are turned in the map editor;
    - a new one faces east until turned.
11. **What else a side starts with.** **Assumed**:
    - no Space Crystals, Supplies or other resources, since the army is what is placed;
    - aircraft start in the air, fully armed. With no Airfield placed they don't rearm, and an Airfield is not a defensive structure.
12. **Results.** **Assumed**: a side's survivors include its units inside structures, each with its HP.

## Context
The plan (`artifacts/director/m21-plan.md`) builds the Arena as an ordinary game started from the setup:
- The Arena's rules are rules of the simulation: full vision for both sides, structures working with no power plant or Tunnel, and a side with nothing left losing. Army size limits already act only on production, so placed armies are never capped.
- All the Designer's readings in `core/arena.md` are workable as written.
- The points above are where the doc gives no reading. The build needs one for each before the setup screen's palette (1, 2), the totals (3, 4), the end rule (6) and the results (12) are final.

## Options
For each point, the assumed reading or another. Most are cheap to change later:
- 1 is a list in the client.
- 3 and 4 change only the totals.
- 7 and 11 change one rule each.

Point 6 changes when a fight ends, and point 5 changes what is on the battlefield.
