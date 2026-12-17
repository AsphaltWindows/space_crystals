# 0803 — Recruit mining time 1 s (again; replaces 0802)

- **Date**: 2026-12-17T05:30:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/recruit.md > Gathering` (MiningDuration, Expected throughput)

## What changed and why
The user compared how fast each faction's economy grows:
- GDO is unaffected by the new speeds.
- The Colonists and the Syndicate have fixed ceilings (one Drone per patch; one Tunnel hatch). The Syndicate grows past 12.5 per second only by building Tunnels.
- Only the Cults' income grew much faster.

The user **set the Recruit's MiningDuration to 1 s after all**. This replaces 0802 and restores 0801's value. Everything else stays: 6 starting Recruits, 0 starting Space Crystals, 12 s per Recruit at a Hall.

Designer arithmetic for a lone Recruit at a 1-tile gap: a trip of about 1.625 s, about 1.23 SC/s.

## Implementation impact
- MiningDuration changes from 0.5 s to 1 s.
- The economy re-test (0798, 0800) runs with this. Please include the **Syndicate expanding to 2–3 Tunnels**, measured against the others over time, so the factions' growth can be compared.

## Verification
A lone Recruit at a 1-tile gap completes a trip in about 1.625 s.
