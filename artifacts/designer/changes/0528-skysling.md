# 0528 — The Skysling: air-only tower with a 5-missile homing salvo

- **Date**: 2026-11-29T15:45:00-05:00
- **Answers**: —
- **Docs**:
  - `factions/colonists/structures/skysling.md` (AttackAttributes, Placeholder stats)
  - `factions/colonists/economy.md > Warp In > Constructs List`
  - `README.md`

## What changed and why
The user's decisions:
- The Skysling is **air only**; the Plasma Turret covers the ground.
- It fires a **5-missile salvo**, a multi-hit attack, against the Slinger's 3.

My readings, flagged:
- **Homing missiles** (HeadDisjointed), like the Slinger's.
- Targeting as the Laser Turret's.

## Implementation impact
- **New defence**, requiring an Exophysics Engine.
- **Placeholders** (designer):
  - body: 2x2, AAAA, 200 HP, 50 shields, armour 2/8, sight 7;
  - attack: 8 per missile, HitInterval 2, Range 7, ProjectileSpeed 18;
  - phases: Aim 2, Firing 10, Cooldown 2, Reload 18 (a 2 s cycle, about 20 DPS);
  - Warp In: 150 SC, 400 frames.
- **Panel:** to be settled together with the Plasma Turret.

## Verification
1. A Skysling fires 5 homing missiles, 2 frames apart, every 2 s at the nearest aircraft in 7 GU.
2. It ignores ground units.
