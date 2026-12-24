# 1020 — Laser Battery: deploy 1.5 s; 250 crystals, 25 s

- **Date**: 2026-12-24T19:55:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/laser_battery.md > Placeholder stats` (Deploy, Cost), `factions/syndicate/structures/vehicle_assembly.md`

## What changed and why
The user set:
- **Deploy and undeploy at 1.5 s each** (was 3 s), shorter than the Artillery Rig's 3 s;
- **cost 250 Space Crystals** (was 200), **build time 25 s** (unchanged).

## Implementation impact
New deploy times and cost.

## Verification
- A Laser Battery deploys in 1.5 s and undeploys in 1.5 s.
- Building one costs 250 crystals and takes 25 s.
