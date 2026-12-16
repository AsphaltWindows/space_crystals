# Assault Bike
(user, 2026-11-25) Syndicate fast attack vehicle. The **fastest wheeled vehicle in the game**, with a **relatively wide turning radius** for a fast vehicle (and, being wheeled, it can't turn on the spot). Armed with a **mortar**: like the Grenadier's grenade (slow, dodgeable explosive projectile with area damage) but with **slightly longer range**. The mortar sits on a **turret with a narrow turn angle**: it can aim a little to either side of the bike's facing, but the bike must still roughly point toward its target. Ground only (assumed, like the Grenadier); can Attack Ground.

## Entity Type - Unit
## Faction - TheSyndicate
## UnitBase - WheeledVehicle (exits only through Tier 2+ Tunnels)
## Produced at - Vehicle Assembly
## Groupable - true (assumed)

## TurretAttributes:
- TurnAngle: narrow (placeholder below)

## AttackAttributes:
- AttackType: DoublyDisjointed (mortar; slow projectile to the target's position at the end of Aiming; can be dodged)
- TargetDomain: Ground (assumed)
- TargetType: AoE
- Range: slightly longer than the Grenadier's
- CanTargetGround: true (derived)

## Refract (ability)
(user, 2026-12-14) Uses **Refract** (systems/mechanics/refract.md): an instant self-cast on a cooldown that makes the Assault Bike **invisible** for a short time; **firing its mortar or using another ability ends it** (user). **Tech gate: Refract**, researched at the Optics Lab (user, 2026-12-14; factions/syndicate/structures/optics_lab.md > Research > Refract): greyed "Requires Refract" until then. Placeholders below.

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Silhouette 56x32 space units; MaxHP 100; PointArmor 1, FullArmor 1; SightRange 7 grid units; TunnelSpaceCost 2.
- FixedTurnRadiusMovement: MinimumTurnRadius **128 su** (wide for its speed); ForwardMaxSpeed **12 su/frame** (the fastest wheeled vehicle); ForwardAcceleration 1; ReverseMaxSpeed 3; ReverseAcceleration 0.5; Deceleration 1.
- Turret: TurnAngle **40°** total; TurnRate 8°/frame.
- **Upgrades per level** (designer placeholders, 2026-12-14): +12 total area Damage (Explosive Weapons; factions/syndicate/structures/chemical_plant.md > Research); +1 / +1 armour (Armored Chassis) (factions/syndicate/structures/forge.md > Research).
- Mortar: Damage 120 total over the circle; AoERadius 48 su; Range **5 grid units** (placeholder; set when the Grenadier's was 4; the Grenadier's is **6** since 2026-12-16, so this **no longer meets "slightly longer than the Grenadier's"**: to be revisited); **MinRange 1 grid unit** (user, 2026-11-27; Q0184: so it never fires close enough for its own blast to hit it; value placeholder, just beyond the 48 su blast; was 0); ProjectileSpeed 8 su/frame; Aim 8, Firing 2, Cooldown 4, Reload 34 frames (one round per 48 frames).
- Cost: Vehicle Assembly, 125 Space Crystals, 240 frames.
- **Refract** (designer, 2026-12-14): duration **5 s (80 frames)**; cooldown **30 s (480 frames)**; hotkey **R** (user, 2026-12-15; Q0271: R on every Refract unit, so it sits in one place and D stays Attack Ground's; placeholder, hotkeys to be redone later).

## ObjectInterfaceState: BasicCombatUnitInterfaceState, plus **R: Refract** (instant; D stays Attack Ground)
