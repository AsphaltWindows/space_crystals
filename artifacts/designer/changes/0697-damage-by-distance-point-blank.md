# 0697 — Damage by distance: point-blank is half the attacker's width

- **Date**: 2026-12-16T00:20:26Z
- **Answers**: Q0280 (point 3; points 1–2 in 0694)
- **Docs**: `systems/mechanics/damage_by_distance.md` (Parameters, Smooth falloff, new Point-blank bullet); `factions/colonists/units/lancer.md` (attack stats)

## What changed and why
The user chose **B**. With distance measured from the attacker's centre, no target can be at distance 0, so MaxDamage at 0 would never be dealt. MaxDamage now applies at **any distance up to half the attacker's Silhouette width** (its shorter side; a round attacker's radius). From there damage falls linearly to MinDamage at the base Range, rounded down as before. A target touching the attacker's side takes full damage.

## Implementation impact
Replaces the Director's assumption A (MaxDamage at 0). For the Lancer (48x32 su): 9 damage up to 16 su from its centre, falling linearly to 3 at Range 4 grid units (256 su), so 9 − 6 × (d − 16) / 240, rounded down, for 16 ≤ d ≤ 256. Unchanged: MinDamage beyond the base Range, the hit is measured when the damage lands, and armor and upgrades apply after the falloff. Values are placeholders.

## Verification
- A Lancer beaming a target touching its side deals the full 9 per hit (before armor), not 8.
- At its Range it deals 3, and halfway between 16 su and its Range it deals 6.
