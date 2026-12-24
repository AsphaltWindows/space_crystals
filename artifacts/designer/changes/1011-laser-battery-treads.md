# 1011 — Laser Battery treads: 16 su each, TrackWidth 64

- **Date**: 2026-12-24T18:05:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/laser_battery.md > Placeholder stats` (SpeedTurnRadiusMovement)

## What changed and why
The user set the Laser Battery's treads to **16 su wide each**, flush with the sides of its 80 su body, so **TrackWidth is 64 su** (was 33). Under law F (1010) at 160 su/s, designer arithmetic:
- Length ÷ TrackWidth = 2.0;
- it spins at about **143° per second** when stopped;
- about 72° per second at half speed;
- it can't turn at full speed.

## Implementation impact
- New TrackWidth.
- Its acceleration, deceleration and reverse are still the old per-frame values, and will be set in its pass.

## Verification
- A stopped Laser Battery turns a full circle in about 2.5 s.
