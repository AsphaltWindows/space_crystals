# 0929 — Shadebringer: sight, Tunnel Space, trail widths

- **Date**: 2026-12-23T21:35:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/shadebringer.md > Placeholder stats` (SightRange, TunnelSpaceCost, Sludge width, Cover width), `systems/units.md > Non-treaded vehicle relationships`

## What changed and why
The user set these during the Shadebringer's numbers pass:
- **SightRange 6** grid units. Kept as it was; the designer had offered 8.
- **TunnelSpaceCost 2**. Kept as it was, the same as the Assault Bike.
- **Sludge trail width 64 su (1 grid unit)**, up from 48: "both should just be 1 grid wide". The **smoke wall** was already 64 su, and that is now confirmed.

## Implementation impact
- Sludge trail pieces are 64 su wide instead of 48.
- Nothing else changes.

## Verification
- A sludge trail and a smoke trail laid side by side are the same width: one grid unit, about the Shadebringer's own width (60 su).
