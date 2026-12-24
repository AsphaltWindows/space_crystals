# Warden

(Named by the user, 2026-12-06.)

**Role** (user, 2026-12-23): a **ranged fire-support vehicle**. It does **heavy damage at moderate range** while the Colonists' other units fight **at closer range** (the Legionnaires have swords; the Lancers are close-range dogfighters). It **has a minimum range** and **requires close-range support** (user, 2026-12-23): enemies that get in close must be dealt with by other units.

**Movement character** (user, 2026-12-23): **quite slow**. Compared with the Lancer it **turns slowly**; its **omnidirectional thrust is a larger share of its forward thrust**, but it also has **a lot of drag**. So it **reaches its top speed relatively quickly after turning**, but that **top speed is quite low**.

**Look** (user, 2026-12-23, for the Art Director; **look only**): a **360° turret** firing **antimatter torpedoes** (user, 2026-12-23: the name stays antimatter; "proton torpedoes" was said in passing). **Crew of two Colonists**: **one mans the turret**, **the other pilots** the vehicle.
- **Body** (user, 2026-12-23; shape changed 2026-12-24): a **trapezoidal hover platform with rounded edges**, **narrower at the front** (68 su) than at the back (84 su), **relatively flat**.
- **Cockpit**: the pilot sits in a cockpit set **slightly forward of the centre**, facing a **slit**, similar to the Lancer's.
- **Turret**: **behind the cockpit**, a **raised turret** with **360° rotation**, containing the **seat of the shooter**, who controls the turret's rotation.
- **Antimatter generator**: at the **back of the turret**, similar to the ones in the Slinger's missile launcher but **much bigger**.

