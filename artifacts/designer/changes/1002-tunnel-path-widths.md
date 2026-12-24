# 1002 — Tunnel paths: 1 square at Tier 1, wider at Tier 2, still single file

- **Date**: 2026-12-24T10:45:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/tunnels.md > Tunnel` (Look by tier: Path widths, Still single file)

## What changed and why
The Laser Battery will be just too wide for one-tile gaps. So the user decided:
- **Tier 2 Tunnel paths widen towards the outer walls.**
  - At Tier 1 each path is **1 square (64 su)** wide, on Side A's two middle squares. The middle-squares placement is the designer's reading.
  - At Tier 2 each path is **wider than 1 square and at most 2** (128 su). The two paths stay side by side at the middle of Side A, and each grows towards its corner.
- **The exact Tier 2 width is still to be decided** (TBD), once every vehicle's size is set. The options discussed were 80, 96 and 112 su.
- **Units still go single file** through a Tier 2 path.

## Implementation impact
- A Tier 2+ Tunnel's entry and exit paths must admit vehicles wider than 64 su.
- Until the width is set, use a placeholder of **96 su** (designer suggestion, not decided).
- Paths remain single file.
- The Art Director's Tier 2 look should show the paths wider, extending towards the corners.

## Verification
- A vehicle about 68 su wide enters and leaves through a Tier 2 Tunnel's paths.
- Infantry still file through one at a time.
