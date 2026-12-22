# Lancer

(Named by the user, 2026-12-01. The name was earlier given to the infantry now called the Slinger (factions/colonists/units/slinger_missile.md); it moved here because a lance suits a beam that charges in.)

(user, 2026-12-01) The Colonists' **fast light vehicle**, built to go **head to head with the other factions' fast light vehicles** (the GDO Raptor, the Syndicate Assault Bike, the Cults Seeker). A hover vehicle with a **beam that does more damage the closer it is**: weak at the edge of its range, deadly up close. It wins by **closing the gap**, sliding in and keeping its beam on the target.

**Beam ramps up over time, not by distance** (user, 2026-12-18; replaces the damage by distance of 2026-12-01): a **relatively short-range beam whose damage ramps up the longer it stays on the same target**, **ramping per uninterrupted hit** (user, 2026-12-22: 1, then +1 each hit; the Damage Ramp mechanic, systems/mechanics/damage_ramp.md, shared with the Demolisher, both per hit). Why (user's concerns, 2026-12-18): getting close enough for full damage was hard to achieve (it stops at Range like every unit), and it should be able to compete in the light-vehicle skirmishes. **Any break resets the ramp** (user, 2026-12-18): the damage drops back to its starting value **whenever the beam stops being on its target**, even briefly; no decay. Breaks (designer reading of "a brief break"): switching to another target; the target leaving Range, the 30° turret arc or the Lancer's vision; the Lancer stopping its attack (any other order, or being disabled); the target dying. Holding the beam steady while sliding is the Lancer's skill. How far and how fast it climbs: **numbers later** (user). The distance-based text and numbers below are **superseded** and stand only as placeholders until the ramp is set.

**How close it fights** (superseded 2026-12-18 by the ramp above; kept for history) (user, 2026-12-07; Q0232): **like every unit**, an attacking Lancer **stops once its target is in Range** (systems/controls/command_behaviors.md > AttackingObject), so left to itself it fights at Range 4, for its MinDamage. **Getting close is the player's micro** (a Move in, then an Attack; or attacking while it slides in). No special closing-in behaviour for now; the user may revisit how vehicles approach their targets **for all vehicles** later. (Revisited 2026-12-15, Q0266: turreted vehicles chasing a moving target no longer brake to a standstill: command_behaviors.md > AttackingObject > Pursuit braking. Getting close stays the player's micro.) **It slides past its Range** (user, 2026-12-07; Q0239): it starts braking when the target comes into Range and its hover momentum carries it on, so from a full-speed approach it comes to rest somewhat inside its Range (about 3.3 GU from a stationary target), dealing a little more than MinDamage only if the slide is long enough. Intended for now; to be **reviewed with all vehicles' approach after all units and tech are designed**.

**Matchups this aimed for** (designer; **outdated** since the ramp (2026-12-18) and the new ranges (2026-12-22); to redo in the numbers pass):
- **Seeker** (machine gun, range 4, 360° turret): a real duel. The Lancer wins closer than about half its range; the Seeker wins at the edge of it.
- **Raptor** (missiles, range 6, 60° turret): the Raptor wins at range; a Lancer that gets close, ideally outside the Raptor's turret arc, wins.
- **Assault Bike** (mortar, range 5, MinRange 1): up close the Lancer is inside the mortar's minimum range, and its sliding movement dodges the slow shells.

## Entity Type - Unit
## Faction - Colonists
## UnitBase - HoverVehicle (omnidirectional thrust, slidey; directional armor; double drag on Rugged terrain; systems/units.md > HoverVehicle)
## Produced at - Heavy Portal
## Unit Prerequisite - none beyond the Heavy Portal (hover vehicles need no other building: factions/colonists/structures/heavy_portal.md)

