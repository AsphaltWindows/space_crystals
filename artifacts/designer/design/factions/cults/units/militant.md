# Militant

(Renamed from "Soldier", user, 2026-11-26.)

The Militant is the Cults' basic combat infantry, trained from a Recruit at the Armory. A light infantry unit with a fully connected attack effective against both ground and air targets.

**Gameplay uses** (user, 2026-12-15; numbers pass: systems/units.md > Infantry relationships):
- **Crystal-cheap, Recruit-expensive all-rounders**: little Space Crystals, but each uses up a Recruit.
- **Anti-air**: it provides the Cults' infantry anti-air attack (the Gunner can't shoot air).
- **Grows with augmentation**: **tankier with Enhanced Constitution**, **faster with Improved Metabolism** (factions/cults/augmentation.md); unaugmented it can be kited (same speed and range as the Peacekeeper).
- Its attack is **low damage, high frequency**: poor against high armour (the Gunner covers that), but it **opens fire readily** (factions/cults/units/gunner.md).

**Lore / theme** (user, 2026-12-15): a **generic grunt fighter**. Militants are given the **cheapest available equipment that still works**, and have **no particular purpose other than to man the ranks**.
- **Look** (designer reading, to confirm): a crowd fighter with cheap, mismatched, improvised kit and a light automatic weapon; it should read as numerous and expendable, plainer than the Gunner.

## Entity Type - Unit
## Faction - TheCults
## UnitBase - LightInfantry

## Silhouette - near-circle, **27 su across** (LightInfantry standard: systems/units.md > Infantry by faction; user, 2026-12-15; was a 24x24 square)
## MaxHP - 45 (**settled**, user, 2026-12-16; set 2026-12-14, was 40: room for augmentation Level 3's −4 Constitution: factions/cults/augmentation.md)
## PointArmor - 0 (**settled**, user, 2026-12-16: "45 hp 0 armor is finalized")
## FullArmor - 0 (**settled**, same)
## SightRange - **7 grid units** (user, 2026-12-17: all basic infantry and the Rocketman see 7; was 5)
## Destructible - true
## Groupable - true
## Upgrades per level - +1 Damage (Gun Tuning; also when a Recruit fires the Militant's attack from a Garrison or Bastion) (designer placeholders, 2026-12-14; **confirmed by the user, 2026-12-16**; factions/cults/structures/gunworks.md > Research)

## UnitBaseAttributes[LightInfantry]:
- TurnRate: 90 degrees/frame (placeholder, 2026-12-15; was 180: systems/units.md > StrideMovement)
- Stride: the default placeholder stride (StrideMovement; no Acceleration/Deceleration)
- MaxSpeed: **144 su/s** (2.25 grid units per second; tier 3, the Peacekeeper's) (user, 2026-12-16; systems/units.md > Infantry relationships > Base range and speed tiers); Metabolism increments change it (factions/cults/augmentation.md)
- RuggedTerrainDefenseBonus: 50%

## TurretAttributes - None

## AttackAttributes:
- AttackType: FullyConnected
- TargetDomain: Universal
- TargetType: SingleTarget
- Damage: **4** (**settled**, user, 2026-12-16; damage-per-shot ordering: systems/units.md > Infantry relationships > Damage per shot)
- Range: **3 grid units** (user, 2026-12-16: systems/units.md > Infantry relationships > Base range and speed tiers > Ranges; was 4, placeholder, and kept at 4 in the first ladder the same day, then lowered with the whole ladder; **the same as the Peacekeeper's**: user, 2026-12-15)
- MinRange: 0
- AimDuration: **0.125 s** (4/32 s) (user, 2026-12-16; earlier notes: it fires **1.6 times as often as the Peacekeeper**, whose DPS is 1.25 times the Militant's; with the Peacekeeper's 1 s cycle, the Militant's cycle is **0.625 s** (6.4 damage per second before armour): user, 2026-12-16; systems/units.md > Infantry relationships > Attack feel)
- FiringDuration: **0.0625 s** (1/16 s; the Firing of ranged weapons: user, 2026-12-16; systems/units.md > Infantry relationships > Phase splits)
- CooldownDuration: **0.125 s** (4/32 s) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits)
- ReloadDuration: **0.3125 s** (10/32 s) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits)

## ObjectInterfaceState: BasicCombatUnitInterfaceState
