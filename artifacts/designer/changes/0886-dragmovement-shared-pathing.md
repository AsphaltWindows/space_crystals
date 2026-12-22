# 0886 — All DragMovement units share the Lancer's pathing: per-frame controls and optimal paths

- **Date**: 2026-12-22T22:55:00Z
- **Answers**: —
- **Docs**: `systems/units.md > DragMovement` (One pathing algorithm for all DragMovement units); `factions/colonists/units/lancer.md` (Controls per frame)

## What changed and why
The user: "all hover vehicles should share the same pathing algorithm. Including hover aircraft I think." The Lancer's model from 0885 now applies to **every DragMovement unit**, ground hover vehicles and hover aircraft alike.

**Controls per frame.** In each frame the unit may, independently and optionally:
- apply omnidirectional thrust in any direction, from 0 up to its OmniDirectionalAcceleration;
- apply forward thrust, forwards only, from 0 up to its ForwardAcceleration;
- turn either way, from 0 up to its TurnRate's limit per frame.

**Moves:** the pathing picks the optimal path over these controls, turning round where that is fastest. Designer reading: plan once, re-plan on deviation, as for StrideMovement.

So far, only the Lancer has the **Stop and Hold Position brake without turning round** rule (0884). Whether it extends to all DragMovement units is open.

## Implementation impact
- One movement planner for all DragMovement units, using each unit's own thrusts, drag and turn rate.
- Air DragMovement units (high drag, relying mostly on drag to stop) use the same planner.

## Verification
- A hover aircraft and a Lancer each given a move to a point behind them both choose their fastest manoeuvre under their own limits.
- Neither exceeds its per-frame turn or thrust.
