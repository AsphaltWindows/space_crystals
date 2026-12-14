# 0611 — Glider map-edge overshoot: the figure is an estimate

- **Date**: 2026-12-14T09:00:00Z
- **Answers**: Q0261
- **Docs**: `systems/units.md > UnitCollision > Air Collision` (Map edge)

## What changed and why
Answered from the docs (0608's rationale): the user chose **no special map-edge behaviour** for gliders, so the rule governs (straight flight ends at the edge; the turn goes as far as the turning circle takes it) and "about 350 su at worst" was an estimate. Corrected: a turn that sweeps outward first can go out up to about **two turning radii** (~600 su for a Talon). No inward-turn rule (option a).

## Implementation impact
- None: matches the Director's assumption. Tests may bound the depth at two turning radii plus a tile.

## Verification
- A Talon crossing the edge diagonally and turning the short way outward goes out at most about 600 su, then returns.
