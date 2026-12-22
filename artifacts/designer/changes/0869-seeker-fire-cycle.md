# 0869 — Seeker gun cycle: the Militant's phases, Reload 7/32 s

- **Date**: 2026-12-22T19:05:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/seeker.md` (placeholder stats: attack timings); `systems/units.md > Light vehicle relationships > Damage`

## What changed and why
The user gave the Seeker's turret the **Militant's firing phases with a shorter Reload**:

| Phase | Duration |
|---|---|
| Aim | 0.125 s |
| Firing | 0.0625 s |
| Cooldown | 0.125 s |
| Reload | **0.21875 s (7/32)** |
| **Whole cycle** | **0.53125 s** |

The user asked for 0.21 s; it was set to 7/32 so it lands on a frame at 32 fps.

At 5 damage per shot (0866) that is about **9.4 damage per second** before armour, about 7.5 against PointArmor 1. The Militant does 6.4.

## Implementation impact
New attack phase durations. The old values were 1 frame each at 16 fps (a 0.25 s cycle).

## Verification
A Seeker fires about 1.9 shots per second, 113 shots per minute.
