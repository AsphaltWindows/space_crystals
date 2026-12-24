# 1015 — Laser Battery range: 5 mobile, 7 deployed

- **Date**: 2026-12-24T18:45:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/laser_battery.md > Attack` (Range), `> Placeholder stats` (Range, Relay)

## What changed and why
The user lowered the Laser Battery's range: **mobile (ground) range is 5 grid units** and **deployed (anti-air) range is 7** (was 8 in both modes; the Twister has 6). Since Battery-to-Prism reach equals the deployed weapon's range, **Relay reach is now 7**. The Prism-to-Prism link (8, or 9 with Precision Collimators) and an armed Prism's range (6) are unchanged.

## Implementation impact
- Separate ranges for the two modes.
- Battery-to-Prism reach for Relay is 7.

## Verification
- A mobile Laser Battery engages ground targets whose edge is within 5 grid units of its centre (systems/combat.md: centre to edge; corrected from "edge to edge" after first writing).
- Deployed, it engages aircraft at up to 7, and highlights for Relay only Prisms within 7.
