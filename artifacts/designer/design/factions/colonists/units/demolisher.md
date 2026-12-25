# Demolisher

(Named by the user, 2026-12-07: a siege-sounding name.)

**Lore** (user, 2026-12-25; lore, not its gameplay use): a **siege / anti-armour vehicle**. Like the Shield Battery (factions/colonists/units/shield_battery.md), it **opts for treads over the hovercraft engine to conserve energy**, in its case to power its **long-range disintegration beam**: a **more potent version of the Lancer's** beam (factions/colonists/units/lancer.md).

**Look** (user, 2026-12-25, for the Art Director):
- **The entire body is a triangular tube on treads.**
- **The triangular tube generates the disintegration beam**: the tube is the weapon. The beam leaves from its front end (designer reading).
- **The energy source** is at the **back portion of the tube**.
- **The cockpit** is on the **side** of the tube.

(user, 2026-12-06) A Colonists **treaded vehicle** with an **energy beam** whose damage **grows the longer it is held on one enemy** (systems/mechanics/damage_ramp.md), from a turret with a **narrow turn angle**, at **above-average range**.

**Role** (user, 2026-12-06): a **semi-siege weapon** for the Colonists: it **outranges every static anti-ground defensive structure** (not on higher ground than it: user, 2026-12-16; Range constraint below). It can stand off and burn down turrets and garrisons from beyond their reach; the ramp makes it strongest on one big target held for a while (a building, a heavy vehicle) and weak against swarms or targets that slip out of its beam.

**Range constraint (keep when tuning)** (user, 2026-12-16; replaces the 2026-12-06 wording "above the longest anti-ground reach of any static defense, high-ground bonus included"): it must **out-range every static anti-ground defense that is not on higher ground than it**. Its Range is **9 grid units** (user, 2026-12-25: "to make up for its unit size", 128 long, 1108; was 8; briefly 9 on 2026-12-16, for the first infantry ladder, then 8 when the user lowered that ladder by one). With the infantry ranges (systems/units.md > Infantry relationships > Base range and speed tiers > Ranges), **a Rocketman in a GDO Bunker reaches 7 + 1 = 8**, and **a Gunner in a Cults Garrison 5 + 2 = 7, or 8 with Long Barrels**.
  - **9 against 8, a full grid unit of margin** (user, 2026-12-25; replaces "8 against 8 is still a win", user, 2026-12-16, which relied on the old 80 × 56 Demolisher's nose being only 40 su from its centre). Range is measured along the line between centres to where it meets the target (systems/combat.md > Range Measurement). The Demolisher aims nose-first (0°), and at 128 long its nose is **64 su** from its centre, the same as a 2x2 Bunker's or Garrison's half-width, so at equal Range they would reach each other at exactly the same distance. At **9 against 8** it reaches a range-8 garrison from **64 su further out** head-on (designer arithmetic: 576 + 64 = 640 su centre to centre, against the Rocketmen's 512 + 64 = 576), more than its stop from top speed (about 40 su, 1110), so even its coast into Range keeps it out of their reach (Q0346).
  - **Turrets**: the Syndicate Laser Turret (5), Colonists Plasma Turret (6) and GDO Missile Turret (6) reach 7 at most from high ground. Firing uphill, the Demolisher's own −1 (core/vision.md > ElevationModifier) makes it **8 against 7** (with Range 9; it was 7 against 7, accepted as an even match: Q0244, user, 2026-12-09).
  - **Garrisons on high ground** may out-range it (user, 2026-12-16): a Bunker Rocketman firing down reaches 9, while the Demolisher firing up reaches 8 (7 at Range 8). The player takes the high ground or accepts the trade.
  - Inside a Bunker, Rocketmen fire their normal missiles only: no abilities from inside, so no Target Lock (systems/mechanics/garrisoning.md).

## Entity Type - Unit
## Faction - Colonists
## UnitBase - TrackedVehicle (turns in place; **directional armor** and **crushes enemy Light Infantry**, as every tracked vehicle: systems/units.md)
## Produced at - Heavy Portal
## Unit Prerequisite - player owns at least one **Structural Analyzer** (user, 2026-12-06; the rule for every Colonists treaded vehicle; nothing else)