**One weapon since 2026-12-22** (user): the Warden fires **unguided antimatter torpedoes at both air and ground units** (dodgeable; area blast); the homing anti-air missile salvo is **removed**. Why (user's concern, 2026-12-22): with a reliable anti-air salvo and ground torpedoes at once, it solved too many problems for the Colonists. Reliable anti-air stays with the Slinger (Missile), the Skysling and the Talon. **All numbers provisional** (user). The two-weapon text below is kept for history where marked superseded.

(user, 2026-12-06; **superseded 2026-12-22**, above) A Colonists **hover vehicle with two antimatter weapons**: a **missile salvo against air** and **torpedoes against ground**, with **no mode switching** (systems/mechanics/multiple_weapons.md). Quite different from the Lancer: it **turns slowly** (hull and turret alike) but **starts and stops quickly** (high thrust, high drag).

## Entity Type - Unit
## Faction - Colonists
## UnitBase - HoverVehicle (systems/units.md > HoverVehicle)
## Produced at - Heavy Portal
## Unit Prerequisite - player owns at least one **Exophysics Engine** (user, 2026-12-06: its antimatter weapons need the Exophysics Engine to operate on this world, as the Slinger's and Skysling's)

## TurretAttributes (user, 2026-12-06):
- TurnAngle **360°**.
- TurnRate **180° per second** (user, 2026-12-23; replaces "not too fast, comparable to the hull's" (2026-12-06), 8°/frame at 16 fps, 128° per second): faster than the hull's 90, slower than the Seeker's and Twister's 240.
- Its torpedoes fire from this turret (both weapons did, before 2026-12-22).

## Weapons (user, 2026-12-06; **one weapon since 2026-12-22**: the torpedoes only, at air and ground; the missiles below are superseded, kept for history)
(Superseded:) One target at a time; **the target picks the weapon**; each weapon keeps its own reload. Both are **antimatter** weapons, upgraded by the **Exophysics Engine's** missile upgrades (user, 2026-12-06).

### Antimatter missiles (against air) (**removed 2026-12-22**)
- **A salvo**, like the Slinger (Missile)'s (user): a **multi-hit attack** (systems/mechanics/multi_hit_attacks.md).
- AttackType **HeadDisjointed** (homing, can't miss); TargetDomain **Air**; SingleTarget.

### Antimatter torpedoes (against ground and air since 2026-12-22)
- A **relatively slow projectile that doesn't home** (user): AttackType **DoublyDisjointed**, flying to where the target was at the end of Aiming, so it **can be dodged**. **Attack Ground is available** (user).
- **Area blast** where it lands (user): TargetType **AoE** (systems/combat.md > AoEDamage).
- TargetDomain **Universal** (user, 2026-12-22: air and ground units, and buildings; was Ground). **Domain of the burst** (designer reading, as the Rocketman's and the Assault Bike's): fired at an air unit it hits only air units; fired at a ground unit, a building or the ground, only ground objects. Against air, a slow torpedo mostly catches aircraft that hover, land or bunch up (numbers provisional).
- **MinRange** so it never fires close enough for its own blast to hit it (designer reading, as the Assault Bike's mortar, Q0184).

**Placeholder stats** (designer, 2026-12-06, user's standing permission; tune in the numbers pass):
- **Upgrades per level**: Torpedoes **+15 total area Damage** (user, 2026-12-23: "maybe +15 damage actually", 100 → 145 at level 3; was +10, designer placeholder, 2026-12-14, briefly kept the same day) (the missiles' +1 per missile removed with them, 2026-12-22) (Antimatter Generators; factions/colonists/structures/exophysics_engine.md > Research); **+1 PointArmor** (kept by the user, 2026-12-23; FullArmor recalculated by the area rule; was written +1 / +1) (Adaptive Plating; factions/colonists/structures/structural_analyzer.md > Research).
- Silhouette a **trapezoid, 112 su long, 68 su wide at the front and 84 su at the back** (user, 2026-12-24; was a 112x80 rectangle, 2026-12-23, and 64x48 before; length kept at 112 and rounded corners kept: designer reading; corner radius: the Director's call), area about 8,512 su², about ×14.9 a light infantry unit; **84 su wide at its widest, it does not fit one-tile (64 su) gaps** (intended: user, 2026-12-23): it needs two tiles; the one-tile rule is the light vehicles', systems/units.md > Vehicles through one-tile gaps); MaxHP **115**; MaxShields **20** (user, 2026-12-23: "120 shields is insane"; was 180 HP + 120 Shields); PointArmor **0**, FullArmor **0** (user, 2026-12-23; was 1); SightRange **7 grid units** (user, 2026-12-23; was 8); Groupable true; **BeaconCapacityCost 3** (user, 2026-12-23: kept).
- UnitBaseAttributes[HoverVehicle] (user, 2026-12-23, non-treaded vehicle numbers pass; replaces the 16 fps values: TurnRate 8°/frame, ForwardAcceleration 2.0, Omni 0.8 su/frame², DragRatio 0.4 per frame, top speed 7 su/frame, 112 su/s): **top speed 160 su/s**, the asymptote of its thrust over its drag (user); hull TurnRate **90° per second** (user, 2026-12-23: first 80, then 90; an about-face in 2 s; the Lancer's is 240). **ForwardAcceleration 512**, **OmniDirectionalAcceleration 128 su/s²**: **20% of its thrust omnidirectional** (user, 2026-12-23: "maybe 20%", after first accepting 30%; the Lancer's is 7%), so it keeps about **32 su/s** sideways or backwards (omnidirectional thrust alone), against 160 forward (both together). **DragRatio 4 per second** (designer's proposal, accepted by the user, 2026-12-23): 95% of top speed in about 0.75 s; on Stop or Hold Position (omnidirectional thrust and drag, no turning: systems/units.md > DragMovement) it stops from 160 su/s in about 0.45 s over about 26 su.
- **Missiles** (**removed 2026-12-22**): Damage **8 per missile**, **HitCount 4** (32 per salvo), **HitInterval 2 frames**; Range **6 grid units**; ProjectileSpeed **18 su/frame**; **Aim 2, Firing 8, Cooldown 2, Reload 20**: a 32-frame (2 s) cycle, about 16 damage per second before armor.
- **Torpedoes**: Damage **100 total** over **AoERadius 48 su** (user, 2026-12-23: 100 kept at the faster rate); **one torpedo every 1.5 s** (user, 2026-12-23: "should shoot more often"; was every 2.5 s, 40 frames at 16 fps), about **67 area damage per second** before armour, the heaviest area fire on the ground (the Assault Bike's mortar and the Rocketman 40, the Grenadier 50). **Phases** (user, 2026-12-23: "0.25 second aiming, fast firing phase and then split the rest evenly between cooldown and reload"): **Aim 0.25 s, Firing 0.125 s** (user, 2026-12-23; first read as the minimum 0.0625), **Cooldown 0.5625 s, Reload 0.5625 s** (18/32 s each). ProjectileSpeed **728 su/s** (user, 2026-12-23: as the Raptor's missile; was 6 su/frame at 16 fps, 96 su/s; the designer had suggested 384): at 6 grid units it lands in about 0.53 s. **MinRange 2 grid units** (user, 2026-12-23; was 1): at 112 × 80 a torpedo must land at least about 104 su from its centre to miss its own hull; at a minimum of 1 it could take up to about 37 from its own shot (designer arithmetic), so 2 keeps its blast off itself with a margin and gives it a real blind spot (it needs close-range support). Range **6 grid units** (user, 2026-12-23: kept).
- Cost: Heavy Portal, **175 Space Crystals + 50 Alloys** (user, 2026-12-23: "warden should also cost alloys", first 75, then "maybe 50 alloys actually"; was 175 Space Crystals), build time **20 s** (user, 2026-12-23; was 400 frames, 25 s); hotkey **E** (greyed "Requires an Exophysics Engine" until one stands).
- ObjectInterfaceState: BasicCombatUnitInterfaceState (Q Move, E Hold Position, A Attack, S Patrol, **D Attack Ground** (torpedoes), X Stop; no W Reverse: a HoverVehicle can't reverse).
