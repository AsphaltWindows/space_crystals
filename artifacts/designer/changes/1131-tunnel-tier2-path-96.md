# 1131 — Syndicate Tunnel: Tier 2 paths are 96 su wide

- **Date**: 2026-12-25T22:50:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/tunnels.md > Look by tier` (Path widths); `factions/syndicate/units/subterranean_transport.md` (Silhouette note)

## What changed and why
The user set the **Tier 2 Tunnel path width to 96 su** (1.5 grid squares). It had been TBD until every vehicle's size was set; the options were 96, 112 or 128.
- **Tier 1**: each path is 1 square, 64 su.
- **Tier 2**: each path widens by 32 su towards its outer wall. The two paths stay side by side at the middle of Side A.
- **Clearance**: the widest Syndicate vehicle, the Subterranean Transport (88 su), passes with **4 su to spare** on each side. The Laser Battery (80) has 8.

## Implementation impact
- **Tier 2 (and Tier 3) paths**: 96 su wide each.
- **Still single file**: a wider path doesn't let units walk two abreast.
- **For the Art Director**: the Tier 2 Tunnel's paved paths are 96 su wide each, side by side at the middle of Side A, widened towards the corners.

## Verification
- A Subterranean Transport and a Laser Battery enter and exit a Tier 2 Tunnel along its paths without getting stuck.
