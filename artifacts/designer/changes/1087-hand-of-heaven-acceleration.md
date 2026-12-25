# 1087 — Hand of Heaven: 1.0 s to top speed, stops in 0.5 s, reverse 192

- **Date**: 2026-12-25T12:25:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/hand_of_heaven.md` (Placeholder stats: SpeedTurnRadiusMovement)

## What changed and why
The designer proposed these values for a light shoot-and-scoot vehicle and the user accepted:
- **Acceleration 192 su/s²**: top speed (192) in **1.0 s**, as the Laser Battery and Shield Battery.
- **Deceleration 384 su/s²**: it stops in **0.5 s**, as every treaded vehicle does.
- **ReverseMaxSpeed 192 su/s** with the forward acceleration, the treaded default.

## Implementation impact
- Replaces the old per-frame values at 16 fps: Acceleration 0.5, Deceleration 1, ReverseMaxSpeed 2.5 (40 su/s).
- Its movement is now fully set: MaxSpeed 192, 1.0 s / 0.5 s, treads 16, TrackWidth 64, spin about 172°/s, reverse 192.

## Verification
- From rest, a Hand of Heaven reaches 192 su/s in about 1.0 s.
- From full speed it stops in about 0.5 s (about 48 su).
- On a Reverse order it backs up at up to 192 su/s.