## TurretAttributes (user, 2026-12-01):
- **Very narrow turn arc**: TurnAngle **30°** total (±15° from the hull's facing) (value: designer placeholder). An intentional exception: HoverVehicles typically have wide to full turret arcs. The hull must roughly face its target; with its fast-turning hull and its momentum, it keeps sliding the way it was going while it turns to aim.
- TurnRate **12°/frame** (placeholder).

## AttackAttributes (user, 2026-12-01):
- AttackType: **FullyConnected (Ranged)**: a **beam**; instant, can't miss (systems/combat.md > FullyConnected). Drawn as a **beam held on the target** while it attacks (designer reading); the damage lands at the end of Firing like any FullyConnected hit.
- **Damage ramps by hits** (user, 2026-12-22): the beam's **first hit on a target does 1**, and **each uninterrupted hit after it does 1 more** (1, 2, 3, …); **any break resets it to 1** (above). This is the **Damage Ramp** mechanic (systems/mechanics/damage_ramp.md), which the Demolisher shares; since 2026-12-22 it counts **hits**. Cap: **to set**. Armor applies per hit (so early hits on armored targets do the 0.5 minimum). Was: damage by distance (systems/mechanics/damage_by_distance.md), superseded.
- TargetDomain: **Ground** only (user, 2026-12-01; the Slinger (Missile) and the Skysling cover air).
- TargetType: SingleTarget. (No Attack Ground: FullyConnected needs a unit target.)
- **Upgrades**: an **energy weapon**, upgraded by the Fusion Core's energy weapon upgrades (user, 2026-12-06; factions/colonists/structures/fusion_core.md > Research). The bonus is added per hit after the distance falloff (systems/mechanics/damage_by_distance.md).

**Placeholder stats** (designer, 2026-12-01, user's standing permission; tune in the numbers pass):
- **Upgrades per level** (designer placeholders, 2026-12-14): +1 Damage per hit, after the distance falloff (Energy Weapons; factions/colonists/structures/fusion_core.md > Research); +1 / +1 armour (Adaptive Plating; factions/colonists/structures/structural_analyzer.md > Research).
- Silhouette: a **near-ellipse, 84 su long x 64 su wide** (user, 2026-12-22: "a near circular shape", "somewhat elongated"; area about 4222 su², ×7.37 a light infantry unit for the FullArmor rule; was a 48x32 rectangle). **Look** (user, 2026-12-22, references for the Art Director): something like the Millennium Falcon, but not as flat or obvious; or Battlezone II's Warrior. MaxHP **85** (user, 2026-12-22: raised from 80 the same day); MaxShields **20** (105 in all; Raptor 130, Seeker 115, Assault Bike 85) (user, 2026-12-22; light vehicle toughness: Raptor 130 > Seeker 115 > Bike 85, Lancer 80 + 20 Shields; was 60 + 40); PointArmor **1**, FullArmor **1**; SightRange **7 grid units**; Groupable true; **BeaconCapacityCost 2**.
- UnitBaseAttributes[HoverVehicle]: TurnRate **45°/frame**; ForwardAcceleration **1.2 su/frame²**; OmniDirectionalAcceleration **0.3 su/frame²**; DragRatio **0.15 per frame**. MaxSpeed equilibrium = (1.2 + 0.3) / 0.15 = **10 su/frame** (as the Raptor; Seeker 8, Assault Bike 12; the Drone, same drag, 8).
- Attack: **MaxDamage 9** (point-blank: any target touching it, up to 24 su from its centre ahead, 16 su to the side; systems/mechanics/damage_by_distance.md > Point-blank; Q0280, Q0283), **MinDamage 3** (at Range): ×3; Range **2 grid units** (user, 2026-12-22: light vehicle ranges Lancer 2, Seeker 4, Raptor 5, Assault Bike 6, placed on the infantry ladder: systems/units.md > Light vehicle relationships; was 4); MinRange 0; **Aim 1, Firing 1, Cooldown 1, Reload 5**: one hit every 8 frames (0.5 s), **18 damage per second point-blank, 6 at max range**, before armor (against PointArmor 1: 16 and 4).
- Cost: Heavy Portal, **125 Space Crystals, 240 frames (15 s)**.
- ObjectInterfaceState: BasicCombatUnitInterfaceState (no D: Attack Ground).
