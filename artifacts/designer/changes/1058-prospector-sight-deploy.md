# 1058 — Prospector: sight 6, deploy 5 s

- **Date**: 2026-12-25T07:15:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/prospector.md` (Placeholder stats: SightRange, Deploy)

## What changed and why
The user set:
- **SightRange 6 grid units**: kept, now a user value. The Bastion and Shield Battery also have 6.
- **Deploy 5 s**: was 4 s (64 frames at 16 fps). This is longer than the Artillery Rig's 3 s and the Laser Battery's 1.5 s.

## Implementation impact
- Deploy into Outpost takes **5 s** (160 frames at 32 fps), up from 4 s.
- Everything else is unchanged:
  - it is permanent, targeted (drives there, then deploys), and can't be cancelled once started;
  - damage carries over into the Outpost;
  - the Outpost's build radius applies only when deploying finishes.
- **Look**: the shell-opening animation (1052) should fit the 5 s.

## Verification
- Order a Prospector to deploy at a location. It drives there, deploys for 5 s, then becomes an Outpost.
- The GDO build area grows around the Outpost only after the 5 s.
- The Prospector reveals 6 grid units around it.
