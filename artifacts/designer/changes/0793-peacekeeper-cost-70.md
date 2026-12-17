# 0793 — Peacekeeper costs 70 Space Crystals and takes 7 s

- **Date**: 2026-12-17T03:30:00Z
- **Answers**: —
- **Docs**: `factions/gdo/structures/barracks.md` (Produces; Q: Build Peacekeeper)

## What changed and why
The Peacekeeper goes from 50 Space Crystals and 5 s to **70 Space Crystals and 7 s**. In the last playtests GDO overran every computer player, and the user found it hard to deal with too. A Barracks building Peacekeepers nonstop still spends 10 Space Crystals per second, the output of three Extraction Plates. Each Peacekeeper simply costs more and arrives later.

On the designer's strength-per-cost index (√(DPS × HP) ÷ cost), the Peacekeeper falls from 1.00 to about 0.71. That is in line with the other factions' basic units: Guard 0.59, Legionnaire 0.57–0.73.

## Implementation impact
- Cost changes from 50 to 70; build time from 5 s to 7 s.
- The Peacekeeper (Shielded) is unaffected: it costs the same as the Peacekeeper.
- Computer-player build orders and economy tests that assume 50 / 5 s need updating.

## Verification
At the Barracks, Build Peacekeeper deducts 70, and the unit comes out 7 s later.
