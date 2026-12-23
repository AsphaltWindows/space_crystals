# 0983 — Artillery Rig size: 184 × 120

- **Date**: 2026-12-24T06:30:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/artillery_rig.md > Placeholder stats` (Silhouette)

## What changed and why
The user set the Artillery Rig's Silhouette to **184 × 120 su** ("bigger" than the designer's 120 × 80; was 64 × 48). It's "a beast of a machine", the biggest vehicle so far. Notes:
- The designer reads it as a rectangle; its area is ×38.6 a light infantry unit for the FullArmor rule.
- It needs **two-tile gaps** (128 su), with 4 su a side.
- With TrackWidth at ¾ of its width (90 su), it would spin at about **163° per second** at its 128 su/s top speed (designer arithmetic). TrackWidth is still to set.
- Its **deployed footprint stays the same**: the stabiliser legs stay within the 184 × 120 (user, added after this entry was first written).

## Implementation impact
New silhouette. A much larger body for collision, blasts and pathing.

## Verification
- An Artillery Rig fits through a two-tile gap but not a narrower one.
