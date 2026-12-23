# 0949 — Pursuit braking margin: 1/16 s of top speed

- **Date**: 2026-12-24T01:00:00Z
- **Answers**: Q0334 (the Margin sub-point; the main question in 0948)
- **Docs**: `systems/controls/command_behaviors.md > AttackingObject > Algorithm` (Pursuit braking > Margin)

## What changed and why
The user had the margin written in seconds. It is **the distance the unit covers in 1/16 s at its top speed**, which matches the code: 18 su for a Raptor or Seeker at 288 su/s. It was "one frame of the unit's top speed", written when the game ran at 16 fps.

## Implementation impact
None. The code already uses 1/16 s.

## Verification
None needed.
