# 0956 — Prayer-mobile cost: 125 crystals + 2 Recruits, 5 s

- **Date**: 2026-12-24T02:25:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/prayer_mobile.md > Placeholder stats` (Cost), `factions/cults/structures/junkyard.md` (production list), `systems/units.md > Non-treaded vehicle relationships`

## What changed and why
- The user kept the cost at **125 Space Crystals + 2 Recruits**.
- The build time is now **5 s**, the same as the Seeker (was 400 frames at 16 fps, 25 s).
- The Junkyard's list now includes the Prayer-mobile's cost line.

## Implementation impact
The Prayer-mobile builds in 5 s at the Junkyard.

## Verification
- With a Temple owned, build a Prayer-mobile: 125 crystals and 2 Recruits are used, and it comes out after 5 s.
