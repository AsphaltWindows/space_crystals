# A0008 — Which way does the Outpost face, and what SymmetryType does it have?

- **Date**: 2026-12-25T13:00:00Z
- **Blocking**: the Outpost's concept, and with it the final Prospector concept. The user picked the Prospector's closed look on 2026-12-25 "for now": "we will also need to figure out what the outpost looks like before we can fully finalize this". The vehicle's own model isn't blocked.
- **Docs**: `factions/gdo/structures/outpost.md` (Look: "the Prospector opened up"; Size 3x3, **SymmetryType AAAA**); `factions/gdo/units/prospector.md > Look`, `> Deploy into Outpost`; `core/entities.md > Structure Type` (AAAA "fully symmetrical on all 4 sides … making the orientation irrelevant"); `core/art_direction.md > Building Orientations`

## Question
The Outpost is the Prospector opened up, on its 3 × 3 footprint. The Prospector is directional: a long clamshell with its cab at the front. Opened, it's still directional: two shell halves flat beside the tracks, the cab at one end. That doesn't match AAAA, a building that looks the same from all four sides. Two linked questions:
1. Which SymmetryType should the Outpost have?
2. Which way does it face when the Prospector deploys? The Prospector can be facing any direction when it stops.

## Context
- **The chosen look:** the user picked option A, a clamshell that splits along its ridge, with the two halves swinging out flat beside the tracks (`artifacts/art_director/previews/prospector/`, round 2).
- **The footprint:** opened, it spreads to about 190 × 160 su inside the 192 × 192 footprint. Its long axis is still the vehicle's, and the cab stays at the front.
- **Placement:** the deploy order targets a location (Worker-Built Structures rules). The docs don't say whether the player rotates the Outpost's ghost, as they do for other buildings, or how the Prospector's facing relates to the result.
- **The art cost:** each distinct orientation is one render of the building (`core/art_direction.md > Building Orientations`), plus the 5 s deploy animation from each.

## Options
- a. **The Outpost has four distinct orientations, and the Prospector turns to face the chosen one before opening** (the Art Director's recommendation). The player rotates the ghost as for other buildings. The Prospector drives there, turns to the nearest of the four grid directions that matches, and opens. It's left–right symmetric, so a flip changes nothing: 4 renders, and the deploy animation from 4 facings. SymmetryType: whichever letters give four distinct rotations with mirror symmetry along the vehicle's axis.
- b. **ABAB (2 renders)**, if the Outpost may look the same with its front and back swapped. Then the opened form would need the cab hidden or matched by something at the rear.
- c. **Keep AAAA (1 render)**: the opened form becomes four-fold symmetric. For example, the cab and both ends also fold away, so the Outpost reads as a square. This changes the "the Prospector opened up" look the most.
- d. **The Outpost keeps the exact facing the Prospector stopped at** (any of 32). It would be drawn like a vehicle, at 32 facings, and its footprint is still 3 × 3. This is the most art, and unlike any other building.
