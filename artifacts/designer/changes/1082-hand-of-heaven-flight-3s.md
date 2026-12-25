# 1082 — Hand of Heaven: flight time 3 s

- **Date**: 2026-12-25T11:45:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/hand_of_heaven.md` (Flight; phase profile; Placeholder stats: FlightTime); `systems/combat.md > ProjectileSpeed` (the exception)

## What changed and why
**This replaces 1080's 4 s.** The user lowered the missile's fixed flight time to **3 s**, after the designer's corrected check showed that every projectile with settled stats lands in under 1 s, even at full range. The flight is still a parabola with the same time at every distance.

## Implementation impact
- FlightTime 4 s → **3 s**. Its horizontal speed is distance ÷ 3 s, from about 85 su/s at MinRange (4) to about 299 su/s at Range 14.
- Everything else in 1080 stands.
- **For the Art Director**: the missile's arc in flight lasts 3 s.

## Verification
- A missile fired at any distance within Range lands 3 s after launch.
