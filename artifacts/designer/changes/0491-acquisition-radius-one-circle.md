# 0491 — Acquisition reach as one fixed radius from the centre

- **Date**: 2026-11-28T16:45:00-05:00
- **Answers**: Q0196, Q0197 (refines 0490)
- **Docs**: `systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle > Acquisition reach`

## What changed and why
The user wanted one value per unit, since a unit's size is known. **This refines 0490:** the reach is no longer two tests measured differently, but **one fixed radius from the unit's centre**, and a target is in reach when its **edge** is within it. The radius is the larger of:
- the **unbuffed SightRange − 1 GU**;
- **weapon Range + half the unit's Silhouette's shorter side**.

The hull reaches at least half its shorter side in every direction, so anything inside the weapon part is truly within edge-to-edge weapon range.

The radius changes only when research changes Range or SightRange, never with a buff. Everything else in 0490 stands.

## Implementation impact
- Compute the radius per unit type, and recompute it when a research changes Range or SightRange.
- Scan with one centre-to-edge test.

## Verification
- **Gunner** (24 su wide, Range = Sight = R): its radius is R + 12 su. An enemy whose edge is 12 su beyond R from the Gunner's centre is acquired.
- **Sight buff:** the radius is the same buffed or unbuffed.
- **Long vehicle:** for a vehicle longer than it is wide, the weapon part uses half the width, so a target acquired dead ahead can be hit without moving.
