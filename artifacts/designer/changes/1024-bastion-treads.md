# 1024 — Bastion treads: 24 su each, TrackWidth 96

- **Date**: 2026-12-24T20:35:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/bastion.md > Placeholder stats` (SpeedTurnRadiusMovement)

## What changed and why
The user set the Bastion's treads to **24 su wide each**, flush with the sides of its 120 su body, so **TrackWidth is 96 su** (was 40). Under law F at 160 su/s, designer arithmetic: Length ÷ TrackWidth ≈ 1.67, so it **spins at about 153° per second** when stopped.

## Implementation impact
New TrackWidth. Its acceleration, deceleration and reverse are still the old per-frame values.

## Verification
- A stopped Bastion turns a full circle in about 2.4 s.
