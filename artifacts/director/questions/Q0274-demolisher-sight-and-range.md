# Q0274 — The Demolisher can't see the far end of its Range

- **Date**: 2026-12-15T13:21:27Z
- **Blocking**: no — nothing changes until the answer; the game keeps SightRange 8 and Range 8.
- **Docs**: `factions/colonists/units/demolisher.md` (SightRange, Range); `systems/combat.md > Range` (edge to edge); `core/vision.md` (SightRange from the object's centre)

## Question
The Demolisher's SightRange is 8 GU, "equal to its Range, so it needs no spotter on level ground", but Range is measured edge to edge and sight from the centre. A target at the far end of its Range is out of its own sight. Should it see that far?

## Context
A target 8 GU from the Demolisher's edge is at least 8 GU plus the Demolisher's half-size (its silhouette is 80 × 56 su: about 0.44 to 0.63 GU) plus the target's own half-size from its centre: outside its 8 GU disc. Alone, it can't see a target at the far end of its Range, and a target that leaves its sight ends the Attack. With pursuit braking, a lone Demolisher following a fleeing target keeps it near Range less a margin, still out of sight, so the Attack ends.

## Options
1. **Raise its SightRange** so it covers its Range from its centre on level ground (about 9 GU, or Range plus its half-length plus a typical target's).
2. **Measure its sight from its edge**, like Range (for the Demolisher only, or for every unit: a wider change).
3. **Intended**: it needs a spotter at its far Range; the doc's note changes.
