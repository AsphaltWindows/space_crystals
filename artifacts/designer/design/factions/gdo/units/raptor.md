# Raptor
GDO light missile vehicle produced at the Factory — a Humvee-like wheeled vehicle with a missile launcher turret. Like a Rocketman whose missiles are always homing. Does not carry infantry.

**Ground and air again** (user, 2026-12-22; it was ground only 2026-12-18 to 12-22, 0840, reverted): the **Twister costs a Supply**, so the Raptor is GDO's **Supply-free** anti-air vehicle. It **stays as designed**: guided (homing) missiles at both ground and air (user, 2026-12-22; the designer's anti-vehicle striker idea not taken).

**Look** (user, 2026-12-22, for the Art Director; **look only**): **standard issue**: outer-zone **approved / licensed defence equipment built by private companies**. A Humvee-like wheeled vehicle with a missile launcher turret: **a box of tubes**, not an open rail launcher (user, 2026-12-22), within the GDO look (corporate, branded, standardized: factions/gdo/units/peacekeeper.md).

## Entity Type - Unit
## Faction - GlobalDefenseOrganization
## Produced at - Factory
## UnitBase - WheeledVehicle (fast, fixed turn radius, can reverse, directional armor)

## TurretAttributes:
- TurnAngle: **60°** full arc (±30° from the vehicle's facing) — placeholder. Deliberately narrow: an intentional exception, since WheeledVehicles typically have wide to full turret arcs.
- TurnRate: placeholder below

## AttackAttributes:
- AttackType: HeadDisjointed (homing missiles — track the target, cannot miss)
- TargetDomain: Universal (ground and air) (user, 2026-12-22: restored; Ground 2026-12-18 to 12-22)
- TargetType: **AoE** (user, 2026-12-22: **homing area damage**; was single target): each missile bursts on its target. **Domain of the burst** (designer reading, as the Rocketman's locked missiles): fired at an air unit it hits only air units; at a ground target, only ground objects. **Damage 30 total over AoERadius 24 su** (user, 2026-12-22; Q0317; first set at 40 the same day): about 9.5 to a light infantry unit fully inside.
- Damage, Range, ProjectileSpeed, timings: placeholders below

## Transport - none (does not carry infantry)

Role vs Rocketman: both fire missiles at ground and air; the main difference is mobility — the Rocketman is slow infantry, the Raptor is **very fast**.

## Research upgrades
(user, 2026-12-13) Arsenal: **Missile Weapons**. Advanced Mechanics: **Vehicle Plating**. Career Campus: **Improved Communications**: SightRange 7 → **9** grid units (factions/gdo/structures/career_campus.md > Improved Communications). Lines: factions/gdo/structures/arsenal.md, advanced_mechanics.md, career_campus.md > Research. Per-level bonuses: Upgrades per level, in the stats (core/tech_and_research.md > Upgrade stats).

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Silhouette **96x52 su** (length x width; user, 2026-12-22, given as "52 x 96", read with the longer side as length; area ×8.72 a light infantry unit for the FullArmor rule; was 48x32); MaxHP **130** (user, 2026-12-22; light vehicle toughness: Raptor 130 > Seeker 115 > Bike 85, Lancer 80 + 20 Shields; was 110); PointArmor 1, FullArmor **about 8.72** (by the area rule: PointArmor × ×8.72; systems/units.md > FullArmor, 0860; was written 1, stale); SightRange **7 grid units** (user, 2026-12-22: kept); Groupable true; UnitControlCost 2.
- **Upgrades per level** (attack bonus set by the user, 2026-12-22; first written as designer placeholders, 2026-12-13): **+4** Damage (Missile Weapons; user, 2026-12-22; was +2; on its 30 area burst); +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Vehicle Plating).
- FixedTurnRadiusMovement: MinimumTurnRadius **112 su** (1.75 grid units; user, 2026-12-22; was 80 su); ForwardMaxSpeed **288 su/s** (4.5 grid units per second); ForwardAcceleration **360 su/s²** (top speed in 0.8 s); ReverseMaxSpeed **224 su/s**; ReverseAcceleration **560 su/s²** (reverse top in 0.4 s); Deceleration **720 su/s²** (stops from top speed in 0.4 s) (user, 2026-12-22, light vehicle numbers pass: designer's proposal sped up about 20% at the user's request, reverse raised by the user; times are from standstill to top speed and from top speed to a stop; was per-frame values at 16 fps: 10, 1, 3, 0.5, 1).
- Turret TurnRate **480° per second** (user, 2026-12-22: turrets turn much faster, especially narrow ones; was 10°/frame at 16 fps, 160°/s).
- Attack: Damage **30** total over **AoERadius 24 su** (user, 2026-12-22; homing area burst; briefly 40; was 14 single target); Range **5 grid units** (user, 2026-12-22: light vehicle ranges Lancer 2, Seeker 4, Raptor 5, Assault Bike 6, placed on the infantry ladder: systems/units.md > Light vehicle relationships; was 6); MinRange 0; ProjectileSpeed **728 su/s** (11.375 grid units per second; user, 2026-12-22; homing, so at its Range of 5, 320 su, a missile lands after about 0.44 s on a still target; was 14 su/frame at 16 fps, 224 su/s); **Aim 0.375 s, Firing 0.125 s, Cooldown 0.25 s, Reload 1.0 s** (user, 2026-12-22: Aim raised, Reload cut; was Aim 4, Firing 2, Cooldown 4, Reload 22 frames at 16 fps, one missile per 2 s): **whole cycle 1.75 s**, about **17.1 area damage per second**.
- Cost: Factory, **175 Space Crystals** (user, 2026-12-22; was 100); UnitControlCost **2** (user, confirmed); build time **15 s** (user, 2026-12-22; kept).
- ObjectInterfaceState: BasicCombatUnitInterfaceState.
