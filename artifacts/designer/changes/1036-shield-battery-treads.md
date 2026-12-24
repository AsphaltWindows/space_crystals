# 1036 — Shield Battery treads: 12 su each, TrackWidth 48

- **Date**: 2026-12-24T22:45:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/shield_battery.md > Placeholder stats` (SpeedTurnRadiusMovement)

## What changed and why
The user set the Shield Battery's treads to **12 su each**, flush with the sides of its 60 su body, so **TrackWidth is 48 su** (was 36). Under law F at 160 su/s, designer arithmetic: Length ÷ TrackWidth = 2.0, so it **spins at about 191° per second** when stopped. That's the nimblest treaded vehicle so far (Laser Battery 143, Bastion 109, Rig 95).

## Implementation impact
New TrackWidth. Acceleration, deceleration and reverse are still old values.

## Verification
- A stopped Shield Battery turns a full circle in about 1.9 s.
