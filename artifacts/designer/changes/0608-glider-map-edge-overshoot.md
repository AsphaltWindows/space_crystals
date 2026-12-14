# 0608 — Glider map-edge overshoot: no cap

- **Date**: 2026-12-13T16:20:00Z
- **Answers**: Q0258
- **Docs**: `systems/units.md > UnitCollision > Air Collision` (Map edge; the "TBD: maximum overshoot" is resolved)

## What changed and why
(user, option a) No cap and no special edge behaviour: a glider's straight flight on an order ends at the edge, and the turn that follows goes as far out as its turning circle takes it (a Talon: up to about 350 su, 5½ tiles). Rationale (user): avoiding separate map-edge behaviour; a glider outside is still visible and attackable as at the nearest edge tile, so it gains nothing.

## Implementation impact
- Matches the Director's current sim (its fix ending the straight course at the edge stays). No further change.

## Verification
- A Talon attacking a target near the bottom edge flies past, crosses the edge, turns back within about 5½ tiles and comes in again; while outside it can be targeted as if at the nearest edge tile.
