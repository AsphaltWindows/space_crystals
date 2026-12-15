# Q0270 — The Drone's last partial load: gathering's rule against the time per resource

- **Date**: 2026-12-15T04:41:48-05:00
- **Blocking**: no — proceeding on assumption: `factions/colonists/units/drone.md > Gathering` and change 0658 rule it, a load's time being its size × the time per resource, so a Drone's partial last load takes less in proportion (3 left: 12 frames; 10 with Plasma Drills).
- **Docs**: `systems/mechanics/gathering.md > Last load of a patch` and `> Interrupted mining`; `factions/colonists/units/drone.md > Gathering`; `factions/gdo/economy.md > ExtractionPlate`.

## Question
Should `systems/mechanics/gathering.md > Last load of a patch` give the Drone's partial last load its size × the time per resource, as `drone.md > Gathering` now does, rather than the full 32 frames?

## Context
Implementing Plasma Drills and Compact Storage (0658), the Drone's MiningDuration became a time per resource (`drone.md > Gathering`), so a smaller load at a nearly empty patch takes less in proportion; 0658 says this changes existing play for those smaller loads only. `gathering.md > Last load of a patch` (a user rule of 2026-11-24) still says the Drone mines the full 32 frames for a partial last load, "the same as the GDO plate's last partial load", and `> Interrupted mining` names "its 32 MiningDuration frames". The two files now disagree on the Drone's last load.

## Options
1. **`drone.md`'s rule** (the assumption, implemented): the Drone's last load takes its size × the time per resource; `gathering.md` updated to say so, its comparison with the GDO plate dropped or kept for the plate alone (the plate's last load is unchanged in the code).
2. **`gathering.md`'s rule**: a partial last load takes a full load's time (32 frames; 25 with Plasma Drills; 40 with Compact Storage, 32 with both); the code would time a load by the full carry instead of the amount taken. A small change, and two tests' numbers.
