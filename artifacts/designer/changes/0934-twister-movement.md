# 0934 — Twister movement

- **Date**: 2026-12-23T22:30:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/twister.md > Placeholder stats` (FixedTurnRadiusMovement), `systems/units.md > Non-treaded vehicle relationships`

## What changed and why
The user set the Twister's movement against the Shadebringer's. The designer supplied the exact figures where the user gave only a direction, and the user accepted them.

| | Twister | Shadebringer | Old Twister (converted) |
|---|---|---|---|
| ForwardMaxSpeed | **240 su/s** (same) | 240 | 128 |
| To top speed | **1.0 s** (slower), 240 su/s² | 0.8 s | about 0.5 s |
| Stop | **0.5 s**, 480 su/s² | 0.5 s | |
| ReverseMaxSpeed | **192 su/s** ("a bit faster") | 160 | 48 |
| To reverse top | **0.5 s**, 384 su/s² | 0.5 s | |
| MinimumTurnRadius | **128 su** (same; "turn angle" read as turning radius) | 128 | 80 |

It is still "a little slower than the Raptor" (288 su/s).

## Implementation impact
New movement values for the Twister. Its role, armament and other stats are still under review.

## Verification
- A Twister reaches 240 su/s in about 1 s, stops in about 0.5 s and reverses at up to 192 su/s.
- It turns as tightly as a Shadebringer.
