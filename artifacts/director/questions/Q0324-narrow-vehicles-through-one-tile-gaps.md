# Q0324 — Should a vehicle narrower than a tile be routed through one-tile gaps?

- **Date**: 2026-12-23T03:11:00Z
- **Blocking**: no. Proceeding as built: a unit's path is planned for a square as wide as its longest side, so
  the four light vehicles avoid every gap narrower than two tiles.
- **Docs**: `systems/units.md > Ground Collision`, `systems/units.md > Collision Response (Un-sticking)`,
  `factions/syndicate/units/assault_bike.md` (Silhouette)

## Question
With the new Silhouettes the Assault Bike (72 × 36 su), the Seeker (88 × 60), the Raptor (96 × 52) and the Lancer
(84 × 64) are all longer than a tile (64 su). Should the narrow ones still be routed through a one-tile gap, for
example between two buildings, or should every vehicle longer than a tile keep out of one-tile gaps?

## Context
The path search plans each unit as a square as wide as its longest side, rounded up to whole tiles, so that it can
turn anywhere along its path. Until now every light vehicle fitted in one tile. Now all four plan as two tiles wide,
as the Demolisher (80 × 56) already did: a one-tile gap is never on their path, and a base walled with one-tile gaps
lets infantry through but not these vehicles. A Bike would fit through such a gap, but would scrape at any turn
inside it (the un-sticking rule handles that).

## Options
- **Keep out of one-tile gaps (as built)**: a vehicle longer than a tile is planned as two tiles wide. One-tile gaps
  stay infantry-only, a wall-in that players can rely on.
- **Planned by its width**: the Bike and the Raptor (and any vehicle narrower than a tile) are routed through
  one-tile gaps, and scrape round the gap's turns. The Seeker and the Lancer (60 and 64 su wide) would still keep out.
- **Another rule**, for example by vehicle type.
