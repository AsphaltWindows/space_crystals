# 1025 — Bastion treads: 30 su each, TrackWidth 90 (replaces 1024)

- **Date**: 2026-12-24T20:40:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/bastion.md > Placeholder stats` (SpeedTurnRadiusMovement)

## What changed and why
The user widened the Bastion's treads to **30 su each**, so **TrackWidth is 90 su** (**replaces 1024's** 24 su / 96). Under law F at 160 su/s, designer arithmetic: Length ÷ TrackWidth ≈ 1.78, so it **spins at about 140° per second**. That's a little under the Laser Battery's 143, and above the Rig's 95.

## Implementation impact
New TrackWidth.

## Verification
- A stopped Bastion turns a full circle in about 2.6 s.
