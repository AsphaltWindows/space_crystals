# 0877 — Assault Bike mortar 90 every 3 s; Lancer hits every 0.75 s

- **Date**: 2026-12-22T20:45:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/assault_bike.md` (placeholder stats: Mortar); `factions/colonists/units/lancer.md` (placeholder stats: Attack timings); `systems/units.md > Light vehicle relationships > Damage`

## What changed and why
The user set:
- **Assault Bike mortar: 90 total damage every 3 s** (was 120). It keeps its 48 su blast (= the Grenadier's).
  - That's about 7.1 to a light infantry unit fully inside, and 30 area damage per second.
  - Phases in seconds: Aim 0.5, Firing 0.125, Cooldown 0.25, Reload 2.125 (the old frame values converted).
- **Lancer: one hit every 0.75 s** (was 0.5 s).
  - Designer reading: the short Aim, Firing and Cooldown (0.0625 s each) are kept, and Reload is 0.5625 s.
  - With the 1, 2, 3, … ramp, the Lancer passes the Seeker's 10 per second at its 8th hit, about 5.25 s in. By then it has dealt 36 in total (designer arithmetic, before armour).

## Implementation impact
- Bike Damage 120 → 90. Timings as before, now written in seconds.
- Lancer Reload lengthened so the cycle is 0.75 s.

## Verification
1. A Bike fires one shell every 3 s. A light infantry unit fully inside the blast takes about 7.1.
2. A Lancer's beam hits every 0.75 s.
