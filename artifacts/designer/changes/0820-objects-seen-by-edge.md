# 0820 — An object counts as seen when any part of it is in sight

- **Date**: 2026-12-17T17:30:00Z
- **Answers**: Q0301
- **Docs**: `core/vision.md > Visible > Objects seen by their edge` (new)

## What changed and why
The user chose the Director's option B. An object **counts as seen when any part of it** (a unit's Silhouette, a structure's footprint) is within one of the player's SightRanges. Distance is measured from the eye's centre to the object's **edge**, as Range is, with the ElevationModifier.

Sight and Range now use the same measure, so a unit whose sight equals its Range always sees what it can shoot. This covers the Demolisher against a Bunker at 8 and the Rocketman at 7. The Demolisher's "needs no spotter on level ground" (`factions/colonists/units/demolisher.md`) and `systems/combat.md`'s "sees to the end of its Range" are now true as written.

**What being seen gives:**
- A seen object is **targetable** (by order and by acquisition) and **selectable**, with its live InfoPanel.
- **It is not revealed whole** (user). Drawing stays per tile, so a structure's parts on non-Visible tiles keep their fogged, last-known look.

**Designer readings, to be confirmed:**
- Seen enemy **units** are drawn live (they cover about a tile at most).
- The 0.5 s Fog delay applies to seen objects too.

**Unchanged:**
- Tile visibility still uses tile centres.
- Hidden objects still need detection.

## Implementation impact
- Add a seen-object rule beside the tile rule. Targeting, acquisition, selection and the InfoPanel follow it.
- The client draws structures by tile visibility as now. It draws a seen enemy unit live even on a tile that isn't Visible.
- Tile visibility is unchanged, so tile-based tests stay as they are.

## Verification
1. On level ground, a lone Demolisher 8 grid units from a Bunker's edge, with no spotter, can be ordered to attack the Bunker, and does so on attack-move.
2. In that position, the Bunker is selectable and shows live HP (corrected by 0909, Q0325: an enemy Bunker does not show its occupants; first written "and occupants").
3. The part of the Bunker away from the Demolisher still looks fogged.
4. A lone Rocketman sees, and auto-attacks, an enemy structure whose edge is 7 grid units away.
