# 0751 — Rocketman cycle 2.5 s

- **Date**: 2026-12-16T20:00:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships > Attack feel` (Anchor); `factions/gdo/units/rocketman.md` (Normal attack)

## What changed and why
The user set the Rocketman's whole attack cycle to **2.5 s**: one missile, 100 total over 32 su, every 2.5 s. Per target caught, that is about:

| Target | DPS |
|---|---|
| Light infantry | 7.1 |
| Heavy infantry | 16.4 |
| Anything covering the blast | 40 |

A blast that catches several units multiplies these figures.

## Implementation impact
- **Rocketman cycle: 2.5 s** (40 frames at 16 fps). The current placeholder phases add up to 2 s and must change; the phase split is still to set.
- Target Lock missiles use the same cycle.

## Verification
- A Rocketman firing at a stationary dummy launches one missile every 2.5 s.
