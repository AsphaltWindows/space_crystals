# 0905 — The Bike's shell leaves at the end of Firing (0878's check corrected)

- **Date**: 2026-12-23T03:20:00Z
- **Answers**: Q0322
- **Docs**: — (no doc change; `systems/mechanics/multi_hit_attacks.md` and `systems/combat.md > DoublyDisjointed` already say it)

## What changed and why
The docs already answer this: **the end of Firing**, as built.
- A single-hit attack's delivery happens at the end of Firing. For a DoublyDisjointed attack, that delivery is the projectile spawning.
- The target point is locked at the end of Aiming.

The Bike's shell therefore leaves **0.25 s** after it starts aiming (Aim 0.125 + Firing 0.125). 0878's Verification line ("0.125 s") was the designer's slip, and it has been corrected in place.

## Implementation impact
None.

## Verification
A Bike's shell leaves 0.25 s after it starts aiming at a fresh target.
