# Q0259 — Does Improved Communications widen a unit's target scans, or only its vision?

- **Date**: 2026-12-13T05:00:51-05:00
- **Blocking**: no — proceeding on assumption: vision only (option a), as with the Null Chamber's sight buff. The phase that builds it (M10-D) comes late in M10, so an answer before then costs nothing.
- **Docs**: `factions/gdo/structures/career_campus.md > Improved Communications` (+2 grid units of SightRange for the Raptor, the Twister and the drones), `systems/controls/behaviors.md` (Acquisition reach: its sight part is the unit's base (unbuffed) SightRange less 1 grid unit; buffs never change when a unit engages), `factions/syndicate/structures/null_chamber.md` (its SightRange buff is vision only, Q0187), design change 0598.

## Question
Does a SightRange raised by research count as the unit's base SightRange for its acquisition reach (idle auto-targeting, Attack-move, Patrol)? Or does Improved Communications only let the unit and its owner see farther?

## Context
A unit's acquisition reach is built from its base (unbuffed) SightRange less 1 grid unit (behaviors.md), so a timed buff to sight never changes when a unit engages. Research is not a buff, but it isn't the type's own number either, and the docs don't say which side of that line it falls on. With the placeholders, the reach of a researched unit would be:
- **Raptor:** SightRange 7 → 9; reach 6 GU (a) or 8 GU (b).
- **Twister:** SightRange 6 → 8; reach 5 GU (a) or 7 GU (b).
- **Drone:** SightRange 5 → 7; reach 4 GU (a) or 6 GU (b).

## Options
- **(a) Vision only:** the unit and its owner see 2 grid units farther, and the unit engages as before. The sim reads the research only for vision. This matches the Null Chamber's buff.
- **(b) Scans too:** the researched SightRange becomes the unit's base, so its reach grows by 2 grid units as well. Upgraded units notice, chase, and leave a Patrol or Attack-move path for targets 2 grid units farther out. The sim also reads the research in the target scans. This is a small change too.
