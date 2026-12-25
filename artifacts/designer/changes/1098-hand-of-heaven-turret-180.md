# 1098 — Hand of Heaven: turret turns 180°/s

- **Date**: 2026-12-25T14:35:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/hand_of_heaven.md` (Placeholder stats: Turret TurnRate)

## What changed and why
The user wants the launcher to turn faster than the vehicle. Its TurnRate is now **180°/s**, just above the hull's ~172°/s spin at rest and the same as the Laser Battery's deployed turret. It crosses its whole 20° arc in about 0.11 s.

## Implementation impact
- Turret TurnRate: 4°/frame at 16 fps (64°/s) → **180°/s**. TurnAngle stays 20° total.

## Verification
- A Hand of Heaven whose target moves within its 20° arc keeps the launcher on it without turning the hull.
