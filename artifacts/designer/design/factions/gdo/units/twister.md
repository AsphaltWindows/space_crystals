# Twister
GDO vehicle produced at the Factory. A little slower than the Raptor. Mounts a machine gun on a fully rotating turret for anti-air defense, and lays hidden mines.

**Role** (user, 2026-12-23): **GDO's anti-air vehicle against fast aircraft.** The Raptor also fires at air, but with its **relatively narrow turret arc and long Aim** it "should not be that effective against fast-moving aircraft"; the Twister's full-rotation turret is what tracks them (designer reading of the user's point: the dedicated anti-air vehicle). **The mines may be its primary job in practice** (user, 2026-12-23).

**Look** (user, 2026-12-23, for the Art Director; **look only**):
- **Turret**: somewhat inspired by the **WWII Wirbelwind** ("whirlwind") anti-aircraft systems: it has **multiple barrels**; **not a many-sided turret** (user, 2026-12-23, correcting the designer's first reading).
- **Body**: more of an **APC**.
- **Lore** (user, 2026-12-23; lore, not its gameplay use): a **GDO-sanctioned model for operation in the outer zones**, **built by private contractors** (as the Raptor: standard-issue, licensed defence equipment built by private companies).

## Entity Type - Unit
## Faction - GlobalDefenseOrganization
## Produced at - Factory
## UnitBase - WheeledVehicle (a little slower than the Raptor)

## TurretAttributes:
- TurnAngle: 360° (full rotation)
- TurnRate: placeholder below

## AttackAttributes:
- AttackType: FullyConnected (Ranged) — machine-gun type weapon
- TargetDomain: **Air** (anti-air only)
- Damage, Range, timings: placeholders below

## Mines
Uses **Stocks and Spawned Objects** (systems/mechanics/spawned_objects.md): a stock that "queues up to the free stock", and the mine is a **Deployed object**.
- **Stock:** the Twister carries up to **3 mines** and **starts with 3** when produced (stock, purchase time and laying time kept by the user, 2026-12-23). Further mines are **purchased one at a time** (one after another; presses queue up to the free stock, Q0160) (a "Buy Mine" ability, like the Drone Operator's Build Drone). Mine cost and purchase time: placeholders below.
- **Lay Mine (targeted ability):** the player picks a location — **anywhere** (not limited to the GDO build area). The Twister drives there, **stops temporarily** to lay the mine, then is free to move again.
- **Several Twisters, one Lay Mine** (user, 2026-11-29; Q0210): the destinations follow the **magic box** (systems/controls/commands.md > Group Destinations): every selected Twister with a mine lays one.
  - **Click outside the box**: each lays at the click point plus its own offset, so the mines keep the group's shape (a line of Twisters lays a line of mines).
  - **Click inside the box**: they converge on the point as a Move does; each lays its mine **where it stops**, once it is as close as the crowd lets it get (the MovingToLocation stop rule), so the mines end up around the point rather than stacked on it.
  - Twisters with no mine in stock don't take part.
- **Hidden:** mines are **underground and hidden** from enemies until **detected** (systems/mechanics/stealth_and_detection.md).
- **What a mine is** (user, 2026-11-26; Q0160): **closer to a permanently deployed unit** than to a structure. It is **not a structure** (it doesn't count for the Defeat Condition, core/game_rules.md) and it **can be selected** by its owner, like a unit (others only once they can see it, i.e. once detected). Designer's placeholders: Unit Control 0, Groupable true, no commands in its panel yet.
- **Trigger:** each mine has an **activation radius**. When an enemy unit — **infantry or vehicle** — enters it, the mine **explodes after a short delay**. **Entering = the unit's centre comes within the radius** (user, 2026-11-29; Q0210), as for ground fields. **Hover units don't set it off** (user, 2026-11-26; Q0160): HoverVehicles and HoverCraft pass over safely, as over sludge; the blast still damages a HoverVehicle caught in it.
- **Destroyed by damage, it doesn't explode** (user, 2026-11-26; Q0160): it is simply removed.

- **Set off** (user, 2026-11-29; Q0214): while its fuse burns down to the blast, a **progress bar under the mine** shows the time left, to its owner (who alone sees the mine). Placeholder look.
- **Friendly fire:** the explosion **damages friendly units** caught in it, but friendly units **do not trigger** the mine — only enemies do.
- **Air units** neither trigger mines nor take damage from them (the explosion is ground-only).
- **Destroyable:** enemies can attack and kill mines (once they can see them, i.e. once detected: systems/mechanics/stealth_and_detection.md).

## Research upgrades
(user, 2026-12-13) Arsenal: **Barrel Weapons** (machine gun; its mines are not upgraded). Advanced Mechanics: **Vehicle Plating**. Career Campus: **Mechanical Expertise**: **Buy Mine** takes **⅔ of its time** (80 → 53 frames), same price (factions/gdo/structures/career_campus.md > Mechanical Expertise). **Improved Communications**: SightRange 6 → **8** grid units (factions/gdo/structures/career_campus.md > Improved Communications). Lines: factions/gdo/structures/arsenal.md, advanced_mechanics.md, career_campus.md > Research. Per-level bonuses: Upgrades per level, in the stats (core/tech_and_research.md > Upgrade stats). Advanced Mechanics one-off: **Reinforced Barrels**: machine-gun Range 6 → **8** grid units (factions/gdo/structures/advanced_mechanics.md > Reinforced Barrels). **Advanced Minelaying**: mine PointArmor 8 → **12** (FullArmor by the area rule, about 3.6 → 5.4; laid mines too), laying 16 → **8 frames** (factions/gdo/structures/advanced_mechanics.md > Advanced Minelaying).

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Silhouette **104x60 su** (length x width; user, 2026-12-23: the APC-like body, as the Shadebringer; a rectangle (designer reading); area ×10.90 a light infantry unit for the FullArmor rule; fits one-tile gaps with 2 su a side; was 52x36); MaxHP **175** (user, 2026-12-23; was 140); PointArmor **1** (user, 2026-12-23; was 2), FullArmor **about 10.9** (by the area rule: systems/units.md > FullArmor); SightRange **6 grid units** (user, 2026-12-23: kept; equal to its Range; 8 with Improved Communications); Groupable true; UnitControlCost **3** (user, 2026-12-23; was 2).
- **Upgrades per level**: **+1 Damage per shot** (Barrel Weapons; user, 2026-12-23: "actually let's do weapon upgrades +1", replacing +2 set minutes before; 12 → 15 at level 3; +1 was the designer placeholder of 2026-12-13); **+1 PointArmor** (Vehicle Plating; user, 2026-12-23: kept; designer placeholder, 2026-12-13), FullArmor recalculated by the area rule (was written +1 / +2).
- FixedTurnRadiusMovement (user, 2026-12-23, non-treaded vehicle numbers pass, set against the Shadebringer; times are from standstill to top speed and from top speed to a stop; was per-frame values at 16 fps: radius 80 su, top speed 128 su/s, reverse 48 su/s):
  - ForwardMaxSpeed **240 su/s** (as the Shadebringer; still "a little slower than the Raptor", 288).
  - ForwardAcceleration **240 su/s²** (top speed in **1.0 s**: slower acceleration than the Shadebringer's 0.8 s, user; 1.0 s designer's figure, accepted); Deceleration **480 su/s²** (stops in **0.5 s**, as the Shadebringer).
  - ReverseMaxSpeed **192 su/s** ("a bit faster" than the Shadebringer's 160, user; 192 designer's figure, accepted); ReverseAcceleration **384 su/s²** (reverse top in **0.5 s**).
  - MinimumTurnRadius **128 su** (as the Shadebringer; user said "same turn angle", read as the turning radius).
- Turret TurnRate **240° per second** (user, 2026-12-23, as the Seeker's full-circle turret; replaces 360° per second, the designer's proposal briefly accepted the same day; was 12°/frame at 16 fps, 192° per second).
- **Gun** (user, 2026-12-23): a **relatively high-calibre** multi-barrelled gun; the barrels **fire in turn** (alternating), but **each shot is one hit** with one damage effect, so in play it is a single steady stream; which barrel a shot leaves from is look only. **Damage 12 per shot**, **one shot every 0.625 s** (20 frames; the user first said 0.6 s, not a whole number of frames; "0.25 s is too fast" for this calibre), so **19.2 damage per second** before armour (just above the Slinger (Missile)'s 15 and the Raptor's up to about 17; the highest steady anti-air on the ground but a locked Rocketman's). Phase split (user, 2026-12-23): **Aim 0.125 s, Firing 0.0625 s** (designer's proposal, accepted: quick to aim, to track fast aircraft), **Cooldown 0.21875 s, Reload 0.21875 s** (7/32 s each: the user made them **equal**; the designer had proposed 0.125 and 0.3125). Range **6 grid units** (user, 2026-12-23: kept; Reinforced Barrels 8). (Was Damage 4, Aim/Firing/Cooldown/Reload 1 frame each at 16 fps: 16 per second.)
- Mines: **Buy Mine** **15 Space Crystals** (user, 2026-12-23; was 25), 80 frames (5 s); purchases **queue up to the free stock** (user, 2026-11-26; Q0160): with 0 of 3 carried, three presses buy three mines in 15 s, one after another, each paid at the press; **laying** 16 frames (1 s, stopped); activation radius **48 su** (user, 2026-12-23; was 32 su, 0.5 GU); delay (fuse) **0.5 s** (user, 2026-12-23: kept; was written 8 frames at 16 fps). **Why a long fuse** (user): "it's not the end of the world if a fast unit doesn't get hurt by it"; mines are **more meaningful when many units try to travel across the field**: the first unit sets it off, and the units following it are caught in the blast. Designer arithmetic: a lone vehicle at 240–288 su/s driving straight through is 72–96 su past the mine when it goes off, mostly clear; walking infantry are still over it. The mine stays **hidden to enemies while its fuse burns** (only its owner sees it and the fuse bar); explosion Damage **300** total (user, 2026-12-23: +50%; was 200), AoERadius **64 su**; designer arithmetic, to a unit **centred** on the blast (every unit up to the Twister's 104 × 60 fits inside the circle), before the fuse question: light infantry about 13, heavy infantry about 31, Assault Bike about 50, Raptor about 108, Seeker about 123, Shadebringer and Twister about 135 (after FullArmor; shields take their share at full value first); mine HP **30** (user, 2026-12-23; was 40); **mine SightRange 1 grid unit, PointArmor 8** (user, 2026-12-23: "12 base point armor may actually be too much"; was 12, user, 2026-11-27; Q0182: mines shouldn't be easy to clear), **FullArmor about 3.6** by the area rule (user, 2026-12-23: "follow the rule"; a 16 × 16 mine is ×0.447 a light infantry unit; was written 12, stale since 0860): "blasts don't affect the mine much anyways because it's small"; mine Size: a 16x16 su object, hidden underground.
- **Hard to clear, intended** (user, 2026-11-29; Q0210): with PointArmor 8 and FullArmor about 3.6, weak hits do only the minimum damage, and blasts catch so little of a 16 × 16 mine that they barely hurt it (designer arithmetic, 2026-12-23: a Peacekeeper's or Guard's 8 does the minimum 0.5; a Gunner's 14 does 6, 5 shots per mine (30 HP); minimum-damage hits take 60; a Grenadier's grenade puts about 2.7 on it, so the minimum 0.5; a Rocketman missile about 4.4 after armour, 7 per mine). Kept as is until the full numbers pass.
- Cost: Factory, **150 Space Crystals + 1 Supply, 15 s** (user, 2026-12-23; was 125 Space Crystals + 1 Supply, 320 frames at 16 fps; the Supply since 2026-11-26).
- Panel: BasicCombatUnitInterfaceState plus **R: Lay Mine** (targeted), **F: Buy Mine** and **V: Cancel Purchase** (shown while a purchase is queued; removes the last one with a full refund; designer placeholder key, Q0208).
