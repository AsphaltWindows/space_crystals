# Hand of Heaven

(Name: user, 2026-11-27: righteous help from the sky.)

**Look** (user, 2026-12-25, for the Art Director): a **longer treaded vehicle**, laid out **kind of like the Laser Battery** (factions/syndicate/units/laser_battery.md > Look) but in the **Cults' style**, carrying a **ballistic missile launcher**: **a more rugged version of today's Russian mobile missile launchers** (user's reference). One rigid vehicle (first described as a semi-truck on treads, then changed by the user).
- **Style**: the Cults' **rugged, scavenged** look; **not a lot of armour plating** (the Bastion's layers of brazed sheets are the Bastion's own).
- **Firing pose** (user, 2026-12-25): the missile travels **lying down** and is **raised during the Aiming phase**, which is **quite long**; then it launches. After launch the empty launcher lowers again as the vehicle drives off and reloads (designer reading; look only). Raised, the missile is a raised barrel for Drawn Size (core/art_direction.md > Drawn Size: raised barrels are exempt from the 8 su overhang).

(user, 2026-11-27) The Cults' **long-range, mobile, semi-ballistic missile platform**, built at the Junkyard. It is a **shoot-and-scoot** unit: a **long aim**, a **long missile flight**, a **short cooldown** after launch (so it can drive off at once) and a **long reload** (spent moving). Unlike the GDO's Artillery Rig it **never deploys**.

## Entity Type - Unit
## Faction - TheCults
## UnitBase - TrackedVehicle (turns in place)
## Produced at - Junkyard (consumes **3 Recruits**; Unit Control cost **3**)

## TurretAttributes:
- TurnAngle: **minimal** (user, 2026-11-27): the launcher barely turns, so to aim at most targets the vehicle must **stop and turn its hull** to face them; "almost no turret rotation range, doing most of its aiming by rotating the vehicle itself" (user, 2026-12-25). **20° total** (10° either side; user, 2026-12-25: kept from the placeholder).
- **Attack approach** (user, 2026-12-15; Q0273): like every limited-arc turret unit, it takes the fastest way to a position and heading with the target in Range and inside its arc (turning in place when that is faster), and follows Pursuit braking like the others (systems/controls/command_behaviors.md > AttackingObject, step 4). No exception for its long aim: a fleeing target will often leave Range before it fires (user: fine).

## AttackAttributes:
- AttackType: **DoublyDisjointed** (user, 2026-11-27: **no homing**): the missile flies to where the target was at the end of Aiming, so targets can dodge; it can also be fired at the ground (CanTargetGround, Attack Ground).
- **Flight: a parabola with a fixed flight time** (user, 2026-12-25): the missile flies a **parabolic** arc and lands **3 s** after launch **whatever the distance**, an exception to "travel time depends on distance" (systems/combat.md > ProjectileSpeed). So its dodge window is the same at MinRange as at full range. **3 s** (user, 2026-12-25; first set to 4 s, "let's start at", then lowered once every settled projectile turned out to land in under 1 s).
- TargetType: **area damage** (AoE, systems/combat.md > AoEDamage; friendly fire applies, as for every area hit).
- **Can't be shot down** in flight (user, 2026-11-27; unless something to shoot down projectiles is introduced later).
- Phase profile (user): **long AimDuration** (the missile is raised during it: Look), **long flight** (a fixed 3 s: below), **short CooldownDuration**, **long ReloadDuration**.
- TargetDomain: **Ground** only (user, 2026-11-27).
- MinRange: **yes** (user, 2026-11-27): enemies closer than MinRange can't be targeted (systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange); value: placeholder to follow.

Reveal: the shared rule applies (core/vision.md > Attacks from outside vision): it is revealed to those it damages when the missile lands.

## Payloads: Smite and Blight
(user, 2026-12-14; names by the user) The Hand of Heaven **toggles** between two missile payloads:
- **Smite Payload**: the normal missile (AttackAttributes above). Every Hand of Heaven starts with it.
- **Blight Payload**: a missile that does **no blast damage** (user); where it lands it leaves a **blight patch** (toxin) on the floor over its circle (**Blight**, the toxin, named by the user: systems/mechanics/blight.md): everything inside at landing picks up the toxin under it at once, and units that move over the rest pick it up as they go; carried Blight does damage over time, **straight to HP**: it ignores armour and **bypasses Colonists Shields** (user, 2026-12-14). **Who** (user): **everyone** on the ground, own units included, **and buildings**; **not aircraft**. Underground objects (Syndicate expansions, a lowered Laser Turret, burrowed DrillUnits) are under the floor and pick nothing up (designer reading).
- **Unlocked by a Grease Pit one-off** (user, 2026-12-14): **Blight Payload** (factions/cults/structures/grease_pit.md > Research; designer reading: the research has the payload's name). **Tech gate: Blight Payload**: the toggle is greyed ("Requires Blight Payload") until then.
- **The toggle** (designer reading): instant, no switch time, **not an order** (orders are kept; not queueable), as every mode switch. It sets the payload of the **next missile launched**: a missile is loaded at launch (its Firing phase), so one already in flight keeps its payload, and a press during Aiming changes the missile about to go. Not a change of unit type (both payloads are the same Hand of Heaven). Groupable: it goes to every selected Hand of Heaven, each switching to the other payload (designer reading; as the Peacekeeper's Riot Shield, a press flips them all to the same payload: the one the ActiveGroup's first unit wasn't using).
- **Reveal** (designer reading): a Blight missile reveals the Hand of Heaven to the players whose objects **pick up toxin at its landing**, as a damaging hit would.
- Attack Ground, targeting and the rest of the attack are unchanged.

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- **Upgrades per level** (designer placeholders, 2026-12-14): +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Welded Armor) (factions/cults/structures/grease_pit.md > Research).
- Silhouette **128 × 80 space units** (length x width; user, 2026-12-25; was 64 × 40; the Laser Battery's size); **MaxHP 240** (user, 2026-12-25; was 200; designer arithmetic: a direct Artillery Rig shell, the whole vehicle inside the blast, does about 265 and kills it; a centred Rocketman missile does the full 100, so 3 kill it, 2 from behind); **PointArmor 0** (user, 2026-12-25; was 2; FullArmor 0; the look has little armour plating); SightRange 7 grid units (it needs spotters for its full range); Groupable true.
- SpeedTurnRadiusMovement: MaxSpeed **192 su/s** (kept in the revision, 2026-12-24; user, 2026-12-24, treaded vehicle numbers pass: systems/units.md > Treaded vehicle relationships; was 5 su/frame at 16 fps, 80 su/s); Acceleration **192 su/s²** (top speed in **1.0 s**: a light shoot-and-scoot vehicle, as the Laser Battery and Shield Battery); Deceleration **384 su/s²** (stops in **0.5 s**, as every treaded vehicle) (designer's proposals, accepted by the user, 2026-12-25; were 0.5 and 1 su/frame² at 16 fps); **treads 16 su wide each**, flush with the sides, so **TrackWidth 64 su** (user, 2026-12-25; was 30): under law F (systems/units.md > SpeedTurnRadiusMovement; k 3) it **spins at about 172° per second** when stopped (Length ÷ TrackWidth 2.0, as the Laser Battery, but at 192 su/s), about 86° per second at half speed, none at full speed; it aims by turning its hull, so a 90° swing onto a target takes about 0.5 s; ReverseMaxSpeed **192 su/s**, equal to MaxSpeed, with the forward acceleration (the treaded default, systems/units.md > SpeedTurnRadiusMovement; accepted by the user, 2026-12-25; was 2.5 su/frame at 16 fps, 40 su/s; Q0153).
- Turret: TurnAngle **20°** total (user, 2026-12-25); TurnRate 4°/frame.
- Attack: Damage **150** total over the circle (user, 2026-12-25; was 600; AoEDamage: anything covering the blast takes all 150, a lone light infantry (27 su circle) about 11.9, the same density as before, about 20.7 per 1,000 su²); AoERadius **48 su (0.75 GU)** (user, 2026-12-25; was 96 su), as the Grenadier, Assault Bike mortar and Warden torpedo; Range **14 grid units**; MinRange **4 grid units**; **FlightTime 3 s**, fixed (user, 2026-12-25; briefly 4 s; replaces ProjectileSpeed 8 su/frame at 16 fps, 128 su/s, which flew about 2 s at MinRange and 7 s at full range); AimDuration **48** frames (3 s); FiringDuration 2; CooldownDuration **4**; ReloadDuration **96** (6 s): one missile per 150 frames, about 9.4 s.
- Cost: Junkyard, 3 Recruits, **150 Space Crystals, 480 frames (30 s)**.
- **Blight Payload** (designer, 2026-12-14): blight patch over the missile's circle (AoERadius **96 su**, about 7 tiles' worth of area); lifetime **X = 12 s (192 frames)**; poisoned objects take **3 HP per second** (e.g. a 24x24 infantry hit squarely at landing carries about 1.7 s of Blight, 5 HP; one that walks 3 GU through a fresh patch picks up about 1.1 tiles' worth, some 13 s, 40 HP; a 3x3 building wholly inside gets all ~85 s at landing).
- ObjectInterfaceState: BasicCombatUnitInterfaceState, plus **CanTargetGround** (Attack Ground), as every attack that can miss, plus **R: Payload** toggle (Smite ↔ Blight; the button shows the current payload; greyed "Requires Blight Payload" until researched).
