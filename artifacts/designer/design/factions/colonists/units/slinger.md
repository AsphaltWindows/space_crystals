# Slinger

(Named by the user, 2026-11-29; was "Lancer": a lance suggests a beam or spear, not missiles. The name "Lancer" now belongs to the Colonists hover beam vehicle, factions/colonists/units/lancer.md, user, 2026-12-01.)

Colonists infantry produced at the Bio Portal. Fires a salvo of antimatter missiles that can hit both ground and air targets (TargetDomain: Universal).

**Role** (user, 2026-11-29): an **all-rounder**: lighter than the Legionnaires, with a similar range, covering both ground and air. Since armor applies to each missile (systems/combat.md > Multi-hit attacks), it is weaker against heavy armor and gains the most from attack upgrades.

## Entity Type - Unit
## Faction - Colonists
## UnitBase - LightInfantry (user, 2026-11-29: lighter than the Legionnaires' HeavyInfantry)
## Produced at - Bio Portal
## Unit Prerequisite - player owns at least one Exophysics Engine

## AttackAttributes (user, 2026-11-29):
- **Salvo = a multi-hit attack** (systems/combat.md > Multi-hit attacks): **HitCount 3** antimatter missiles per attack cycle, all at one target.
- AttackType: **HeadDisjointed**: the missiles **home in** (can't miss). (So no Attack Ground.)
- TargetDomain: **Universal** (ground and air).
- TargetType: SingleTarget.
- Phase profile: **short Aim**, **short Cooldown**, **moderately long Reload**.
- Range: **similar to the Rifle Legionnaire's** (user).

**Placeholder stats** (designer, 2026-11-29, user's standing permission; tune in the numbers pass):
- Silhouette **28x28 su**; MaxHP **40**; MaxShields **20** (60 in all, against a Legionnaire's 80); PointArmor 0, FullArmor 0; SightRange 5 grid units; Groupable true; **BeaconCapacityCost 2**.
- UnitBaseAttributes[LightInfantry]: TurnRate 180°/frame; Acceleration and Deceleration infinite; MaxSpeed **4.5 su/frame** (Legionnaires 5); RuggedTerrainDefenseBonus 50%.
- Attack: Damage **6 per missile** (18 per salvo); **HitInterval 2 frames**; Range **4 grid units**; ProjectileSpeed **16 su/frame**; **Aim 2, Firing 6** (deliveries at end − 4, end − 2, end), **Cooldown 2, Reload 14**: a 24-frame (1.5 s) cycle, about 12 damage per second before armor (Rifle Legionnaire: 10 per second); against PointArmor 1, 15 per salvo.
- Cost: Bio Portal, **125 Space Crystals, 192 frames (12 s)**.
- ObjectInterfaceState: BasicCombatUnitInterfaceState (no D: Attack Ground, since HeadDisjointed can't target ground).
