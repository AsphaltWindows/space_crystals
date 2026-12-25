# 1056 — Prospector: 1.5 s to top speed, stops in 0.5 s, reverse 160

- **Date**: 2026-12-25T07:00:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/prospector.md` (Placeholder stats: SpeedTurnRadiusMovement)

## What changed and why
The designer proposed these values and the user accepted:
- **Acceleration 106.7 su/s²**, so top speed (160) in **1.5 s**. This matches the Bastion, which is the same size, and suits a heavily loaded, armoured vehicle.
- **Deceleration 320 su/s²**, so it stops in **0.5 s**, like every treaded vehicle so far.
- **ReverseMaxSpeed 160 su/s**, equal to MaxSpeed, with the forward acceleration. This is the treaded default (0985, 1007).

## Implementation impact
- Replaces the old per-frame values at 16 fps: Acceleration 0.4, Deceleration 1, ReverseMaxSpeed 2 (32 su/s).
- The Prospector's movement numbers are now all set: MaxSpeed 160, treads 16, TrackWidth 88, spin about 135°/s.

## Verification
- From rest, a Prospector reaches 160 su/s in about 1.5 s.
- From full speed it stops in about 0.5 s (about 40 su).
- On a Reverse order it backs up at up to 160 su/s, accelerating as it does forwards.
