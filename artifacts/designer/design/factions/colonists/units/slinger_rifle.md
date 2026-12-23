# Slinger (Rifle)

(Named by the user, 2026-12-06.)

The **ground form of the Slinger**: the same infantry as the Slinger (Missile), carrying a **plasma rifle**. Not directly produced: reached only by converting a Slinger (Missile), and it may convert back at will (factions/colonists/units/weapon_conversion.md).

**Why a rifle, not a sabre** (user, 2026-12-16; confirmed after weighing a sabre): the rifle is the Legionnaire's **weaker** option, and it doesn't make sense for Slingers to be given the Legionnaire's better weapon. (Discussed: the missile form's long range already puts the Slinger in the back line, and a rifle keeps it there in both forms, without adding to melee clogging.)

**The same bulky rifle as the Legionnaire (Rifle)** (user, 2026-12-16; factions/colonists/units/legionnaire_rifle.md: thick, not too long, clunky). **Not a dedicated back-line ground unit** (user): dedicated back-line infantry for ground-against-ground fights would not be good for the Colonists, given how strong their **Shield regeneration** is in small, early engagements and how **fast** their infantry is. So its rifle stays the weaker, clunky option, not a strong ranged weapon (designer reading: the same feel as the Legionnaire's rifle).

## Entity Type - Unit
## Faction - Colonists
## UnitBase - HeavyInfantry (user, 2026-12-15: all Colonists infantry)
## Physical profile - identical to the Slinger (Missile)'s (factions/colonists/units/slinger_missile.md > Physical profile): Silhouette, MaxHP, MaxShields, armor, SightRange, UnitBaseAttributes, BeaconCapacityCost.
## TurretAttributes - None
## Upgrades per level - +1 Damage (Energy Weapons, as the Legionnaire (Rifle)'s weapon; factions/colonists/structures/fusion_core.md > Research); +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Adaptive Suits; factions/colonists/structures/structural_analyzer.md > Research) (designer placeholders, 2026-12-14; **confirmed by the user, 2026-12-16**).

## AttackAttributes (user, 2026-12-06: **the same weapon as the Legionnaire (Rifle)'s**, factions/colonists/units/legionnaire_rifle.md):
- AttackType: FullyConnected (Ranged)
- TargetDomain: Ground
- TargetType: SingleTarget
- Damage: **10** (**settled**, user, 2026-12-16; damage-per-shot ordering: systems/units.md > Infantry relationships > Damage per shot); the same gun as the Legionnaire (Rifle)
- Range: **4 grid units** (user, 2026-12-16: systems/units.md > Infantry relationships > Base range and speed tiers > Ranges; first set at 5 the same day, lowered with the whole ladder; was 4, placeholder; **the same tier as the Legionnaire (Rifle) and the Guard**, shorter than the Slinger (Missile)'s: user, 2026-12-15; systems/units.md > Infantry relationships > Base range and speed tiers)
- MinRange: 0
- AimDuration: **0.3125 s** (10/32 s) (user, 2026-12-16; earlier notes: **whole cycle 1.25 s**, as the Legionnaire (Rifle)'s, the same gun: user, 2026-12-16)
- FiringDuration: **0.0625 s** (1/16 s; the Firing of ranged weapons: user, 2026-12-16; systems/units.md > Infantry relationships > Phase splits)
- CooldownDuration: **0.4375 s** (14/32 s) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits)
- ReloadDuration: **0.4375 s** (14/32 s) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits)
- Upgrades: an energy weapon, at the Fusion Core (as the Legionnaire (Rifle)'s; designer reading).
- If the Legionnaire (Rifle)'s weapon is retuned, this one follows (designer reading of "same as the Legionnaire").

## ObjectInterfaceState: BasicCombatUnitInterfaceState, plus:
- **R: Convert to Slinger (Missile)**: a mode switch (factions/colonists/units/weapon_conversion.md).
