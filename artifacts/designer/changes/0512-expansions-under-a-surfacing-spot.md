# 0512 — An expansion can be placed under a surfacing Transport's spot

- **Date**: 2026-11-29T12:00:00-05:00
- **Answers**: Q0219
- **Docs**: `systems/units.md > UnitCollision > Underground Collision` (Reserved while surfacing)

## What changed and why
The user chose option 1, as built. A surfacing unit's reserved spot keeps out **ground units and surface buildings** only. An underground Syndicate expansion can still be placed beneath it, as beneath any ground unit.

## Implementation impact
None. Remove `Placeholder (Q0219)`.

## Verification
While a Transport surfaces inside a Tunnel Area, place an expansion under it. The placement is accepted.
