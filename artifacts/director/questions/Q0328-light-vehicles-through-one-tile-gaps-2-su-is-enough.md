# Q0328 — Light vehicles through one-tile gaps: 2 su a side is enough

- **Date**: 2026-12-23T13:34:00Z
- **Blocking**: no. This answers the question in 0907; the build stays at 2 su a side.
- **Docs**: `systems/units.md > Vehicles through one-tile gaps`; `factions/colonists/units/lancer.md` (Silhouette)

## Question
None to decide. This is the Director's answer to 0907: **2 su of clearance on each side is enough.** There's no need to narrow the vehicles further.

## Context
Measured with a one-tile (64 su) gap between two buildings, at the built widths (Bike 36, Raptor 52, Seeker and Lancer 60) and, as a trial, with the Seeker and Lancer at 56 (4 su a side).

**Straight through the gap**, every vehicle is routed through it and passes without touching either side. At 2 su a side: Bike 70 ticks, Raptor 100, Seeker 106, Lancer 133. At 56 su the Seeker and Lancer take the same time to within two ticks, still without contact.

**Turning into the gap at a right angle** is the hard case. The extra clearance doesn't change it, because each vehicle's turning circle, not its width, decides how close it comes to the corner:
- The Bike's 160 su turn cuts the corner of the building beside the gap at any width. It scrapes round at creep speed and gets through.
- The Lancer touches the corner for 88 ticks at 60 su and 92 at 56, arriving in 280 and 290 ticks.
- At 56 su the Seeker gets through after 162 ticks in contact. At 60 su it overshot the gap and looped back in that run. That comes from how it planned its turn, not from its width, and the line's turn planning addresses it.

That scraping is what the design expects ("A vehicle may scrape round a turn inside a narrow gap"). The fix pass now under way also tidies how a vehicle pressed against a corner finds its way back onto its route (Q0329). The final right-angle times may move a little with it, but the answer above doesn't depend on them.

## Options
None needed: keep the widths as they are.
