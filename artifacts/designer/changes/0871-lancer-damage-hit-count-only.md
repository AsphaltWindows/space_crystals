# 0871 — The Lancer's damage is its hit count only; no distance falloff

- **Date**: 2026-12-22T19:25:00Z
- **Answers**: Q0318
- **Docs**: `factions/colonists/units/lancer.md` (Upgrades note, Upgrades per level, Attack line marked superseded)

## What changed and why
The docs already answer this: **the hit count only**.
- Damage by distance was replaced in 0838.
- Damage per hit is the uninterrupted hit count: 1, 2, 3, …, no cap (0866, 0868).

The Attack line's MaxDamage 9 / MinDamage 3 and per-second figures were left over from damage by distance. They're now marked superseded. The Energy Weapons upgrade adds **+1 to each hit** (to the count), not after a falloff.

## Implementation impact
As the Director is proceeding:
- damage = hit count (+ upgrade bonus per hit);
- no distance term.

## Verification
- A Lancer's hits do 1, 2, 3, … before armour, whatever the distance within its Range.
- With Energy Weapons level 1 they do 2, 3, 4, ….
