# 0555 — Overcharge through a transformation

- **Date**: 2026-12-07T20:55:00-05:00
- **Answers**: Q0238
- **Docs**: `factions/colonists/units/shield_battery.md > Overcharge` (Through a transformation)

## What changed and why
User (Q0238 option 2): Overcharge **carries over between unit forms** (a Weapon Conversion: same unit, raised MaxShields and remaining time kept), but a **unit that becomes a building loses it** (a Drone deploying into a Beacon), "because a Beacon is a building" and Overcharge is for units only. On becoming the structure, the effect ends and Shields are cut down to no more than the new maximum at once, as when it wears off.

## Implementation impact
Replaces the Director's working assumption (option 1, carries over to any form with Shields) for the Drone → Beacon case: end the Overcharge when the Drone starts deploying (it becomes a structure), clamping Shields. Unit-to-unit conversions are unchanged (kept).

## Verification
- Overcharge a Slinger (Missile) (+50 MaxShields), press R: the Slinger (Rifle) still has the raised maximum and the remaining time; it wears off on schedule.
- Overcharge a Drone, then deploy it: as it becomes a Beacon the Overcharge ends; its Shields are no higher than the Beacon's maximum at that moment.
