# Legionnaire (Rifle)

The Colonists' basic ranged combat infantry. Shares an identical physical profile with the Legionnaire (Sabre) and may convert into one at will (see Weapon Conversion below). Not directly produced — reached only by converting a Legionnaire (Sabre).

## Entity Type - Unit
## Faction - Colonists
## UnitBase - HeavyInfantry

## Silhouette - near-circle, **41 su across** (HeavyInfantry standard: systems/units.md > Infantry by faction; user, 2026-12-15; was a 36x36 square)
## MaxHP - 70
## MaxShields - 10
## PointArmor - 0
## FullArmor - 0
## Upgrades per level - +1 Damage (Energy Weapons; factions/colonists/structures/fusion_core.md > Research); +1 / +1 armour (Adaptive Suits; factions/colonists/structures/structural_analyzer.md > Research) (designer placeholders, 2026-12-14).
## SightRange - 5 grid units
## Destructible - true
## Groupable - true
## BeaconCapacityCost - 2

## UnitBaseAttributes[HeavyInfantry]:
- TurnRate: 90 degrees/frame (placeholder, 2026-12-15; was 180: systems/units.md > StrideMovement)
- Stride: the default placeholder stride (StrideMovement; no Acceleration/Deceleration)
- MaxSpeed: 5 space units/frame

## TurretAttributes - None

## AttackAttributes:
- AttackType: FullyConnected (Ranged)
- TargetDomain: Ground
- TargetType: SingleTarget
- Damage: 10
- Range: 4 grid units (placeholder; **must be longer than the Peacekeeper's**: tier with the Guard and Slinger (Rifle), below the Gunner and Grenadier (Base range and speed tiers); it is faster than the Peacekeeper too: systems/units.md > Infantry relationships > Kiters of the Peacekeeper; user, 2026-12-15)
- MinRange: 0
- AimDuration: 3 frames
- FiringDuration: 2 frames
- CooldownDuration: 7 frames
- ReloadDuration: 4 frames

## ObjectInterfaceState: BasicCombatUnitInterfaceState, plus:
- **R: Convert to Legionnaire (Sabre)** — Immediate command (CommandIssuingTransition). See Weapon Conversion below for eligibility and duration.
