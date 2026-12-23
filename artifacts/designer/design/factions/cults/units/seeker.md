# Seeker

(Renamed from Jackal: user, 2026-11-27, a name in the same religious vein as the Prayer-mobile: a seeker wandering the desert for religious reasons.)

(user, 2026-11-26; named by the user) The Cults' **light vehicle**: a wheeled ATV/buggy built at the Junkyard, with a **machine-gun turret** that fires **low damage at a high rate**, **cannot miss**, and **rotates 360°**.

**Look** (user, 2026-12-22, for the Art Director; **look only**): a **sand buggy**, Mad Max style (the user's references: the C&C 3 Raider Buggy, the Dune 2000 Quad).
- **Very light**: mostly just a **scaffold** (an open frame).
- A **low seat for the driver** and an **elevated seat for the shooter**, who works the turret gun: a **machine gun** firing bullets (user, 2026-12-22).
- **Low to the ground**, with **thick wheels** sitting **largely outside the vehicle's frame**.

## Entity Type - Unit
## Faction - TheCults
## UnitBase - WheeledVehicle
## Produced at - Junkyard (consumes **2 Recruits**; Unit Control cost **2**; factions/cults/structures/README.md > Cults Vehicles)

## TurretAttributes:
- TurnAngle: **360°** (full rotation)

## AttackAttributes:
- AttackType: FullyConnected (machine gun; cannot miss)
- TargetDomain: **Universal** (ground and air)
- TargetType: SingleTarget
- Low damage, high rate of fire

## Last Resort (ability)
(user, 2026-12-14; name by the user, shared with the Sparrow's and the research) Uses **Suicide Charge** (systems/mechanics/suicide_charge.md): **left-click an enemy ground unit or building** (not a location); the Seeker drives to it and, on reaching it, **explodes**: area damage centred on the point of the target it touched; the Seeker is destroyed. Friendly fire, as every blast. **Tech gate: Last Resort**, researched at the Grease Pit (user, 2026-12-14; factions/cults/structures/grease_pit.md > Research > Last Resort): greyed "Requires Last Resort" until then.
- **Targets**: ground objects (designer reading: a ground vehicle can't reach aircraft). The blast is a **Ground** area hit (ground and underground objects).
- Seekers stay **groupable** (user): every selected Seeker charges.
- Placeholders below.

**Placeholder stats** (designer, 2026-11-26, at the user's request: provisional numbers so the Director can implement; tune in the numbers pass):
- Silhouette **88x60 su** (length x width; user, 2026-12-22, given as "60 x 88", read with the longer side as length; a rectangle; area ×9.22 a light infantry unit for the FullArmor rule; was 56x40); MaxHP **100** (user, 2026-12-23: "that's too strong", after the designer's arithmetic that a Seeker beats two Gunners at range and, driving inside their 2-grid-unit MinRange, without a scratch; was 115, set 2026-12-22; first 120); PointArmor **0**, FullArmor **0** (user, 2026-12-23: "remove the armor"; was 1, FullArmor about 9.22); SightRange **8 grid units** (user, 2026-12-22; was 6); Groupable true.
- FixedTurnRadiusMovement: MinimumTurnRadius **72 su** (1.125 grid units; user, 2026-12-22; was 64 su); ForwardMaxSpeed **288 su/s** (4.5 grid units per second); ForwardAcceleration **288 su/s²** (top speed in 1.0 s); ReverseMaxSpeed **256 su/s**; ReverseAcceleration **384 su/s²** (reverse top in about 0.67 s; designer rounding of the proposed 0.65 s); Deceleration **480 su/s²** (stops from top speed in 0.6 s) (user, 2026-12-22, light vehicle numbers pass: designer's proposal sped up about 20% at the user's request, reverse raised by the user; times are from standstill to top speed and from top speed to a stop; was per-frame values at 16 fps: 8, 1, 3, 0.5, 1).
- Turret: TurnAngle 360°, TurnRate **240° per second** (user, 2026-12-22: half a turn in 0.75 s; was 12°/frame at 16 fps, 192°/s).
- **Upgrades per level** (attack bonus set by the user, 2026-12-22; first written as designer placeholders, 2026-12-14): **+1** Damage (user, 2026-12-22: kept) (Gun Tuning; factions/cults/structures/gunworks.md > Research); +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Welded Armor) (factions/cults/structures/grease_pit.md > Research).
- Attack: Damage **5** (user, 2026-12-22; was 3; the Militant's is 4); Range **4 grid units** (user, 2026-12-22: light vehicle ranges Lancer 2, Seeker 4, Raptor 5, Assault Bike 6, placed on the infantry ladder: systems/units.md > Light vehicle relationships; was 4, unchanged); MinRange 0; **Aim 0.125 s (4/32), Firing 0.0625 s (2/32), Cooldown 0.125 s (4/32), Reload 0.1875 s (6/32)** (user, 2026-12-22: the Militant's cycle with a shorter Reload; asked for 0.21 s, then chose 6/32 s over 7/32 to land on a frame): **whole cycle 0.5 s**, 5 damage per shot, **10 damage per second** before armor (8 against PointArmor 1) (was Aim/Firing/Cooldown/Reload 1 frame each at 16 fps: 12 per second at 3 damage).
- **Against Gunners** (user, 2026-12-23): a Seeker driving inside Gunners' **2-grid-unit MinRange** can't be shot by them; this is **accepted**, with no change to the Gunner: "if the gunners are more spread out micro may not be as simple", "longer range is a big advantage in fights", and Cults infantry upgrades are more significant. In a standing fight at range, one Seeker against two Gunners is now close to even facing them and a loss side-on (designer arithmetic).
- Cost: Junkyard, **2 Recruits, 100 Space Crystals** (user, 2026-12-23, with the HP and armour cut; was 60, user, 2026-12-22; first 75); Unit Control cost **2** (user: "because 2 recruits"); build time **5 s** (user, 2026-12-22; as the Disciple; was 320 frames at 16 fps, 20 s).
- **Last Resort**: blast Damage **250** total over an AoERadius of **64 su (1 GU)**, a **full circle** (user, 2026-12-22: 300 was "too hard"; a forward half-circle was offered and not taken; was 300, designer, 2026-12-14). Since the blast is centred on the point of the target it touched, a convex target is at most half covered, so it takes **at most 125** (user's observation); the back half falls where the Seeker was, hurting only what trails behind it (friendly fire applies). Designer arithmetic, before armor: a Raptor touched mid-side takes about 95; a light infantry unit fully inside about 11; hotkey **F** (then left-click a target; right-click or Escape cancels the targeting).
- ObjectInterfaceState: BasicCombatUnitInterfaceState, plus **F: Last Resort**.
