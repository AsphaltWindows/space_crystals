# Q0211 — A targeted deploy into a structure: does its footprint block while it deploys?

- **Date**: 2026-11-29T01:40:00Z
- **Blocking**: no. Proceeding on option 1, marked `Placeholder (Q0211)` in the sim.
- **Docs**: `systems/mechanics/modes.md > Archetype: Deploy`; `core/entities.md > Placement Validation > Worker-Built Structures`; `systems/mechanics/construction.md > Archetype: Builders outside` (its Start); `factions/gdo/units/prospector.md`; `factions/gdo/structures/outpost.md`

## Question
A Prospector reaches its site, the site passes the check on arrival, and its 64-frame deploy starts. It stays a unit until the deploy completes (the Deploy archetype). Meanwhile the rest of the Outpost's 3×3 footprint is open ground. If another unit, own or enemy, drives onto it during those 64 frames, what happens when the Outpost appears?

## Context
Phase R7 is building the Deploy archetype's targeted form and the deploy into a structure, which GP's Prospector will use.
- The site is checked on arrival, as for a worker-built structure: a ground unit of any player on the footprint makes it fail, the deployer excepted.
- For a construction site, the site appears when the first builder arrives, so nothing can step onto it afterwards.
- For a deploy, nothing appears until the switch completes, and the Prospector (64×48 su) covers about a twelfth of the Outpost's footprint (3×3 GU, 192×192 su).
- The docs don't say what happens to a unit standing there at completion.

## Options
1. **(Built) The footprint blocks from the deploy's start,** as a construction site does from its start and as a rising Laser Turret's footprint does (`laser_turret.md > Pop-up rules`). No unit can step onto it during the 64 frames, so the Outpost never appears over one. Its owner's idle units were already off it, as the arrival check requires.
2. **The footprint stays open,** and the check is repeated at completion: a unit on it then makes the deploy fail, and the Prospector stays a Prospector (after 4 s spent). Easy for an enemy to deny an Outpost by driving a unit in.
3. **The footprint stays open, and units on it at completion are pushed off** to the nearest free ground as the Outpost appears.
