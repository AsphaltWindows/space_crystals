# Legionnaire (Rifle)

The Colonists' basic ranged combat infantry. Shares an identical physical profile with the Legionnaire (Sabre) and may convert into one at will (see Weapon Conversion below). Not directly produced — reached only by converting a Legionnaire (Sabre).

**When it's used** (user, 2026-12-16): **when melee is clogged**, or by **low-health Legionnaires that get pulled back** (factions/colonists/units/legionnaire_sabre.md > Gameplay uses).

**Rifle** (user, 2026-12-15): **a bit clunky**: **more bursty than the Guard's** but **lower overall DPS**, with its cycle **skewed towards Aim and Cooldown** (the less control-friendly phases: systems/combat.md > AttackPhase). **Clunkier than the Guard and the Peacekeeper, less clunky than the Gunner.**

**Look** (user, 2026-12-15): Legionnaires wear **combat suits**, sleek and form-fitting, and a **closed helmet** of pearl armour with a dark visor the eyes glow through (user, 2026-12-16; A0004; the Colonists species: factions/colonists/overview.md > Look (species)). **The gun** (user, 2026-12-16): **bulky, not too long but thick**, something like a Halo Covenant launcher. **A separate weapon from the sabre**: holstered in Sabre form; in Rifle form the sabre is **sheathed at the hip** (user, 2026-12-16), which tells it apart from a Slinger (Rifle).

## Entity Type - Unit
## Faction - Colonists
## UnitBase - HeavyInfantry

## Silhouette - near-circle, **41 su across** (HeavyInfantry standard: systems/units.md > Infantry by faction; user, 2026-12-15; was a 36x36 square)
## MaxHP - 80 (**settled**, user, 2026-12-16; was 70: systems/units.md > Infantry relationships > Toughness)
## MaxShields - 15 (**settled**, user, 2026-12-16: "we should not just be randomly giving units a bunch of shields"; was 10)
## PointArmor - 0 (**settled**, user, 2026-12-16)
## FullArmor - 0 (**settled**, user, 2026-12-16)
## Upgrades per level - +1 Damage (Energy Weapons; factions/colonists/structures/fusion_core.md > Research); +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Adaptive Suits; factions/colonists/structures/structural_analyzer.md > Research) (designer placeholders, 2026-12-14; **confirmed by the user, 2026-12-16**).
## SightRange - **7 grid units** (user, 2026-12-17: all basic infantry and the Rocketman see 7; was 5)
## Destructible - true
## Groupable - true
## BeaconCapacityCost - 2

## UnitBaseAttributes[HeavyInfantry]:
- TurnRate: 90 degrees/frame (placeholder, 2026-12-15; was 180: systems/units.md > StrideMovement)
- Stride: the default placeholder stride (StrideMovement; no Acceleration/Deceleration)
- MaxSpeed: **176 su/s** (2.75 grid units per second; tier 2, as the Sabre form and the Slinger) (user, 2026-12-16; systems/units.md > Infantry relationships > Base range and speed tiers)

## TurretAttributes - None

## AttackAttributes:
- AttackType: FullyConnected (Ranged)
- TargetDomain: Ground
- TargetType: SingleTarget
- Damage: **10** (**settled**, user, 2026-12-16; damage-per-shot ordering: systems/units.md > Infantry relationships > Damage per shot)
- Range: **4 grid units** (user, 2026-12-16: systems/units.md > Infantry relationships > Base range and speed tiers > Ranges; first set at 5 the same day, lowered with the whole ladder; was 4, placeholder; **longer than the Peacekeeper's**: tier with the Guard and Slinger (Rifle), below the Gunner and Grenadier (Base range and speed tiers); it is faster than the Peacekeeper too: systems/units.md > Infantry relationships > Kiters of the Peacekeeper; user, 2026-12-15)
- MinRange: 0
- AimDuration: **0.3125 s** (10/32 s) (user, 2026-12-16; earlier notes: **cycle skewed to Aim and Cooldown**, more damage per shot than the Guard, lower DPS than it: user, 2026-12-15; with the Guard's 0.75 s cycle, the Rifle's cycle must be **longer than 0.9375 s**: designer arithmetic, 2026-12-16; **whole cycle 1.25 s**, **8 damage per second** before armour, the Peacekeeper's: user, 2026-12-16, skewed to Aim and Cooldown)
- FiringDuration: **0.0625 s** (1/16 s; the Firing of ranged weapons: user, 2026-12-16; systems/units.md > Infantry relationships > Phase splits)
- CooldownDuration: **0.4375 s** (14/32 s) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits)
- ReloadDuration: **0.4375 s** (14/32 s) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits)

## ObjectInterfaceState: BasicCombatUnitInterfaceState, plus:
- **R: Convert to Legionnaire (Sabre)** — Immediate command (CommandIssuingTransition). See Weapon Conversion below for eligibility and duration.
