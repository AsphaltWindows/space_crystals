# 1019 — Laser Battery: 30° arc and surge phases kept (now in seconds)

- **Date**: 2026-12-24T19:45:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/laser_battery.md > Placeholder stats` (Turret, attack cycle)

## What changed and why
The user kept:
- the **30° mobile arc**;
- the surge phases, now written in seconds: **Aim 0.125, Firing 0.125, Cooldown 0.125, Reload 0.625** (a 1 s cycle).

They were written as frames at 16 fps (2/2/2/10), so the durations in seconds are unchanged.

## Implementation impact
None, beyond confirming the values in seconds (at 32 fps: 4/4/4/20 frames).

## Verification
- A Laser Battery surges once a second.
- A new target in its arc takes its first surge after a 0.125 s Aim.
