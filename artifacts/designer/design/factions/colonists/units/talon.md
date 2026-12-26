# Talon

(Named by the user, 2026-12-06.)

(user, 2026-12-06) The Colonists' **all-round combat glider**, built at the Star Portal: it fires **plasma bolts** at **air and ground** targets from a **moderately narrow turret**, with **unlimited ammo**, and has a **wide turning circle** for its speed.

**Role** (user, 2026-12-06): an **all-rounder** (chosen over anti-air only). The Colonists' first combat aircraft, and their only fast mobile unit that hits air.

**Concept** (user, 2026-12-06): a **hybrid space/atmosphere fighter**. Built for both, it is a little **slower** than the GDO's Dragonfly, a fighter specialized for atmospheric combat, and **less manoeuvrable** than the Sparrow. The placeholders follow this: MaxSpeed 11 against the Dragonfly's 14; full-speed turn radius about 300 su against the Sparrow's 200.

## Entity Type - Unit
## Faction - Colonists
## UnitBase - Glider (must keep moving; circles when idle; systems/units.md)
## Produced at - Star Portal (no Unit Prerequisite beyond the Star Portal). It comes out of the portal's energy doorway already flying (designer reading: it materializes in the air at the portal's centre and flies out like any portal unit, factions/colonists/structures/README.md > Portal Exits) and **never lands**.

## TurretAttributes (user, 2026-12-06):
- TurnAngle: **60° total** (**±30°** from its facing): a little wider than the Sparrow's 45°.
- TurnRate **8°/frame** (placeholder).

## AttackAttributes (user, 2026-12-06):
- AttackType: **FullyConnected (Ranged)**: **plasma bolts** that hit the moment they are fired and **can't miss**; the bolt is drawn from the Talon to the target.
- TargetDomain: **Universal** (air and ground).
- TargetType: SingleTarget.
- **Unlimited ammo**: it never returns to rearm (the Colonists have no rearming base).
- Upgrades: an **energy weapon**, upgraded at the Fusion Core (factions/colonists/structures/fusion_core.md > Research).

## Movement (user, 2026-12-06: a **wider turn radius** than other gliders of its kind)
Flight rules as the other gliders (systems/units.md; strafing passes and loops: systems/controls/command_behaviors.md > GliderMovement exception; target lost from vision during a loop ends the Attack, Q0226).

**Placeholder stats** (designer, 2026-12-06, user's standing permission; tune in the numbers pass):
- **Upgrades per level** (designer placeholders, 2026-12-14): +1 Damage (Energy Weapons; factions/colonists/structures/fusion_core.md > Research); +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Adaptive Spaceframes; factions/colonists/structures/structural_analyzer.md > Research).
- Silhouette **48x40 su**; **SeparationRadius 56 su**; MaxHP **100**; MaxShields **60**; PointArmor **1**, FullArmor **1**; SightRange **10 grid units**; Groupable true; **BeaconCapacityCost 3**.
- GliderMovement: IdleSpeed **5 su/frame**; MaxSpeed **11 su/frame**; Acceleration 0.5; Deceleration 0.5; MaxCentripetalAcceleration **0.4 su/frame²**: tightest turn radius at full speed **about 300 su (4.7 grid units)** (Sparrow 200 su at 10; Dragonfly about 330 su at 14). Idle circle radius **1.5 grid units**.
- Sight note: a strafing loop carries it roughly 700 su (11 grid units) from its target, a little beyond its 10 GU sight, so a **lone** Talon attacking a ground target may lose it at the far end of a loop unless other units provide vision (the Q0226 rule). Tune range, sight or turn in the numbers pass if that proves annoying.
- Attack: Damage **8**; Range **5 grid units**; MinRange 0; **Aim 2, Firing 1, Cooldown 2, Reload 5**: one bolt every 10 frames, about **13 damage per second** before armor.
- Cost: Star Portal, **100 Space Crystals + 50 Essence + 25 Alloys** (types: user, 2026-12-25; amounts: designer's proposal, accepted by the user, 2026-12-25; provisional; was 175 Space Crystals), 400 frames (25 s); hotkey **Q** at the Star Portal.
- ObjectInterfaceState: BasicCombatUnitInterfaceState (Stop circles where it is; Hold Position circles there and fires only at what comes into range, as the Sparrow).
