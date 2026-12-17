# Q0301 — Does the Demolisher see a structure to the end of its Range on its own?

- **Date**: 2026-12-17T04:55:00Z
- **Blocking**: no. Proceeding on the rules as built: the design's check (a Demolisher burns a Bunker of Rocketmen without taking a hit) is tested with another unit giving vision, as the check says "with vision".
- **Docs**: `factions/colonists/units/demolisher.md` (the SightRange line, and the Range constraint), `core/vision.md > Vision`, `systems/combat.md > Range Measurement`

## Question
Should a unit whose SightRange equals its Range see a structure whose edge is at that Range, on its own? The Demolisher's doc says its SightRange of 8 equals its Range, "so it needs no spotter on level ground", and `systems/combat.md` says such a unit "sees to the end of its Range on level ground". As built, it doesn't for a structure.

## Context
`core/vision.md > Vision` makes vision per tile: a tile is Visible while it is "within the SightRange", a disc of that radius around the object's centre. The build reads "within" as the tile's centre lying in the disc. Range, though, is measured to the target's edge (`systems/combat.md > Range Measurement`).

A structure's nearest tile centre is half a tile (32 su) inside its edge. A Demolisher whose centre is 8 grid units (512 su) from a Bunker's edge, where it can fire, therefore sees none of the Bunker's tiles: the nearest centre is 544 su away. It sees the Bunker only from about 7.5 grid units (480 su). At that distance the Bunker's Rocketmen reach the Demolisher, since they fire from the Bunker's centre at 8 with the Bunker's bonus. The 8-against-8 win of the Range constraint then needs another unit's vision.

The same half tile applies to every unit whose sight equals its Range against a structure. Since infantry sight became 7, that is also the Rocketman (Range 7).

## Options
- **A. A tile is seen when any part of it lies within the disc.** Everything sees up to half a tile further. Implementation: one rule in the vision code; every golden and many vision tests move. The Demolisher sees the Bunker from 8.
- **B. Tiles stay as they are, but an object counts as seen when any part of its footprint lies within some eye's SightRange**, measured to its edge as Range is. Implementation: a seen-object rule beside the tile rule (targeting, the selection and the client's drawing follow it); fewer tests move than with A.
- **C. Keep the rule as built; the Demolisher needs a spotter against structures.** Implementation: none; the Demolisher's doc and `systems/combat.md`'s sentence are corrected.
- **D. Raise the Demolisher's SightRange to 9.** Implementation: one value. Every other unit whose sight equals its Range keeps the half-tile gap.
