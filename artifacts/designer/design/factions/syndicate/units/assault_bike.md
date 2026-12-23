# Assault Bike
(user, 2026-11-25) Syndicate fast attack vehicle. The **fastest wheeled vehicle in the game**, with a **relatively wide turning radius** for a fast vehicle (and, being wheeled, it can't turn on the spot). Armed with a **mortar** (user; final 2026-12-22 after rockets were tried: Weapon history below): like the Grenadier's grenade (slow, dodgeable explosive projectile with area damage) but with **slightly longer range**. The mortar sits on a **turret with a narrow turn angle**: it can aim a little to either side of the bike's facing, but the bike must still roughly point toward its target. **Ground only** (user, 2026-12-22: shooting air didn't make thematic sense for it); can Attack Ground.

**Look** (user, 2026-12-22, for the Art Director; **look only**): a **Tron-style bike**: **very streamlined**, with **thick wheels** and a **mounted mortar**. The rider wears a **sleek motorcycle suit** (**no exoskeleton**). Its in-world purpose: **quick, stealthy reconnaissance** and **assault of abandoned positions**.
- **The mortar** is mounted **in front of the rider, on one side** of the bike (user, 2026-12-22: not at the back, which "feels a bit dangerous for the rider"). It swings only 40° (Placeholder stats: Turret), so it points roughly forward.
- A **targeting screen** sits at the **centre of the handlebars**, in front of the rider (user, 2026-12-22).

## Entity Type - Unit
## Faction - TheSyndicate
## UnitBase - WheeledVehicle (exits only through Tier 2+ Tunnels)
## Produced at - Vehicle Assembly
## Groupable - true (assumed)

**Weapon history** (user): a mortar (2026-11-25); **unguided rockets at ground and air** (2026-12-18; 0832–0834, to give the Syndicate anti-air and set it apart from the Grenadier); **the mortar again, ground only** (user, 2026-12-22, after going back and forth between mortar and rockets that day): air didn't make thematic sense for it. The Syndicate's anti-air gap is to be solved separately (designer suggestion, accepted as the way to stop the wobble). The overlap with the Grenadier is eased instead by the tech path: the Vehicle Assembly no longer needs a Chemical Plant (factions/syndicate/structures/vehicle_assembly.md), so the Bike and the Grenadier come by separate routes. **Blast**: **the same size as the Grenadier's** (user, 2026-12-22; it was smaller for the rockets).

## TurretAttributes:
- TurnAngle: narrow (placeholder below)

