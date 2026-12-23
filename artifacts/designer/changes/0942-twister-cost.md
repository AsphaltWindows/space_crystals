# 0942 — Twister cost: 150 crystals + 1 Supply, 15 s, Unit Control 3

- **Date**: 2026-12-23T23:58:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/twister.md > Placeholder stats` (Cost, UnitControlCost), `factions/gdo/structures/factory.md > Produces`, `systems/units.md > Non-treaded vehicle relationships`

## What changed and why
The user set the Twister's cost:
- **150 Space Crystals + 1 Supply** (was 125 + 1 Supply);
- **15 s** build time, the same as the Raptor (was 320 frames at 16 fps, 20 s);
- **Unit Control 3** (was 2).

The Factory's list had left out the Supply; it's now corrected.

## Implementation impact
New cost, build time and Unit Control for the Twister. The Supply is unchanged.

## Verification
- Queue a Twister at the Factory: 150 crystals and 1 Supply are taken, and it comes out after 15 s.
- It uses 3 Unit Control.
