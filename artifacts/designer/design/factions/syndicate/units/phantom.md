# Phantom
(user, 2026-11-25) Syndicate **hovering aircraft**. It **rises vertically out of a Tier 3 Tunnel's air door** (factions/syndicate/tunnels.md > Tunnel > Look by tier). Fires a **red laser** that hits **both air and ground**. **Relatively manoeuvrable.**

## Entity Type - Unit
## Faction - TheSyndicate
## UnitBase - HoverCraft (enters and exits only through Tier 3 Tunnels' air doors) (Vertical landing archetype, systems/mechanics/aircraft_landing.md)
## Produced at - Aerospace Assembly
## TechPrerequisite - player owns at least one **Optics Lab** (user, 2026-11-25)
## Groupable - true (confirmed, Q0071)

## AttackAttributes:
- AttackType: FullyConnected (laser like other Syndicate lasers: instant, cannot miss; confirmed, Q0071)
- TargetDomain: Universal (ground and air)
- TargetType: SingleTarget (confirmed, Q0071)

## Refract (ability)
(user, 2026-12-14) Uses **Refract** (systems/mechanics/refract.md): an instant self-cast on a cooldown that makes the Phantom **invisible** for a short time; **firing its laser or using another ability ends it**. **Not castable while descending into or rising out of an air door** (user, 2026-12-14; Q0263: as the Specter): D is greyed then. **Tech gate: Refract**, researched at the Optics Lab (user, 2026-12-14; factions/syndicate/structures/optics_lab.md > Research > Refract): greyed "Requires Refract" until then. Placeholders below.

## Role
(user, 2026-11-25) **Comparable to the Guard** (a laser all-rounder against air and ground), but **somewhat squishier for its cost**, and **faster**, and of course it **flies** (over cliffs, buildings and ground units like any air unit): the airborne, mobile counterpart of the Guard.

## TurretAttributes:
- TurnAngle: **moderate, 60–90°** (user, 2026-11-25: the **total** cone, i.e. 30–45° to each side of its facing; placeholder below)

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Silhouette 44x44 space units; **SeparationRadius 52 su** (designer placeholder, 2026-11-27; Q0181: Silhouette side + 8 su); MaxHP 70; PointArmor 1, FullArmor 1; SightRange 8 grid units; TunnelSpaceCost 2.
- HoverCraft (DragMovement; designer placeholder 2026-11-26, Q0154; "relatively manoeuvrable": more drag and more sideways thrust than the Hornet, so it starts, stops and strafes quicker): ForwardAcceleration 0.78; OmniDirectionalAcceleration 0.3; DragRatio 0.12 (top speed 9 su/frame); TurnRate 10°/frame.
- **At the air doors** (designer placeholder, 2026-11-26; Q0165, following "rises vertically"): it **descends** into the entry door and **rises** out of the exit door over **16 frames (1 s) each**, as a Hornet lands and takes off at the Airfield, and it can be hit during both **as an air unit**. At the doors' rate (one aircraft per 8 frames) up to two Phantoms rise at once.
- Turret: TurnAngle **75°** total; TurnRate 8°/frame.
- **Upgrades per level** (designer placeholders, 2026-12-14): +1 Damage (Laser Weapons; factions/syndicate/structures/optics_lab.md > Research); +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Hardened Fuselages) (factions/syndicate/structures/forge.md > Research).
- Laser: Damage 12; Range 5 grid units; Aim 2, Firing 1, Cooldown 3, Reload 10 frames (12 damage per second before armor).
- Cost: Aerospace Assembly, 175 Space Crystals, 320 frames.
- **Refract** (designer, 2026-12-14, as the Assault Bike's): duration **4 s** (user, 2026-12-23: the same for every Refract unit, systems/mechanics/refract.md > Rules; was 5 s, 80 frames at 16 fps); cooldown **30 s**; hotkey **R** (user, 2026-12-15; Q0271: R on every Refract unit, so it sits in one place and D stays Attack Ground's; placeholder, hotkeys to be redone later).
- ObjectInterfaceState: BasicCombatUnitInterfaceState, plus **R: Refract** (instant).
