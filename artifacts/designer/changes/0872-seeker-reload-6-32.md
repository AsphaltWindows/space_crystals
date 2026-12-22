# 0872 — Seeker Reload 0.1875 s: a 0.5 s cycle (replaces 0869's 7/32)

- **Date**: 2026-12-22T19:35:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/seeker.md` (attack timings); `systems/units.md > Light vehicle relationships > Damage`

## What changed and why
The user changed the Seeker's Reload from 0869's 0.21875 s to **0.1875 s (6/32)**. Aim 0.125, Firing 0.0625 and Cooldown 0.125 are unchanged.

The **whole cycle is 0.5 s**. At 5 damage per shot that is **10 damage per second** before armour, 8 against PointArmor 1.

## Implementation impact
Reload 7/32 → 6/32 s.

## Verification
A Seeker fires exactly 2 shots per second.
