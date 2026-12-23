# Missile Turret
GDO defensive structure. Attacks both air and ground targets (TargetDomain: Universal — see systems/combat.md).

## Faction - GlobalDefenseOrganization
## Constructed by - DefenseSystem
## TechPrerequisite - None

## Research upgrades
(user, 2026-12-13) Arsenal: **Missile Weapons**. Advanced Mechanics: **Reinforced Structures**. Lines: factions/gdo/structures/arsenal.md, advanced_mechanics.md, career_campus.md > Research. Per-level bonuses: Upgrades per level, in the stats (core/tech_and_research.md > Upgrade stats).

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Size 1x1; SymmetryType AAAA; MaxHP 250; PointArmor 2, FullArmor 2; SightRange 7 grid units; Groupable true; Power −10; BuildRadiusExtension 0.
- **Upgrades per level** (designer placeholders, 2026-12-13): +2 Damage (Missile Weapons); +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Reinforced Structures).
- Attack: **HeadDisjointed** (homing missiles, cannot miss; user, 2026-11-27), TargetDomain Universal, SingleTarget; Damage 18; Range 6 grid units; MinRange 0; ProjectileSpeed 16 su/frame; Aim 4, Firing 2, Cooldown 4, Reload 14 frames (one missile per 24 frames).
- Targeting as the Laser Turret's (BaseAutoTargeting, closest, keeps its target).

## Detector
(user, 2026-12-13) The Missile Turret is a **detector** (systems/mechanics/stealth_and_detection.md > Detection): hidden enemy objects (invisible units; underground objects such as burrowed DrillUnits, Syndicate expansions and lowered Laser Turrets) inside its **DetectionRadius** become visible and targetable to its owner. Placeholder (designer): **DetectionRadius 6 grid units** (its Range; under its SightRange of 7).
