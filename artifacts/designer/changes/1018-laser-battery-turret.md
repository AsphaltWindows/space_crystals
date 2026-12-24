# 1018 — Laser Battery turret: 120° per second

- **Date**: 2026-12-24T19:35:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/laser_battery.md > Placeholder stats` (Turret)

## What changed and why
The user set the Laser Battery's turret to **120° per second** **when mobile** (was 96).

**Addendum** (user, after this entry was first written): 120 is the mobile rate; **deployed, it turns at 180° per second**, a full circle in 2 s. The mobile arc is still the placeholder 30°.

## Implementation impact
New turret rate.

## Verification
- A deployed Laser Battery's turret turns 180° in 1 s; mobile, its turret crosses its arc at 120° per second.
