# 0976 — Warden build time: 20 s

- **Date**: 2026-12-24T05:25:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/warden.md > Placeholder stats` (Cost), `factions/colonists/structures/heavy_portal.md`, `systems/units.md > Non-treaded vehicle relationships`

## What changed and why
The user set the Warden's build time to **20 s** (was 400 frames at 16 fps, 25 s). The Lancer takes 15 s. The Warden's full cost is now 175 Space Crystals + 50 Alloys, 20 s, Beacon Capacity 3.

The torpedo summary was also added to `systems/units.md`.

## Implementation impact
The Warden builds in 20 s at the Heavy Portal.

## Verification
- A Warden comes out of the Heavy Portal 20 s after it is started.
