# Hornet
GDO air-to-ground attack aircraft produced at the Airfield. A HoverCraft (a chopper) that fires **air-to-ground missiles**. Carries **limited ammo** and rearms at its Airfield (factions/gdo/structures/airfield.md > Aircraft Support; systems/mechanics/aircraft_landing.md).

## Entity Type - Unit
## Faction - GlobalDefenseOrganization
## Produced at - Airfield
## TechPrerequisite - none beyond owning the Airfield that produces it
## UnitBase - HoverCraft (can hover in place, turns in place)

## AttackAttributes:
- Weapon: air-to-ground missiles
- TargetDomain: Ground
- Ammo: **5 missiles**, then it must reload at its assigned Airfield
- RearmTimePerAmmo: placeholder below
- **TargetType: AoE** (user, 2026-11-27; Q0182, as the Rocketman's: factions/gdo/units/rocketman.md): the missile **bursts at the spot** it flies to (systems/combat.md > AoEDamage; friendly fire applies), hitting **ground (and underground) objects only**, as an air-to-ground weapon. If nothing is in the circle, it bursts harmlessly.
- AttackType, Damage, Range, timings: placeholders below

## Research upgrades
(user, 2026-12-13) Arsenal: **Missile Weapons**. Lines: factions/gdo/structures/arsenal.md, advanced_mechanics.md, career_campus.md > Research. Per-level bonuses: Upgrades per level, in the stats (core/tech_and_research.md > Upgrade stats). Propulsion Labs: **Reinforced Airframes** (factions/gdo/structures/propulsion_labs.md > Research). One-off **Automated Rearming**: RearmTimePerAmmo 32 → **16** frames (factions/gdo/structures/propulsion_labs.md > Automated Rearming).

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Silhouette 48x48 space units; **SeparationRadius 56 su** (designer placeholder, 2026-11-27; Q0181: Silhouette side + 8 su); MaxHP 120; PointArmor 1, FullArmor 1; SightRange 7 grid units; Groupable true; UnitControlCost 2.
- **Upgrades per level** (designer placeholders, 2026-12-13): +5 total area Damage (Missile Weapons); +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +2) (Reinforced Airframes).
- HoverCraft movement (DragMovement, as the HoverCraft base; designer placeholder 2026-11-26, Q0154: high drag and high thrust, like the Supply Chopper): ForwardAcceleration 0.8; OmniDirectionalAcceleration 0.1; DragRatio 0.1 (top speed 9 su/frame); TurnRate 8°/frame. No turret (fires forward; it turns in place to aim).
- Attack: **DoublyDisjointed** (not homing: the missile flies to where the target was, so it can be dodged; it can Attack Ground. user, 2026-11-27); **Damage 45 total over an AoERadius of 32 su** (designer placeholder, 2026-11-27; Q0182: was 30 single-target; about 33 to a 64x40 vehicle hit square-on, 8 to an infantry unit (a near-circle 27 su across; first worked out for the old 24x24 square, about the same area: Q0290) (corrected 2026-11-28, Q0189)); Range 5 grid units; ProjectileSpeed 14 su/frame; **Aim 2** (was 4), Firing 2, Cooldown 4, Reload 22 frames (user, 2026-11-28; Q0192: limited-ammo aircraft fire **from their base, with no turret**, so they never spend their payload on enemies they pass on a Move (base engagement isn't active on Move); they must **face the target** to fire, with no launch cone; a **short Aim** keeps it smooth; Aim value designer placeholder); **RearmTimePerAmmo 32 frames** (5 missiles in 10 s).
- Cost: Airfield, 150 Space Crystals **+ 2 Supplies** (user, 2026-11-26; Q0169), 320 frames.
- Panel: BasicCombatUnitInterfaceState plus **F: Return to Base**.
