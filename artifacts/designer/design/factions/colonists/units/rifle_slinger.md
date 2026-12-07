# Rifle Slinger

(Named by the user, 2026-12-06.)

The **ground form of the Slinger**: the same light infantry as the Missile Slinger, carrying a **plasma rifle**. Not directly produced: reached only by converting a Missile Slinger, and it may convert back at will (factions/colonists/units/weapon_conversion.md).

## Entity Type - Unit
## Faction - Colonists
## UnitBase - LightInfantry
## Physical profile - identical to the Missile Slinger's (factions/colonists/units/missile_slinger.md > Physical profile): Silhouette, MaxHP, MaxShields, armor, SightRange, UnitBaseAttributes, BeaconCapacityCost.
## TurretAttributes - None

## AttackAttributes (user, 2026-12-06: **the same weapon as the Rifle Legionnaire's**, factions/colonists/units/rifle_legionnaire.md):
- AttackType: FullyConnected (Ranged)
- TargetDomain: Ground
- TargetType: SingleTarget
- Damage: 10
- Range: 4 grid units
- MinRange: 0
- AimDuration: 3 frames
- FiringDuration: 2 frames
- CooldownDuration: 7 frames
- ReloadDuration: 4 frames
- Upgrades: an energy weapon, at the Fusion Core (as the Rifle Legionnaire's; designer reading).
- If the Rifle Legionnaire's weapon is retuned, this one follows (designer reading of "same as the Legionnaire").

## ObjectInterfaceState: BasicCombatUnitInterfaceState, plus:
- **R: Convert to Missile Slinger**: a mode switch (factions/colonists/units/weapon_conversion.md).
