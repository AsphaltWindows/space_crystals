# 0529 — The Plasma Turret: instant plasma streak, single target, ground only

- **Date**: 2026-11-30T09:00:00-05:00
- **Answers**: —
- **Docs**:
  - `factions/colonists/structures/plasma_turret.md` (AttackAttributes, Placeholder stats)
  - `factions/colonists/structures/skysling.md` (panel)
  - `factions/colonists/economy.md > Warp In > Constructs List`
  - `README.md`

## What changed and why
The user's decisions:
- **FullyConnected**: instant, can't miss. It is drawn as a short, beam-like streak of plasma.
- **Ground only**, single target.
- A damage rhythm **in between** heavy-and-slow and light-and-rapid.

This replaces the three beam options left open.

## Implementation impact
- **New defence**, requiring a Fusion Core.
- **Placeholders** (designer):
  - body: 2x2, AAAA, 250 HP, 50 shields, armour 2/8, sight 7;
  - attack: Damage 20, Range 6 GU, Aim 4, Firing 2, Cooldown 4, Reload 10 (a 1.25 s cycle, 16 DPS);
  - targeting as the Laser Turret's;
  - Warp In: 150 SC, 400 frames.
- **Panel:** none beyond selection, as for the Skysling.

## Verification
1. A Plasma Turret hits the nearest ground enemy within 6 GU every 1.25 s for 20.
2. A plasma streak is drawn at each shot.
3. It ignores aircraft.
