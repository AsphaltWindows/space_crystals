# 0921 — Shadebringer movement

- **Date**: 2026-12-23T18:30:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/shadebringer.md > Placeholder stats` (FixedTurnRadiusMovement), `systems/units.md > Non-treaded vehicle relationships` (new section)

## What changed and why
This is the first unit of the non-treaded vehicle numbers pass, which covers the Twister, Prayer-mobile, Shadebringer and Warden, one unit at a time. The Shadebringer's movement was still November's per-frame placeholder at 16 fps. It is now:

| | Value | Old (converted) |
|---|---|---|
| ForwardMaxSpeed | **240 su/s** | 128 su/s |
| ForwardAcceleration | **300 su/s²** (top speed in 0.8 s) | 256 su/s² |
| Deceleration | **480 su/s²** (stops in 0.5 s) | 256 su/s² |
| ReverseMaxSpeed | **160 su/s** | 48 su/s |
| ReverseAcceleration | **320 su/s²** (reverse top in 0.5 s) | 128 su/s² |
| MinimumTurnRadius | **128 su** | 80 su |

Why:
- **Top speed**: the user put it "half way between fastest infantry and slowest fast vehicle", between 192 and 288. It's a getaway vehicle, but Refract and smoke carry part of the getaway.
- **Turning radius**: the user wanted it "a little bit larger than the Raptor's" (112).
- **Acceleration, braking and reverse**: the designer proposed these and the user accepted them.

## Implementation impact
- New movement values for the Shadebringer.
- At 40 su wide, it still fits through one-tile gaps.
- The trail laying and drain rule is still being discussed and is unchanged for now.

## Verification
- From a standstill, a Shadebringer reaches 240 su/s in about 0.8 s and stops from top speed in about 0.5 s.
- It reverses at up to 160 su/s.
- Its tightest turn is wider than a Raptor's and tighter than an Assault Bike's.
- It outruns every infantry unit, but Raptors and Seekers catch it.
