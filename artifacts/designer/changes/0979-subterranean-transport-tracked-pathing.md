# 0979 — Subterranean Transport uses the tracked pathing above ground

- **Date**: 2026-12-24T05:45:00Z
- **Answers**: —
- **Docs**: `systems/controls/command_behaviors.md > MovingToLocation` (Each locomotion type has its own pathing algorithm)

## What changed and why
The user confirmed that the **Subterranean Transport** is tracked: above ground it uses the **tracked vehicles' pathing algorithm** (SpeedTurnRadiusMovement), the same as the other treaded vehicles. This restates the rule that each locomotion type has its own algorithm (Q0320) and names the Transport explicitly.

## Implementation impact
None if the Transport already plans like the tracked vehicles above ground. Otherwise, it should.

## Verification
- Above ground, a Subterranean Transport plans its turns like a tracked vehicle: it slows for sharp turns or spins on the spot.
