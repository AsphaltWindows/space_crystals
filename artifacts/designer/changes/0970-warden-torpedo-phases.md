# 0970 — Warden torpedo phases

- **Date**: 2026-12-24T04:40:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/warden.md > Placeholder stats` (Torpedoes)

## What changed and why
The user set the 1.5 s torpedo cycle: a 0.25 s Aim, a fast Firing, and the rest split evenly between Cooldown and Reload.

| Phase | Duration |
|---|---|
| Aim | 0.25 s |
| Firing | 0.125 s (the user corrected the first reading of "fast", 0.0625) |
| Cooldown | 0.5625 s (18/32) |
| Reload | 0.5625 s (18/32) |

For a turret unit, Cooldown only holds the turret still after the shot; the hull keeps moving.

## Implementation impact
New phase durations for the torpedo.

## Verification
- Against a target already in its arc, the torpedo leaves at the end of Firing, 0.375 s after the order.
- After each shot the turret holds still for about 0.56 s before it can swing to a new target.
