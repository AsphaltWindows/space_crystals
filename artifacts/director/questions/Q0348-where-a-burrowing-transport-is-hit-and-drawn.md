# Q0348 — Where is a burrowing or surfacing Transport hit, and how is it drawn?

- **Date**: 2026-12-25T18:25:26Z
- **Blocking**: no — proceeding on assumption: the Transport is seen, targeted and hit at its moving position as it creeps one length forward. Its whole Silhouette is drawn there. For collision and placement it counts as standing on its start spot while burrowing and on its end spot while surfacing (TR1, as built).
- **Docs**: `factions/syndicate/units/subterranean_transport.md > Burrowing and surfacing drive it forward one length`; its Placeholder stats (Burrow and Surface: visible and targetable throughout)

## Question
While the Transport burrows or surfaces, it creeps one length forward over 2 s. Where is it for the shots and area damage that hit it, for sight, and for its drawing? At its moving position, or only where its part above ground is: the start spot while burrowing, the end spot while surfacing?

## Context
The doc follows the geometry. While burrowing, the part still above ground never leaves its start spot. While surfacing, it rises onto the end spot. So the units on the ground between the two spots stand above the part that is underground. The Placeholder stats say it is visible and targetable throughout, as a vehicle deploying is.

TR1 built it with the Transport at its moving position: its centre moves evenly from start to end, and it is seen and targeted there. Collision, the reservation and placement treat it as standing on the spot the doc names. While surfacing, its sprite is drawn sliding forward through the units standing between the two spots.

A side note: the Placeholder stats' top-speed line still says "the underground speed below is still the old per-frame one". The line below it gives 160 su/s, which is what TR1 built.

## Options
- **A — Its moving position for everything (as built).** It is targeted, hit and seen where its centre is. Its full sprite is drawn there, over the units between the spots. Nothing more to build.
- **B — Its moving position for hits and sight, drawn by the geometry.** Gameplay stays as built, but the client draws only the part above ground, inside the start spot while burrowing and the end spot while surfacing. The art would show the nose sinking or rising. A drawing change only, which the burrow and surface animations need anyway.
- **C — Only its part above ground, for everything.** Shots, area damage and sight use only the part of its Silhouette inside the start spot (burrowing) or the end spot (surfacing), shrinking or growing over the 2 s. The drawing is as in B. This is the most faithful to the geometry and the most work, since a partial Silhouette is new to the hit and sight code.
