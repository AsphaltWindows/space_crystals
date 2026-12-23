# 0878 — Assault Bike mortar: 80 every 2 s, with a quite short Aim (replaces 0877's Bike half)

- **Date**: 2026-12-22T21:00:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/assault_bike.md` (placeholder stats: Mortar); `systems/units.md > Light vehicle relationships > Damage`

## What changed and why
The user changed the Bike's mortar to **80 total damage every 2 s** (0877 had 90 every 3 s), with **a quite short Aim**. That's about 6.3 to a light infantry unit fully inside, and 40 area damage per second.

**Designer reading of "quite short":** Aim **0.125 s**, the Grenadier's. Firing is 0.125 s, Cooldown 0.25 s and Reload 1.5 s, for a 2 s cycle.

0877's Lancer half (a hit every 0.75 s) stands.

## Implementation impact
- Damage 90 → 80.
- New phase durations: Aim 0.125, Firing 0.125, Cooldown 0.25, Reload 1.5 s.

## Verification
- A Bike fires one shell every 2 s.
- Its shell leaves 0.25 s after it starts aiming at a fresh target, at the end of Firing (corrected by 0905, Q0322; first written 0.125 s).
