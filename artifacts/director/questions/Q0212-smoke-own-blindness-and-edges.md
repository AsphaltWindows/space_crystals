# Q0212 — Smoke: is a Shadebringer blind in its own Cover, and is a unit at the smoke's edge seen?

- **Date**: 2026-11-29T02:30:00Z
- **Blocking**: no. Proceeding on the docs' rules as written (options 1a and 2a below), each marked `Placeholder (Q0212 point N)` in the sim.
- **Docs**: `factions/syndicate/units/shadebringer.md > Cover (toggle)`; `systems/mechanics/energy_and_effects.md > Ground fields`; `core/vision.md`

## Question
1. **Its own smoke:** a Shadebringer with Cover on stands inside the smoke it has just laid. Is it meant to be blind while it lays Cover?
2. **The smoke's edge:** a unit whose centre is in smoke, but part of whose silhouette is over ground outside the smoke, is seen?

## Context
Phase SCa built Cover: smoke blocks sight into it and past it, and a unit inside it sees nothing.
- **Point 1.** Each new piece of smoke is laid in the unit's wake, so close behind it that the Shadebringer's centre is inside the newest piece: 28 su behind it, with the smoke's placeholder radius of 32 su. A stationary Shadebringer lays where it stands (0425). By "Units inside the smoke can't see anything", it sees nothing while parked with Cover on, and nothing for part of the time while it drives.
- **Point 2.** Vision works by tiles: a unit is seen when a tile under it is Visible. Smoke hides the tiles whose centre is inside it. A unit whose centre is in the smoke but which also stands over a clear tile is therefore seen. For fields, an object is in a field when its centre is inside it (`energy_and_effects.md > Ground fields`).

## Options
1. **Its own smoke:**
   - **a. (Built)** It is blind: a Shadebringer laying Cover gives no vision of its own. The rest of its army sees for it.
   - **b.** Its own smoke doesn't blind it, while other smoke does.
   - **c.** The smoke is laid further back, clear of the Shadebringer, so it is blind only when parked.
2. **The smoke's edge:**
   - **a. (Built)** Seen by its tiles, as any unit is: a unit at the edge can be seen through the clear part of the ground it stands on.
   - **b.** A unit whose centre is in smoke is hidden from outside, as a field holds an object whose centre is inside it.
