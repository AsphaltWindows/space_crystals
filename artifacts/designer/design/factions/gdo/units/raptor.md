# Raptor
GDO light missile vehicle produced at the Factory — a Humvee-like wheeled vehicle with a missile launcher turret. Like a Rocketman whose missiles are always homing. Does not carry infantry.

**Ground only** (user, 2026-12-18, "for now"): its homing missiles hit **ground targets only** (was ground and air). Why (user's concerns, 2026-12-18): GDO had a lot of early anti-air (the Rocketman, the Raptor and the Twister); the Rocketman and the Twister now cover it. Its further direction (e.g. an anti-vehicle striker, designer's suggestion) is open.

## Entity Type - Unit
## Faction - GlobalDefenseOrganization
## Produced at - Factory
## UnitBase - WheeledVehicle (fast, fixed turn radius, can reverse, directional armor)

## TurretAttributes:
- TurnAngle: **60°** full arc (±30° from the vehicle's facing) — placeholder. Deliberately narrow: an intentional exception, since WheeledVehicles typically have wide to full turret arcs.
- TurnRate: placeholder below

## AttackAttributes:
- AttackType: HeadDisjointed (homing missiles — track the target, cannot miss)
- TargetDomain: **Ground** (user, 2026-12-18; was Universal)
- Damage, Range, ProjectileSpeed, timings: placeholders below

## Transport - none (does not carry infantry)

Role vs Rocketman: both fire missiles (the Raptor's at ground only since 2026-12-18); the main difference is mobility — the Rocketman is slow infantry, the Raptor is **very fast**.

## Research upgrades
(user, 2026-12-13) Arsenal: **Missile Weapons**. Advanced Mechanics: **Vehicle Plating**. Career Campus: **Improved Communications**: SightRange 7 → **9** grid units (factions/gdo/structures/career_campus.md > Improved Communications). Lines: factions/gdo/structures/arsenal.md, advanced_mechanics.md, career_campus.md > Research. Per-level bonuses: Upgrades per level, in the stats (core/tech_and_research.md > Upgrade stats).

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Silhouette 48x32 space units; MaxHP 110; PointArmor 1, FullArmor 1; SightRange 7 grid units; Groupable true; UnitControlCost 2.
- **Upgrades per level** (designer placeholders, 2026-12-13): +2 Damage (Missile Weapons); +1 / +1 armour (Vehicle Plating).
- FixedTurnRadiusMovement: MinimumTurnRadius 80 su; ForwardMaxSpeed **10 su/frame** (very fast); ForwardAcceleration 1; ReverseMaxSpeed 3; ReverseAcceleration 0.5; Deceleration 1.
- Turret TurnRate 10°/frame.
- Attack: Damage 14; Range 6 grid units; MinRange 0; ProjectileSpeed 14 su/frame; Aim 4, Firing 2, Cooldown 4, Reload 22 frames (one missile per 32 frames).
- Cost: Factory, 100 Space Crystals, 240 frames.
- ObjectInterfaceState: BasicCombatUnitInterfaceState.
