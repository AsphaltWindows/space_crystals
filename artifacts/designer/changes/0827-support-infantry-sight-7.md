# 0827 — The Field Engineer and the Drone Operator see 7

- **Date**: 2026-12-17T18:50:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/field_engineer.md` (stats), `factions/gdo/units/drone_operator.md` (Operator stats)

## What changed and why
The user raised these two support infantry to **SightRange 7**, the same as the basic infantry (0816):
- Field Engineer: from 5.
- Drone Operator: from 6.

The Drone Operator's drone keeps its own sight of 5 (7 with Improved Communications).

## Implementation impact
- Two SightRange values change.
- Their acquisition reach becomes 6 grid units (sight − 1), as for the other infantry (0816).

## Verification
A lone Field Engineer and a lone Drone Operator each reveal 7 grid units around themselves.