## AttackAttributes:
- AttackType: DoublyDisjointed (**mortar**; slow shell to the target's position at the end of Aiming; can be dodged) (user, 2026-12-22; rockets 2026-12-18 to 12-22)
- TargetDomain: **Ground** (user, 2026-12-22; it was Universal 2026-12-18 to 12-22)
- TargetType: **AoE**, a blast **matching the Grenadier's** (user, 2026-12-22)
- Range: slightly longer than the Grenadier's
- CanTargetGround: true (derived)

## Refract (ability)
(user, 2026-12-14) Uses **Refract** (systems/mechanics/refract.md): an instant self-cast on a cooldown that makes the Assault Bike **invisible** for a short time; **firing its mortar or using another ability ends it** (user). **Tech gate: Refract**, researched at the Optics Lab (user, 2026-12-14; factions/syndicate/structures/optics_lab.md > Research > Refract): greyed "Requires Refract" until then. Placeholders below.

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Silhouette: an **isosceles trapezoid**, **narrow end forward** (user, 2026-12-22): **front 24 su wide, rear 36 su wide, 72 su long** (area 2160 su², ×3.77 a light infantry unit for the FullArmor rule: systems/units.md > FullArmor); designer reading: its centre is the middle of its 72x36 bounding box, as for other vehicles; was a 56x32 rectangle; MaxHP **85** (user, 2026-12-22; light vehicle toughness: Raptor 130 > Seeker 115 > Bike 85, Lancer 80 + 20 Shields; was 100); **PointArmor 0, FullArmor 0** (user, 2026-12-22; was 1 / 1); SightRange **8 grid units** (user, 2026-12-22; was 7); TunnelSpaceCost 2.
- FixedTurnRadiusMovement: MinimumTurnRadius **160 su** (2.5 grid units; wide for its speed; user, 2026-12-22; was 128 su); ForwardMaxSpeed **384 su/s** (6 grid units per second; the fastest wheeled vehicle); ForwardAcceleration **960 su/s²** (top speed in 0.4 s); ReverseMaxSpeed **160 su/s**; ReverseAcceleration **2560 su/s²** (reverse top in 0.0625 s, 2 frames); Deceleration **1920 su/s²** (stops from top speed in 0.2 s) (user, 2026-12-22, light vehicle numbers pass: designer's proposal sped up about 20% at the user's request, reverse raised by the user; times are from standstill to top speed and from top speed to a stop; was per-frame values at 16 fps: 12, 1, 3, 0.5, 1).
- Turret: TurnAngle **40°** total; TurnRate 8°/frame.
- **Upgrades per level** (attack bonus set by the user, 2026-12-22; first written as designer placeholders, 2026-12-14): **+12** total area Damage (user, 2026-12-22: kept) (Explosive Weapons; factions/syndicate/structures/chemical_plant.md > Research); +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Armored Chassis) (factions/syndicate/structures/forge.md > Research).
- Mortar: Damage **80** total over the circle (user, 2026-12-22; briefly 90, was 120; about 6.3 to a light infantry unit fully inside); AoERadius **48 su** (user, 2026-12-22: matching the Grenadier's 48 su; it was 40 for the rockets); Range **6 grid units** (user, 2026-12-22: light vehicle ranges Lancer 2, Seeker 4, Raptor 5, Assault Bike 6, placed on the infantry ladder: systems/units.md > Light vehicle relationships; was 6, unchanged) (earlier note: placeholder; raised from 5 on 2026-12-16 to stay **slightly longer than the Grenadier's**, now 5: designer, from the user's rule above); **MinRange 1.5 grid units** (96 su; user, 2026-12-16; Q0292, option B; was 1, set when ranges were measured edge to edge; first set 2026-11-27, Q0184). **Purpose** (user, 2026-12-16): so a **stationary** Bike never hits itself with its own blast. At 1.5 no part of the Bike (56x32, at most about 32 su from its centre) is within the 48 su blast at any facing. **Not guarded against: a moving Bike.** It fires while moving and moves fast, so it **can drive into its own blast** and take its share. That is accepted (friendly fire applies to it as to anyone). All Bike values are provisional (user); ProjectileSpeed **640 su/s** (10 grid units per second; user, 2026-12-22: a bit faster than the Grenadier's 512; at its Range of 6, 384 su, a shell lands after 0.6 s; was 128 su/s, the old 8 su/frame), maybe a little faster**; value a designer placeholder; at its Range of 6 grid units a rocket lands after about 0.43 s; was the mortar's 8 su/frame at 16 fps, 128 su/s); **whole cycle 2 s** (user, 2026-12-22; was 3 s) with **a quite short Aim** (user): Aim **0.125 s**, Firing 0.125 s, Cooldown 0.25 s, Reload 1.5 s (designer reading of "quite short": the Grenadier's Aim; the rest split as before); 40 area damage per second.
- Cost: Vehicle Assembly, **150 Space Crystals** (user, 2026-12-22; was 125); TunnelSpaceCost **2** (user, confirmed); build time **15 s** (user, 2026-12-22; kept).
- **Refract** (designer, 2026-12-14): duration **5 s (80 frames)**; cooldown **30 s (480 frames)**; hotkey **R** (user, 2026-12-15; Q0271: R on every Refract unit, so it sits in one place and D stays Attack Ground's; placeholder, hotkeys to be redone later).

## ObjectInterfaceState: BasicCombatUnitInterfaceState, plus **R: Refract** (instant; D stays Attack Ground)
