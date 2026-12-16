# Demolisher

(Named by the user, 2026-12-07: a siege-sounding name.)

(user, 2026-12-06) A Colonists **treaded vehicle** with an **energy beam** whose damage **grows the longer it is held on one enemy** (systems/mechanics/damage_ramp.md), from a turret with a **narrow turn angle**, at **above-average range**.

**Role** (user, 2026-12-06): a **semi-siege weapon** for the Colonists: it **outranges every static anti-ground defensive structure**. It can stand off and burn down turrets and garrisons from beyond their reach; the ramp makes it strongest on one big target held for a while (a building, a heavy vehicle) and weak against swarms or targets that slip out of its beam.

**Range constraint (keep when tuning)**: **BROKEN by the infantry ranges of 2026-12-16** (systems/units.md > Infantry relationships > Base range and speed tiers > Ranges; designer arithmetic): a Rocketman in a GDO Bunker now reaches 8 + 1 = 9, and a Gunner in a Cults Garrison 6 + 2 = 8, or 9 with Long Barrels; +1 more on high ground. The figures in the list below are from before. Open for the user. its Range must stay **above the longest anti-ground reach of any static defense, high-ground bonus included**. Today: Syndicate Laser Turret 5; Colonists Plasma Turret 6; GDO Missile Turret 6; Cults Garrison with Gunners 6 (5 + 1); GDO Bunker 6 (Rocketmen fire their normal missiles only: no abilities from inside, so no Target Lock; systems/mechanics/garrisoning.md); **+1 on high ground → 7**. The Demolisher's 8 outranges them all. **Firing uphill** (user, 2026-12-09; Q0244: "leave it at 8 for now"): from low ground against a turret on high ground, its own −1 (core/vision.md > ElevationModifier) makes it **7 against 7, an even match**; the out-ranging holds on level ground and from above. The player takes the high ground or accepts the trade. Revisit in the numbers pass (Range 9, or an exemption for the beam, were the alternatives).

## Entity Type - Unit
## Faction - Colonists
## UnitBase - TrackedVehicle (turns in place; **directional armor** and **crushes enemy Light Infantry**, as every tracked vehicle: systems/units.md)
## Produced at - Heavy Portal
## Unit Prerequisite - player owns at least one **Structural Analyzer** (user, 2026-12-06; the rule for every Colonists treaded vehicle; nothing else)

## TurretAttributes (user, 2026-12-06):
- **Narrow turn angle**: TurnAngle **60° total** (±30°) (placeholder).
- TurnRate **4°/frame** (placeholder; slow).
- **A target slipping out of the arc resets the ramp** (user, 2026-12-07; Q0233; systems/mechanics/damage_ramp.md > Rules): units that flank and circle it keep its damage low while the hull turns.

## AttackAttributes (user, 2026-12-06):
- AttackType: **FullyConnected (Ranged)**: an **energy beam**, instant, can't miss. **Drawn as a constant line** to its target while it attacks, as the Syndicate Laser Battery's beam (factions/syndicate/units/laser_battery.md); damage lands per hit at the end of Firing.
- **Damage Ramp** (systems/mechanics/damage_ramp.md): damage grows **with the time held** on one target (user), up to a cap; **resets instantly** when the beam leaves it (user).
- TargetDomain: **Ground** (designer reading: a siege weapon; air is covered by the Warden, the Slinger (Missile) and the Talon).
- TargetType: SingleTarget. (No Attack Ground: FullyConnected needs a unit target.)
- Upgrades: an **energy weapon**, at the Fusion Core (designer reading, as the Lancer's beam).

**Placeholder stats** (designer, 2026-12-06/07, user's standing permission: "you can make up the numbers for now"; tune in the numbers pass):
- **Upgrades per level** (designer placeholders, 2026-12-14): +1 Damage per hit (Energy Weapons; multiplied by the ramp: systems/mechanics/damage_ramp.md; factions/colonists/structures/fusion_core.md > Research); +1 / +2 armour (Adaptive Plating; factions/colonists/structures/structural_analyzer.md > Research).
- Silhouette **80x56 su** (length x width); MaxHP **400**; MaxShields **200**; PointArmor **3**, FullArmor **3**; **SightRange 8 grid units** (equal to its Range, so it needs no spotter on level ground: both are measured from its centre since 2026-12-15, Q0274; systems/combat.md > Range Measurement); Groupable true; **BeaconCapacityCost 4**.
- SpeedTurnRadiusMovement: MaxSpeed **3.5 su/frame**; Acceleration 0.3 su/frame²; Deceleration 1 su/frame²; TrackWidth 44 su; ReverseMaxSpeed 1.75.
- Attack: Damage **6 per hit** (base); **Range 8 grid units**; MinRange 0; **Aim 2, Firing 1, Cooldown 1, Reload 4**: one hit every 8 frames, **12 damage per second** at first.
- Ramp: **RampCap ×3**, **RampTime 80 frames (5 s)**: after 5 s on one target, 18 per hit, **36 damage per second** (before armor).
- Cost: Heavy Portal, **250 Space Crystals, 560 frames (35 s)**; hotkey **R** (greyed "Requires a Structural Analyzer" until one stands).
- ObjectInterfaceState: BasicCombatUnitInterfaceState (no D: Attack Ground).
