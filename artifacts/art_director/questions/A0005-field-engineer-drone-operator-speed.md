# A0005 — The Field Engineer's and the Drone Operator's MaxSpeed after the speed tiers

- **Date**: 2026-12-17T10:40:00Z
- **Blocking**: the delivery of these two units' run animations (their models are shown to the user for approval now, drawn at 144 su/s); nothing else.
- **Docs**: `factions/gdo/units/field_engineer.md` ("Movement as the Peacekeeper (MaxSpeed 4 space units/frame)"); `factions/gdo/units/drone_operator.md` (Operator: "MaxSpeed 4 su/frame"); `systems/units.md > Infantry relationships > Base range and speed tiers > Speeds`; `factions/gdo/units/peacekeeper.md` (MaxSpeed 144 su/s)

## Question
What are the Field Engineer's and the Drone Operator's MaxSpeeds now?

The speed tiers (user, 2026-12-16) set the Peacekeeper to 144 su/s, but they don't list these two. Both docs still give 4 su/frame, written at 16 frames per second, so 64 su/s: the Peacekeeper's speed before the tiers. The Field Engineer's line says both "as the Peacekeeper" (now 144) and "4 su/frame" (64), so the two parts disagree.

## Context
- An infantry unit's run is drawn for its speed: each step covers the ground the unit moves in that time, so the planted foot doesn't slide. At 144 su/s one stride cycle (0.5 s) covers 72 su; at 64 su/s, 32 su. A run drawn for the wrong speed slides visibly at game size.
- The models now on the user's review page are drawn at 144, read as "movement as the Peacekeeper". If the answer differs, I redraw the steps (a re-render, no change to the look).
- Both are LightInfantry and support units (a builder, a drone carrier). The Agent, the Syndicate's worker, is in tier 1.

## Options
- a. Both "as the Peacekeeper": 144 su/s, tier 3. (My reading of the Field Engineer's line; the run is drawn this way now.)
- b. Both stay at 64 su/s: slower than any combat infantry (the slowest tier, the Rocketman and the Gunner, is 128).
- c. Another speed or tier for either.
