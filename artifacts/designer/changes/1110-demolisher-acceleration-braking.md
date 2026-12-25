# 1110 — Demolisher: 1.0 s to top speed, stops in 0.5 s, reverse 160

- **Date**: 2026-12-25T17:50:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/demolisher.md` (Placeholder stats: SpeedTurnRadiusMovement)

## What changed and why
The user set the Demolisher's handling:
- **Acceleration 160 su/s²**: top speed (160) in **1.0 s**, like the Laser Battery and Shield Battery.
- **Deceleration 320 su/s²**: stops in **0.5 s**, as every treaded vehicle does.

**ReverseMaxSpeed 160 su/s**, with the forward acceleration, is the treaded default (0985, 1007), applied by the designer. With a 0° weapon it can back away while still facing its target.

## Implementation impact
- Replaces the old per-frame values at 16 fps: Acceleration 0.3, Deceleration 1 (about 256 su/s²), ReverseMaxSpeed 1.75 (28 su/s).
- Its movement is now fully set: MaxSpeed 160, 1.0 s / 0.5 s, treads 12, TrackWidth 68, spin about 160°/s, reverse 160.
- **Q0346**: from 160 su/s at 320 su/s², a stop takes 0.5 s over about **40 su** (the question measured 50 su at the old rate). This is still more than the Bunker band, which is now about 0 head-on at 128 long (1108). It is being raised with the user next.

## Verification
- From rest, a Demolisher reaches 160 su/s in about 1.0 s.
- From full speed it stops in about 0.5 s, over about 40 su.
- On a Reverse order it backs away at up to 160 su/s.
