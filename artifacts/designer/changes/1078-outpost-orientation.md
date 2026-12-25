# 1078 — Outpost: four orientations (ABAC); the Prospector turns to the ghost's facing

- **Date**: 2026-12-25T10:35:00Z
- **Answers**: A0008
- **Docs**:
  - `factions/gdo/structures/outpost.md` (Placeholder stats: SymmetryType)
  - `factions/gdo/units/prospector.md > Deploy into Outpost` (new "Facing" bullet)

## What changed and why
The user chose **option a**, the Art Director's recommendation. The Outpost is the Prospector opened up (1052), and the chosen clamshell look stays directional when opened, with the cab at one end. So it can't be AAAA.

**SymmetryType ABAC** (was AAAA):
- **Side B** is the **cab end**.
- **Side C** is the **rear**.
- The two **Sides A** are the long sides where the shell halves lie.
- In the default orientation the cab faces right.

That gives 4 distinct orientations; a flip adds nothing new.

**Placement**:
- The player rotates the placement ghost as for any building.
- The Prospector drives to the location, **turns in place to face the chosen direction** (cab towards Side B), then deploys.
- As a designer reading, the turn comes before deploying starts, so the 5 s deploy and the freeing of its Unit Control (1060) begin once it faces the right way.

Orientation is look only: the Outpost has no entrance and produces nothing.

## Implementation impact
- Outpost SymmetryType AAAA → **ABAC**. Its placement ghost can be rotated (4 orientations; flips map onto them).
- **Deploy into Outpost**: drive to the location, turn in place to the ghost's facing using its spin (about 135°/s, so up to about 1.3 s for 180°), then the 5 s deploy.
- **Art Director**: 4 renders of the Outpost and the opening animation from 4 facings. This unblocks the Outpost concept.

## Verification
- **Default facing**: order a Prospector to deploy without rotating the ghost. It arrives, turns so its cab faces right (east), and opens into an Outpost with the cab end on the right.
- **Rotated ghost**: rotate the ghost 90° before confirming. The Prospector faces the matching direction before opening, and the Outpost's cab end is on that side.
- **Unit Control timing**: Unit Control is freed when the shell starts opening, after the turn.
