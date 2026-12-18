# Assault Bike
(user, 2026-11-25) Syndicate fast attack vehicle. The **fastest wheeled vehicle in the game**, with a **relatively wide turning radius** for a fast vehicle (and, being wheeled, it can't turn on the spot). (Weapon since 2026-12-18: **unguided rockets against ground and air**, below; originally) armed with a **mortar**: like the Grenadier's grenade (slow, dodgeable explosive projectile with area damage) but with **slightly longer range**. The mortar sits on a **turret with a narrow turn angle**: it can aim a little to either side of the bike's facing, but the bike must still roughly point toward its target. Ground only (assumed, like the Grenadier); can Attack Ground.

## Entity Type - Unit
## Faction - TheSyndicate
## UnitBase - WheeledVehicle (exits only through Tier 2+ Tunnels)
## Produced at - Vehicle Assembly
## Groupable - true (assumed)

**Weapon: rockets, not a mortar** (user, 2026-12-18): the Assault Bike fires **unguided rockets** (they fly to where the target was and **can be dodged**; **not homing**) at **both ground and air**. Why (user's concerns, 2026-12-18): the mortar made it too like the Grenadier (fastest of its kind, ground-only area damage, shots that miss), and the Syndicate has little early anti-air. **Homing was ruled out** (user): on the fastest unit, homing missiles would let it chase down anything and run from anything. **A small blast** (user, 2026-12-18): **smaller than the Grenadier's** (48 su), so against a **large group of aircraft** it will sometimes catch one. The numbers are open (the mortar's below stand as placeholders until then).

## TurretAttributes:
- TurnAngle: narrow (placeholder below)

## AttackAttributes:
- AttackType: DoublyDisjointed (**unguided rockets**, user, 2026-12-18; was a mortar: the rocket flies to the target's position at the end of Aiming; can be dodged)
- TargetDomain: **Universal** (ground and air; user, 2026-12-18; was Ground)
- TargetType: **AoE**, a blast **smaller than the Grenadier's** (user, 2026-12-18). **Domain of the burst** (designer reading, as the Rocketman's: factions/gdo/units/rocketman.md > AttackAttributes): fired at an air unit it hits only air units; fired at a ground unit or the ground, only ground objects.
- Range: slightly longer than the Grenadier's
- CanTargetGround: true (derived)

## Refract (ability)
(user, 2026-12-14) Uses **Refract** (systems/mechanics/refract.md): an instant self-cast on a cooldown that makes the Assault Bike **invisible** for a short time; **firing its weapon (now rockets) or using another ability ends it** (user). **Tech gate: Refract**, researched at the Optics Lab (user, 2026-12-14; factions/syndicate/structures/optics_lab.md > Research > Refract): greyed "Requires Refract" until then. Placeholders below.

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Silhouette 56x32 space units; MaxHP 100; PointArmor 1, FullArmor 1; SightRange 7 grid units; TunnelSpaceCost 2.
- FixedTurnRadiusMovement: MinimumTurnRadius **128 su** (wide for its speed); ForwardMaxSpeed **12 su/frame** (the fastest wheeled vehicle); ForwardAcceleration 1; ReverseMaxSpeed 3; ReverseAcceleration 0.5; Deceleration 1.
- Turret: TurnAngle **40°** total; TurnRate 8°/frame.
- **Upgrades per level** (designer placeholders, 2026-12-14): +12 total area Damage (Explosive Weapons; factions/syndicate/structures/chemical_plant.md > Research); +1 / +1 armour (Armored Chassis) (factions/syndicate/structures/forge.md > Research).
- Rockets (**the mortar's placeholder numbers until the rockets get their own**, 2026-12-18): Damage 120 total over the circle; AoERadius **40 su** (designer placeholder, 2026-12-18, under the Grenadier's 48 su as the user set; was the mortar's 48); Range **6 grid units** (placeholder; raised from 5 on 2026-12-16 to stay **slightly longer than the Grenadier's**, now 5: designer, from the user's rule above); **MinRange 1.5 grid units** (96 su; user, 2026-12-16; Q0292, option B; was 1, set when ranges were measured edge to edge; first set 2026-11-27, Q0184). **Purpose** (user, 2026-12-16): so a **stationary** Bike never hits itself with its own blast. At 1.5 no part of the Bike (56x32, at most about 32 su from its centre) is within the 48 su blast at any facing. **Not guarded against: a moving Bike.** It fires while moving and moves fast, so it **can drive into its own blast** and take its share. That is accepted (friendly fire applies to it as to anyone). All Bike values are provisional (user); ProjectileSpeed **896 su/s** (14 grid units per second; user, 2026-12-18: rockets **around the Rocketman's speed (832 su/s), maybe a little faster**; value a designer placeholder; at its Range of 6 grid units a rocket lands after about 0.43 s; was the mortar's 8 su/frame at 16 fps, 128 su/s); Aim 8, Firing 2, Cooldown 4, Reload 34 frames (one round per 48 frames).
- Cost: Vehicle Assembly, 125 Space Crystals, 240 frames.
- **Refract** (designer, 2026-12-14): duration **5 s (80 frames)**; cooldown **30 s (480 frames)**; hotkey **R** (user, 2026-12-15; Q0271: R on every Refract unit, so it sits in one place and D stays Attack Ground's; placeholder, hotkeys to be redone later).

## ObjectInterfaceState: BasicCombatUnitInterfaceState, plus **R: Refract** (instant; D stays Attack Ground)
