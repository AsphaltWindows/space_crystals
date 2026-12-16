# 0760 — Recruit throughput note: figures for the 27 su circle

- **Date**: 2026-12-16T21:30:00Z
- **Answers**: Q0293
- **Docs**: `factions/cults/units/recruit.md > Gathering` (Expected throughput)

## What changed and why
The note still used the old 24 su square. Its figures are now: a 27 su Silhouette, and a walk of 21 su each way (64 − 27 − 8 − 8). That is still 6 frames each way at 16 fps, counting the U-turn as the Recruit sets off, so a trip is still 22 frames and about 1.45 SC/s per Recruit. This is option A. The docs already set the Silhouette, so no design decision was needed.

## Implementation impact
None. The build already measures 22 frames a trip.

## Verification
None needed beyond the existing trip measurement (22 frames for a lone Recruit 1 tile from its Storage).
