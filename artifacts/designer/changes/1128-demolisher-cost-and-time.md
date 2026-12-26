# 1128 — Demolisher: 100 Space Crystals + 150 Alloys, 25 s

- **Date**: 2026-12-25T22:20:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/demolisher.md` (Cost); `factions/colonists/structures/heavy_portal.md` (Demolisher line)

## What changed and why
The user set the Demolisher's cost to **100 Space Crystals + 150 Alloys** and its build time to **25 s**.
- The cost replaces the designer's proposal from 1127 (175 Space Crystals + 75 Alloys). The original placeholder was 250 Space Crystals.
- The build time replaces the 35 s placeholder. It matches the Laser Battery's 25 s.

This completes the Demolisher's numbers pass (1103–1128), the last unit of the treaded-vehicle pass.

## Implementation impact
- Heavy Portal: the Demolisher costs 100 Space Crystals + 150 Alloys and takes 25 s.
- Its Alloys share is the largest of any Colonists unit so far. The Warden pays 50, the Talon 25.

## Verification
- Building a Demolisher deducts 100 Space Crystals and 150 Alloys and takes 25 s.
- Without 150 Alloys the button is unavailable.
