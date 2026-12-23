# 0988 — Artillery Rig shell: 750 over a 96 su radius

- **Date**: 2026-12-24T07:40:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/artillery_rig.md > Placeholder stats` (Deployed attack)

## What changed and why
After comparing the damage density of every blast, the user set the Rig's shell to **750 total over a 96 su radius** (1.5 grid units, a blast 3 grid units across; was 300 over 64 su).
- Density is about 25.9 per 1,000 su², second only to the Rocketman's 31.1.
- Designer arithmetic, before armour: about 14.8 to a light infantry unit fully inside, 34.2 to a heavy one, and about 162 to a 104 × 60 vehicle centred under it.
- Friendly fire applies, so the defenders' own units in the blast are hit too.

The user also briefly tried 64 su with a density of about 27, then settled on this.

## Implementation impact
New damage and radius. The fire cycle (one shell every 6.5 s) is still the old placeholder, to set next.

## Verification
- A shell landing among infantry hits everything within 96 su of the impact point, with light infantry fully inside taking about 15 each.
