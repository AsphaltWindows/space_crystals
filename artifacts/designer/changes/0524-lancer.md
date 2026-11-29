# 0524 — The Lancer: light all-rounder infantry with a 3-missile homing salvo

- **Date**: 2026-11-29T14:45:00-05:00
- **Answers**: —
- **Docs**:
  - `factions/colonists/units/lancer.md` (complete)
  - `factions/colonists/structures/bio_portal.md > Produces`
  - `README.md`, `factions/colonists/units/README.md`

## What changed and why
The user set the Lancer's role: an **all-rounder**, **lighter** than the Legionnaires (LightInfantry), with a **range similar to the Rifle Legionnaire's**. Its attack, from 0523:
- 3 homing missiles per cycle, a multi-hit attack;
- HeadDisjointed, Universal;
- short Aim and Cooldown, moderately long Reload.

Armour applies per missile, so it is weaker against heavy armour and gains most from upgrades.

## Implementation impact
- **New unit** at the Bio Portal. It requires an Exophysics Engine, and it is the first user of Multi-hit attacks.
- **Placeholders** (designer):
  - body: 28x28 su, 40 HP, 20 shields, armour 0/0, sight 5, BeaconCapacityCost 2;
  - movement: LightInfantry, MaxSpeed 4.5, Rugged bonus 50%;
  - attack: 6 per missile, HitInterval 2, Range 4 GU, ProjectileSpeed 16;
  - phases: Aim 2, Firing 6, Cooldown 2, Reload 14 (a 24-frame cycle, about 12 DPS);
  - cost: 125 SC, 192 frames;
  - panel: BasicCombatUnitInterfaceState without Attack Ground.

## Verification
1. With an Exophysics Engine, a Bio Portal makes a Lancer.
2. Attacking a Sparrow or a Peacekeeper, it launches three homing missiles 2 frames apart, every 1.5 s.
3. Against a PointArmor 1 Peacekeeper, each missile does 5.
4. If the target dies after the first missile, the rest of that salvo is wasted.
