# Q0293 — The Recruit's Expected throughput note still uses the 24 su square

- **Date**: 2026-12-16T21:01:01Z
- **Blocking**: no. The build follows the rules, and the trip measures 22 frames, as the note says. Only the note's own arithmetic is out of date.
- **Docs**: `factions/cults/units/recruit.md > Gathering` (Expected throughput); `factions/cults/units/recruit.md > Silhouette`

## Question
Should the Expected throughput note be updated for the Recruit's 27 su circle?

## Context
The Silhouette section now makes the Recruit a near-circle 27 su across (it was a 24x24 square). The Expected throughput note still says: "With a 24 su Silhouette and 8 su reach on each side, a Recruit walks 24 su (6 frames) each way".

With 27 su, a 1-tile (64 su) gap and 8 su reach on each side, the walk is 64 − 27 − 8 − 8 = 21 su each way.

In the build, a lone Recruit 1 tile from its Storage now takes 22 frames a trip: 6 frames walking, 8 mining, 6 walking back and 2 dropping off. Each walk is 6 frames because:
- it turns round as it sets off (a U-turn walked as a curve, two frames of 90°, each with a step);
- its strides then cover the rest;
- its last step is trimmed to end where its reach begins.

So the note's result (22 frames, about 1.45 SC/s per Recruit) still holds. Only its figures (24 su, a 24 su walk) are stale.

## Options
- **A. Update the note's figures**: a 27 su Silhouette, a 21 su walk, still 6 frames each way and 22 a trip. Implementation: none.
- **B. Leave it as it is.** Implementation: none.