## TurretAttributes (user, 2026-12-06):
- **No turret rotation**: TurnAngle **0°** (user, 2026-12-25; was a 60° placeholder): **the whole vehicle is a giant tube on treads, and the treads have to aim it** (user). Its line of fire is straight ahead; it aims with its hull, always turning towards the target's centre every frame, and fires whenever its line straight ahead crosses any part of the target's footprint (systems/controls/command_behaviors.md > AttackingObject, Aiming). Big or close targets (buildings, heavy vehicles) are easy to hold; a lone infantry unit far away is only a degree or two wide, held only by constant hull tracking. The user preferred 0° (rather than a 10° tolerance) provided it doesn't needlessly break contact, which the every-frame tracking ensures.
- TurnRate: none (no turret; its hull's spin aims it).
- **A target slipping out of its line resets the ramp** (user, 2026-12-07; Q0233; systems/mechanics/damage_ramp.md > Rules; with 0°, out of the arc means its line straight ahead no longer crosses the target: user, 2026-12-25): units that flank and circle it faster than its hull turns keep its damage low.

## AttackAttributes (user, 2026-12-06):
- AttackType: **FullyConnected (Ranged)**: an **energy beam**, instant, can't miss. **Drawn as a constant line** to its target while it attacks, as the Syndicate Laser Battery's beam (factions/syndicate/units/laser_battery.md); damage lands per hit at the end of Firing.
- **Damage Ramp** (systems/mechanics/damage_ramp.md): damage grows **per uninterrupted hit** on one target (user, 2026-12-22, "the same way as the Lancer"; it was by time held), up to a cap; **resets instantly** when the beam leaves it (user).
- TargetDomain: **Ground** (designer reading: a siege weapon; air is covered by the Warden, the Slinger (Missile) and the Talon).
- TargetType: SingleTarget. (No Attack Ground: FullyConnected needs a unit target.)
- Upgrades: an **energy weapon**, at the Fusion Core (designer reading, as the Lancer's beam).

**Placeholder stats** (designer, 2026-12-06/07, user's standing permission: "you can make up the numbers for now"; tune in the numbers pass):
- **Upgrades per level** (designer placeholders, 2026-12-14): +1 Damage per hit (Energy Weapons; **added to every hit**, so it starts the ramp 1 higher: systems/mechanics/damage_ramp.md > Upgrades, Q0319; was multiplied by the ramp; factions/colonists/structures/fusion_core.md > Research); +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +2) (Adaptive Plating; factions/colonists/structures/structural_analyzer.md > Research).
- Silhouette **128 × 80 su** (length x width; user, 2026-12-25: the Laser Battery's size; was 80 × 56; a rectangle; too wide for one-tile gaps); MaxHP **400**; MaxShields **200**; PointArmor **3** (FullArmor by the area rule, systems/units.md > FullArmor: about **53.7**); **SightRange 8 grid units** (equal to its Range, so it needs no spotter on level ground: both are measured from its centre since 2026-12-15, Q0274; systems/combat.md > Range Measurement); Groupable true; **BeaconCapacityCost 4**.
- SpeedTurnRadiusMovement: MaxSpeed **160 su/s** (user, 2026-12-24, revised: top speeds **160 minimum**, the Subterranean Transport and Hand of Heaven **192**; their effective speeds are to be told apart by the turning law, not by top speed (systems/units.md > Treaded vehicle relationships); first set to 144; treaded vehicle numbers pass: systems/units.md > Treaded vehicle relationships; was 3.5 su/frame at 16 fps, 56 su/s); Acceleration **160 su/s²** (top speed in **1.0 s**: user, 2026-12-25); Deceleration **320 su/s²** (stops in **0.5 s**, as every treaded vehicle: user, 2026-12-25) (were 0.3 and 1 su/frame² at 16 fps); **treads 12 su wide each** (as the Shield Battery's and Hand of Heaven's, the thinnest), flush with the sides, so **TrackWidth 68 su** (user, 2026-12-25; was 44): under law F (systems/units.md > SpeedTurnRadiusMovement; k 3) it **spins at about 160° per second** when stopped (Length ÷ TrackWidth about 1.88), about 80° per second at half speed, none at full speed; it aims with its hull (0° turret), so a 90° swing onto a target takes about 0.56 s; ReverseMaxSpeed **160 su/s**, equal to MaxSpeed, with the forward acceleration (the treaded default, systems/units.md > SpeedTurnRadiusMovement, applied by the designer, 2026-12-25; it can back away while still facing its target; was 1.75 su/frame at 16 fps, 28 su/s).
- Attack: Damage **6 per hit** (base); **Range 9 grid units** (user, 2026-12-25; was 8, briefly 9 on 2026-12-16: Range constraint above); MinRange 0; **Aim 2, Firing 1, Cooldown 1, Reload 4**: one hit every 8 frames, **12 damage per second** at first.
- Ramp: **per hit now** (2026-12-22); its starting damage, step and cap are **to set**. Old time-based placeholder, superseded: RampCap ×3, RampTime 80 frames (5 s): after 5 s on one target, 18 per hit, 36 damage per second (before armor).
- Cost: Heavy Portal, **250 Space Crystals, 560 frames (35 s)**; hotkey **R** (greyed "Requires a Structural Analyzer" until one stands).
- ObjectInterfaceState: BasicCombatUnitInterfaceState (no D: Attack Ground).
