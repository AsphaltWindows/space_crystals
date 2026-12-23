# Legionnaire (Sabre)

The Colonists' basic melee combat infantry, produced at the Bio Portal. Shares an identical physical profile with the Legionnaire (Rifle) and may convert into one at will (see Weapon Conversion below).

**Gameplay uses** (user, 2026-12-16): convert to the **Rifle** **when melee is clogged**, or for **low-health Legionnaires that get pulled back**. (Designer reading: so the **Sabre** is the main fighting form, high DPS and very efficient in small engagements, and the Rifle lets Legionnaires keep contributing from behind.)

**Sabre** (user, 2026-12-15): an **energy weapon** with **high overall DPS** (Sabres are very efficient in small engagements: systems/units.md > Infantry relationships). **Two-handed and curved** (user, 2026-12-16). In Rifle form it is **sheathed at the hip** (user, 2026-12-16; replaces the same day's "turns off like a lightsaber"), so it stays visible. (Designer reading: a physical curved blade whose energy edge is lit while drawn.)

**Look** (user, 2026-12-15): Legionnaires wear **combat suits**, sleek and form-fitting, and a **closed helmet** of pearl armour with a dark visor the eyes glow through (user, 2026-12-16; A0004; the Colonists species: factions/colonists/overview.md > Look (species)). **Two separate weapons** (user, 2026-12-16): converting switches between the sabre (**sheathed at the hip** in Rifle form) and the **holstered** gun (factions/colonists/units/legionnaire_rifle.md). **Telling a Legionnaire (Rifle) from a Slinger (Rifle)** (user, 2026-12-16): the Legionnaire's sabre still shows while it holds the rifle: **sheathed at the hip** (user, 2026-12-16; chosen over a switched-off handle worn on the body, for readability at small size).

## Entity Type - Unit
## Faction - Colonists
## UnitBase - HeavyInfantry

## Silhouette - near-circle, **41 su across** (HeavyInfantry standard: systems/units.md > Infantry by faction; user, 2026-12-15; was a 36x36 square)
## MaxHP - 80 (**settled**, user, 2026-12-16; was 70: systems/units.md > Infantry relationships > Toughness)
## MaxShields - 15 (**settled**, user, 2026-12-16: "we should not just be randomly giving units a bunch of shields"; was 10)
## PointArmor - 0 (**settled**, user, 2026-12-16)
## FullArmor - 0 (**settled**, user, 2026-12-16)
## Upgrades per level - +2 Damage (Energy Weapons; factions/colonists/structures/fusion_core.md > Research); +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Adaptive Suits; factions/colonists/structures/structural_analyzer.md > Research) (designer placeholders, 2026-12-14; **confirmed by the user, 2026-12-16**). Shared armour with the Rifle form; each form lists its own weapon's bonus.
## SightRange - **7 grid units** (user, 2026-12-17: all basic infantry and the Rocketman see 7; was 5)
## Destructible - true
## Groupable - true
## BeaconCapacityCost - 2

## UnitBaseAttributes[HeavyInfantry]:
- TurnRate: 90 degrees/frame (placeholder, 2026-12-15; was 180: systems/units.md > StrideMovement)
- Stride: the default placeholder stride (StrideMovement; no Acceleration/Deceleration)
- MaxSpeed: **176 su/s** (2.75 grid units per second; tier 2, as the Rifle form and the Slinger) (user, 2026-12-16; systems/units.md > Infantry relationships > Base range and speed tiers)

## TurretAttributes - None

## AttackAttributes:
- AttackType: FullyConnected (Melee)
- TargetDomain: Ground
- TargetType: SingleTarget
- Damage: **12** (user, 2026-12-16; was 15; systems/units.md > Infantry relationships > Damage per shot)
- Range: melee (adjacent contact)
- AimDuration: **0.15625 s** (5/32 s) (user, 2026-12-16; earlier notes: **high overall DPS**: user, 2026-12-15; swings **not too slow**, attack rate **a little faster than the Peacekeeper's, a little slower than the Guard's**: user, 2026-12-16; **whole cycle 0.875 s**, about **13.7 damage per second** before armour: user, 2026-12-16; **half the cycle Cooldown**, the rest split evenly (designer reading: Aim, Firing, Reload about 0.146 s each): user, 2026-12-16)
- FiringDuration: **0.125 s** (4/32 s) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits)
- CooldownDuration: **0.4375 s** (14/32 s) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits)
- ReloadDuration: **0.15625 s** (5/32 s) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits)

## ObjectInterfaceState: BasicCombatUnitInterfaceState, plus:
- **R: Convert to Legionnaire (Rifle)** — Immediate command (CommandIssuingTransition). See Weapon Conversion below for eligibility and duration.
