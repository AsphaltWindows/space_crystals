# 0795 — Rocketman build time 7 s (corrects 0794)

- **Date**: 2026-12-17T03:40:00Z
- **Answers**: —
- **Docs**: `factions/gdo/structures/barracks.md` (Produces); `factions/gdo/units/rocketman.md > Placeholder stats` (Cost)

## What changed and why
The user corrected 0794. The Rocketman costs **100 Space Crystals** and builds in **7 s**, not 10 s, the same build time as the Peacekeeper. This **replaces 0794**.

A Barracks building Rocketmen nonstop now spends about 14.3 Space Crystals per second.

## Implementation impact
The Rocketman's build time changes from 10 s to 7 s. Its cost stays at 100.

## Verification
A Rocketman comes out 7 s after it is queued.
