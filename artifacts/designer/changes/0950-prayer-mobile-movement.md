# 0950 — Prayer-mobile movement

- **Date**: 2026-12-24T01:20:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/prayer_mobile.md > Placeholder stats` (FixedTurnRadiusMovement), `systems/units.md > Non-treaded vehicle relationships`

## What changed and why
The Prayer-mobile gets its own movement, as promised in Q0323. It replaces the as-built values (96 su/s forward, 48 reverse, radius 64).

| | Value |
|---|---|
| ForwardMaxSpeed | **240 su/s** (as the Shadebringer and Twister) |
| ForwardAcceleration | **240 su/s²** (top speed in 1 s) |
| Deceleration | **480 su/s²** (stops in 0.5 s) |
| ReverseMaxSpeed | **210 su/s** |
| ReverseAcceleration | **210 su/s²** (reverse top in 1 s) |
| MinimumTurnRadius | **112 su** (the Raptor's) |

Why 240: the user said it doesn't need to keep up with infantry fully augmented for Metabolism without Constitution, the 5 HP extreme. At 240 it keeps up with plain and Inspired infantry, and with Improved Metabolism up to about Level 1.

## Implementation impact
- New movement values.
- Suppress aimed outside its arc still makes it drive round, now on a 112 su circle.

## Verification
- A Prayer-mobile reaches 240 su/s in about 1 s and stops in about 0.5 s.
- It reverses at up to 210 su/s, reached in about 1 s.
- It turns as tightly as a Raptor.
