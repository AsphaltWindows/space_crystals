# 1081 — Hand of Heaven: 20° launcher arc (kept); aims with its hull

- **Date**: 2026-12-25T11:35:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/hand_of_heaven.md` (TurretAttributes: TurnAngle; Placeholder stats: Turret)

## What changed and why
The user restated the launcher's role: "almost no turret rotation range", so it does most of its aiming by rotating the vehicle itself. The **20° total arc** (10° either side) is kept and is now a user value, no longer a placeholder.

## Implementation impact
- No value change: TurnAngle 20°.
- The turret's TurnRate is still the old 4°/frame at 16 fps (64°/s). It is reviewed with the attack numbers.
- The approach rule (Q0273) is unchanged: it turns its hull, in place when faster, to bring a target inside the 20° arc.

## Verification
- Order an attack on a target outside its front 20°. The Hand of Heaven turns its hull until the target is within 10° of straight ahead, then aims and launches.
