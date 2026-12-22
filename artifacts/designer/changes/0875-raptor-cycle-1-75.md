# 0875 — Raptor cycle 1.75 s: longer Aim, shorter Reload

- **Date**: 2026-12-22T20:15:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/raptor.md` (placeholder stats: attack timings); `systems/units.md > Light vehicle relationships > Damage`

## What changed and why
The user set the Raptor's attack phases:

| Phase | New | Was |
|---|---|---|
| Aim | **0.375 s** | 0.25 s |
| Firing | 0.125 s | unchanged |
| Cooldown | 0.25 s | unchanged |
| Reload | **1.0 s** | 1.375 s |
| **Whole cycle** | **1.75 s** | 2 s |

With 30 damage per burst (0874), that is about 17.1 area damage per second. The longer Aim means a short wind-up before each missile.

## Implementation impact
New attack phase durations.

## Verification
A Raptor attacking continuously fires one missile every 1.75 s, about 34 per minute.
