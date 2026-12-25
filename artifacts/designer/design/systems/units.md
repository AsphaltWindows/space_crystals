# Units

## Unit
A mobile Object Type, instances of which can exist on the ground, in the air, or underground. Has a Unit Base which determines its movement and attack behavior.

### Faction - FactionEnum
### Silhouette - Mask
### MaxHP - number
### PointArmor - number
### FullArmor - number
**FullArmor rule** (user, 2026-12-22; for **every object**, units and buildings alike): **FullArmor = PointArmor × (the object's area ÷ a light infantry unit's area)**. The reference is the light infantry Silhouette, a circle 27 su across (radius 13.5; area about **572.6 su²**). So against a blast, **every light-infantry-sized patch of any object carries PointArmor's worth of armour** (effective armor = FullArmor × the fraction covered, systems/combat.md > AoEDamage). Examples (designer arithmetic): light infantry ×1; heavy infantry (41 su circle) ×2.31; Raptor and Lancer (48x32) ×2.68; Assault Bike (56x32) ×3.13; Seeker (56x40) ×3.91; Demolisher (80x56) ×7.82; **one grid square (64x64) ×7.15**, so a 2x2 building ×28.6. **FullArmor values written in unit and building docs are superseded by this rule** (they follow from PointArmor); PointArmor values stand.
### UnitBase - UnitBaseEnum
### UnitBaseAttributes[UnitBase] - struct
### TurretAttributes[UnitBase] - struct | None
### AttackAttributes - struct | None
### UpgradesPerLevel - per research line: +Damage for each weapon it upgrades, +PointArmor for an armour line (FullArmor is recalculated from it by the area rule: user, 2026-12-22) (Object Type field: core/entities.md > Object Type; core/tech_and_research.md > Upgrade stats)

## Unit Instance
An Object Instance of a Unit.

### Rotation - number (continuous, degrees)
### CommandQueue - list of UnitCommand
### BaseCommandState[UnitBase] - struct
### BaseBehaviorState[UnitBase] - struct
### TurretCommandState - struct | None
### TurretBehaviorState - struct | None

## UnitCollision
Ground and air units use different collision models.

### Silhouette Rotation
A unit's Silhouette **rotates with its facing** (user, 2026-11-23). A long vehicle facing north is tall and narrow; facing east it is wide and flat. Collision, crushing, range measurement and proximity all use the rotated shape. A long unit fits through a narrow gap only when pointed through it.
- **Turning near obstacles**: see Collision Response (Un-sticking) below. Blocked units don't freeze; they creep and turn out of the contact.

### Collision Response (Un-sticking)
How a ground unit's movement resolves against obstacles each simulation frame (user, 2026-11-23). It is equivalent to **running into the wall every frame**:
1. **Velocity**: add this frame's acceleration to the unit's velocity (per its MovementModel), and compute this frame's turn (heading change).
2. **Displacement**: compute the displacement from the velocity and apply it, together with the turn, to get the new position and facing.
3. **Blocked**: if the movement runs into an obstacle (structure, impassable terrain, another ground unit), the **blocked portion of the movement is dropped** (the unit stops at contact instead of overlapping) and its **velocity is set to 0**.

Consequence: a unit pressed against an obstacle restarts from 0 every frame, so it moves at **single-frame-acceleration speed**. That speed is **the speed 1/16 s of acceleration gives**, whatever the simulation rate (the frame here is the design's 16 fps frame: core/scale.md > Units in the design docs; Q0306): at 32 fps the pressed unit restarts each frame at that speed, not at one 32 fps frame's worth, so the creep is as fast in real time as before. It creeps, but it keeps making its turn while the blocked part of each step is discarded. It gradually scrapes around the obstacle until it is free, then accelerates normally. This matters most for units that can't turn in place (WheeledVehicle: turning needs forward motion), which would otherwise jam against walls.

Applies to all ground units. Overlap caused by the rotation itself (a corner sweeping into a wall) follows the same principle: the blocked part is discarded and the unit never ends up overlapping. The exact geometric method is a technical choice.

**A blocked turn pushes the vehicle clear, in any direction** (user, 2026-12-24; Q0342 option B, the Director's proposal; **replaces 1003's "Vehicles scrape, never back up"**, Q0338): when a **vehicle's** turn is blocked (a corner of its body would sweep into a wall or another unit), it is pushed clear by **the least push that frees the turn, in whatever direction**: sideways or forwards along the obstacle (moving forwards, it scrapes along the wall, keeping its forward progress), or **backwards** off it. The user's reason: "I guess we have to have it push itself back against the wall when turning, for basically all vehicles since they're not perfect circles." Under 1003 a vehicle with its nose flat against a wall couldn't turn even a degree: one front corner must swing into the wall, and only moving the centre away from it makes room (e.g. a 128 × 80 Laser Battery turning parallel to a wall must first move its centre about 11.5 su away, the most at about 32° of turn; the Director's measurement). **Nothing pulls it back** (user, 2026-12-25; Q0343 option A): the push only ever moves the vehicle away from the obstacle, so after the widest point it doesn't come back closer to the wall; it ends parallel **a little farther from the wall than it started** (built: pushed back 11.3 su at most, parallel at about 75 su from the wall where it started at 64), then drives on along its route. Hugging the wall would need a new pull towards it, for no gameplay reason. The push never moves the vehicle into anything else; if **no** push frees the turn (the vehicle is boxed in), **that part of the turn doesn't happen**: it turns as far as it can and stays.
- **The push kills the vehicle's speed** (user, 2026-12-24; Q0342): **whenever a blocked turn pushes a vehicle, in any direction, its speed drops to nothing, and it goes on from rest.** This is the Consequence rule above (a pressed unit restarts from 0 every frame), stated here so it is clear for the push: a tick whose turn is cut, or whose move is pushed, makes the vehicle restart from rest. Wheeled, tracked and hover vehicles alike.
- **Collision handling, not driving**: no vehicle drives a route backwards by itself; backing out on purpose is the player's Reverse order alone (systems/controls/commands.md > Reverse). **On a Reverse order** (mirrored, Q0339) the push is the same: the least push in any direction, so it may go forwards.
- **Pathfinding**: the **planned creeping turn** of a vehicle that starts pressed against terrain or a structure (systems/controls/command_behaviors.md > MovingToLocation, Stuck) **counts on the push**: a vehicle starting nose-flat against a wall creeps round to face away by itself, and following that turn is progress. The **route's corners and the tight-spot check do not** (SpeedTurnRadiusMovement > Tracked pathfinding approach): they go on planning turns that fit without touching anything. The push is the safety net when the plan meets the world (a vehicle starting against a wall, a unit that moved into its way, a turn taken faster than planned), not a manoeuvre the planner chooses, so routine routes don't grind along buildings and plans stay predictable.
- Applies to wheeled, tracked and hover vehicles alike.

### Ground Collision
- Ground units are solid obstacles defined by their Silhouette rectangle
- Units cannot overlap — collision is hard, not soft
- **Friendly yielding** (user, 2026-11-23, replaces "idle units do not move aside"): when a moving unit is blocked by one of its owner's **idle** units (no active command, including units that have arrived), the idle unit takes **one short sidestep** out of the way (infantry walk it in their stride, turning to it: StrideMovement > Rules; Q0275). Enemy units never yield. Two **moving** units never yield to each other or swap places, even friendly ones.
- **Moving units steer around blockers themselves** (user, 2026-11-26, Q0088: documents the movement already built in M1, the Director's `docs/movement.md > 6.3`; the user wants this sidestepping in general): a moving unit looks about **4 body lengths ahead** and shifts to a clear lane; on contact it **steps aside**, switching sides after 1 s. **Which side** (user, 2026-11-26; Q0129): at a **standing** blocker, it goes round **on the side of the blocker it is already on**; **right first** only when it is dead centre. Two **moving** units meeting head-on both step **right**, and a moving blocker is otherwise passed the way the unit leans (unchanged). **The contact step** (user, 2026-11-26; Q0111 context; replaces the 45° step): for **infantry (LightInfantry, HeavyInfantry), hover vehicles (HoverVehicle), DrillUnits (the Subterranean Transport is a tracked vehicle in its above-ground mode; user, 2026-11-26; Q0128) and TrackedVehicles**, the step is at **90°** to its heading (straight sideways), and its length is **the unit's own width** (the size of its Silhouette across its heading), so it clears the lane it was in. **At a slant** (user, 2026-12-15; Q0287): when a straight-sideways step toward the side it's on would push into the blocker's face (it met the face at a slant, leaning away from that side), the unit instead **slides along the face toward the side it's on**, keeping to that side (the shorter way, no stall). **Toward the side it isn't on** (user, 2026-12-16; Q0289 option A): when the step is toward the **other** side (it is still committed to that side from an earlier step, it has switched sides after 1 s, or the blocker is **moving** and it passes the way it leans) and would push into the face, it **slides along the face toward the side it is stepping toward**. It keeps its commit, and nothing stalls. **WheeledVehicles** instead **turn and graze** around the obstacle (user, 2026-11-26). Sliding along the blocker's face is unchanged. **Mechs** turn to face the side, then step sideways the same way (user, 2026-11-26; no Mech units are planned yet). Two units meeting head-on in the open pass each other almost without delay. Only if that fails (e.g. a one-unit-wide corridor) does the stuck rule apply: re-route, then eventually give up (systems/controls/command_behaviors.md > MovingToLocation). Chokepoints and body-blocking stay meaningful.
  - **Who yields** (user, 2026-11-23): only units with **no active command** yield. Units on **Hold Position** don't (so players can deliberately wall a passage), and neither do units busy with a stationary task (attacking from where they stand, mining, constructing).
  - **Unit modes don't matter**: a mode such as the Peacekeeper's raised Riot Shield isn't a task. An idle Peacekeeper with the shield raised yields like any idle unit.
  - **Vehicles** (user, 2026-11-26; Q0119): an **idle vehicle doesn't yield** (it can't take a sidestep; it stands like a unit on Hold Position). **Which vehicles** (user, 2026-11-26; Q0172): **WheeledVehicle, TrackedVehicle and a DrillUnit in its above-ground mode** stand (they don't yield and don't take the idle push-apart nudge). The **HoverVehicle yields** like infantry, since it can move any way. **Own idle infantry yield to a moving vehicle** as to any unit. A vehicle **reverses only on the Reverse order** (never by itself, e.g. no automatic three-point turns), and a point inside its turning circle (e.g. just behind it) is reached by a **forward loop**.
  - **Units that can't move never yield**: a deployed Artillery Rig is treated like a building, a fixed obstacle.
  - **No yielding within the same group order**: a unit that has arrived under a group order (one order given to several units at once, systems/controls/commands.md > Group Destinations) does **not** yield to members of that same order that are still arriving. They stop against it (see systems/controls/command_behaviors.md > MovingToLocation > Occupied target location). It yields normally to every other own unit. This lasts until the unit receives a new order (user, 2026-11-23).
  - TBD: sidestep distance; whether allied (not own) units yield once teams exist.
- **What pathfinding knows** (user, 2026-12-23, option B; following "blockades far away are rarely things you know about until you see them anyways"): a unit plans its path with **the terrain as it truly is** (the map's terrain is known to every player) and **structures as its player knows them**: **own and allied structures** as they are, **enemy and neutral structures as last seen** (the remembered objects of core/vision.md > Targeting remembered objects), so a structure never seen isn't avoided and a destroyed one is still avoided until seen gone. Nothing about the real state leaks through a route. An unseen blockade is met on arrival and handled by the ordinary rules (deviation, rejoin, stuck, full re-path), with the newly seen structure then part of what the unit knows. (Designer readings: units, being mobile, are handled by collision and steering as now, not by the path search beyond what is seen; "allied" once teams exist.)
- **Vehicles through one-tile gaps** (user, 2026-12-23; Q0324): a vehicle's path is planned **by its width**, not its length: **every light vehicle fits through a one-tile (64 su) gap**, e.g. between two buildings, with **at least 2 su to spare on each side** (widths: Assault Bike 36, Raptor 52, Seeker 60, Lancer 60 su; the Lancer was narrowed from 64 for this). A vehicle may scrape round a turn inside a narrow gap (the un-sticking rule handles it). **2 su a side is enough** (the Director's measurement, Q0328: every light vehicle passes straight through without contact; turning into a gap at a right angle, the turning circle, not the width, decides how close a vehicle comes to the corner, so wider clearance wouldn't help there). The widths stay.
- Moving units must pathfind around occupied space
- **Exception, gathering Drones**: Drones on a Gather job pass through each other, of any player (factions/colonists/units/drone.md > Gathering > Gathering Drones pass through each other).
- **Units that already overlap** (user, 2026-11-24): two ground units that overlap without being allowed to (e.g. a Drone ordered to Move while it sits inside another Drone it had passed through) **ignore each other until they have separated**; from then on, normal collision applies between them.
  - **Idle units push apart** (user, 2026-11-24): an **idle** unit (no active command, the same units that yield; see Who yields) that overlaps another unit moves off automatically, a short unordered nudge, until they no longer overlap (infantry walk it in their stride, turning to it: StrideMovement > Rules; Q0275). Two idle overlapping units both move apart. Units with an active command (moving, mining, Hold Position) are not moved; they separate by carrying on with their order. So units never stay stacked on top of each other.
- Ground units collide with other ground units, with structures, and with **Space Crystals patches and Supply Delivery Stations** (their footprints are solid; user, 2026-11-23). A depleted patch disappears and its tile opens up, so the map's paths can change during a game.

### Underground Collision
- Underground units **do not collide with each other** (user, 2026-11-23): they pass through one another freely, so underground traffic never jams.
- **Surfacing**: an underground unit is **not allowed to surface** where its Silhouette would overlap an above-ground unit (user, 2026-11-23), nor a structure or terrain impassable for its surface form. It stays underground until the player surfaces it somewhere clear. It neither waits automatically nor gets moved to another spot.
- **Reserved while surfacing**: once a unit has started surfacing, its surface footprint is **reserved** (for the Subterranean Transport, which surfaces moving one length forward, the footprint **one length ahead**, where it ends: factions/syndicate/units/subterranean_transport.md; user, 2026-12-25). Ground units treat it as occupied (an obstacle) and can't move onto it, and nothing can be built there, until surfacing completes (user, 2026-11-23). **While surfacing, the unit itself is on the surface** for visibility and targeting (user, 2026-12-12; Q0251): visible to every player who sees the spot, and targetable by Ground attacks, from the start of surfacing. "Nothing built there" means **surface** buildings: an underground Syndicate expansion can still be placed beneath the spot, as beneath any ground unit (user, 2026-11-29; Q0219).

### Air Collision
- Air units ignore terrain: they can fly over every tile of the map (user, 2026-11-23).
- **Map edge**: HoverCraft stay inside the map. **Gliders may unavoidably travel a little outside the map edge** while turning or circling, since they can't stop (user, 2026-11-23). Orders can only target points inside the map (a Glider never goes outside on orders, only while turning or circling, e.g. its idle circle around a point near the edge). A Glider outside the map edge **stays visible and attackable as if it were at the nearest edge tile** (user, 2026-11-23), so the edge is never a safe parking spot. **Maximum overshoot: no cap, no special edge behaviour** (user, 2026-12-13; Q0258, option a): a glider's **straight flight on an order ends at the edge** (it never flies straight on past it), and the **turn that follows goes out as far as its turning circle takes it** (an estimate, not a bound: Q0261, 2026-12-14: a turn that curves back toward the map goes out about one turning radius, ~350 su for a Talon; one that sweeps **outward** first, e.g. after crossing the edge on a diagonal, goes out up to about **two turning radii**, ~600 su for a Talon, at worst. No turn-direction rule at the edge: the rule governs, not the figure). Rationale (user): a cap or turning before the edge would need separate map-edge behaviour for gliders, not worth it; since a glider outside stays visible and attackable, going out farther gives it nothing.
- Air units do not collide with ground units or structures
- Air units use soft separation with other air units — a gentle repulsion force that prevents stacking but does not hard-block
- SeparationRadius — per unit type, circular, the distance at which air-to-air repulsion activates. Must be larger than the unit's Silhouette
- **Gliders push apart slowly** (user, 2026-11-27; Q0148): gliders do separate, but with a **much weaker** repulsion than other air units (**a third** of the HoverCraft strength, user, 2026-11-26, Q0152, to try; was a quarter), so they drift apart gradually, mostly while circling, and their attack runs and loops are barely bent. Expect them to take **roughly 10 seconds or more** to spread out after bunching (at a quarter, six Sparrows sent to one point took 11–17 s), not a few seconds. The SeparationRadius rule above applies to them too.

### Crushing
Units whose UnitBase can crush (TrackedVehicle, Mech, and a **DrillUnit in its above-ground mode**: user, 2026-11-26, Q0153; never underground) crush enemy units whose UnitBase has Crushable = true (Light Infantry).
- **Effect**: instant death of the crushed unit.
- **Not a unit in stasis** (user, 2026-12-07; Q0234): Light Infantry in stasis takes no damage, so it isn't crushed; it blocks the crusher like an idle vehicle (systems/mechanics/stasis.md).
- **Trigger**: the crusher's Silhouette overlaps a crushable enemy **while the crusher has any speed** (Locomotion = Moving, Reversing or **Stopping**: a braking or coasting crusher still crushes; user, 2026-11-27; Q0178).
- **Pathing exception to hard collision**: crushers may path and drive through crushable enemies — those enemies are not obstacles to them.
- **Stationary crushers do not overlap**: a crusher with no speed (Stationary and not turning; turning in place still crushes, below) remains a normal hard obstacle; crushable units cannot walk into it.
- **Crushable units avoid crushers**: crushable units still treat crushers as obstacles in their own pathing (they never walk into a crusher).
- **No friendly crushing**: crushers cannot run over their own or allied crushable units; those remain hard obstacles and crushers must path around them.
- **Turning in place crushes** (user, 2026-11-26; Q0153): a crusher turning in place (Stationary + Turning) **crushes the crushable enemies its turning Silhouette sweeps over**; they don't block the spin. Own and allied crushable units still block it (No friendly crushing): the spin stops at contact. A crusher that is stationary and **not** turning stays a hard obstacle, as above.

## MovementModel
Defines how a unit moves, turns, accelerates, and decelerates. Each UnitBase uses one of six movement models.

### Value - MovementModelEnum

## TurnRateMovement
Unit turns in place or while moving at a fixed rate. Fast acceleration and deceleration provide responsive, direct movement typical of most units in modern RTS games.

### TurnRate - number
### Acceleration - number
### Deceleration - number
### MaxSpeed - number

## StrideMovement
(user, 2026-12-15; replaces TurnRateMovement for **LightInfantry and HeavyInfantry**, every faction) Infantry **walk in strides**, as in Brood War (the user's reference): the unit's position really advances in **steps** that follow a repeating **stride cycle**, not at a constant speed, so it reads as walking rather than gliding. The walk animation is drawn in step with it.

### StrideCycle - seconds
The length of one stride cycle (e.g. two footfalls). Written in seconds so it doesn't depend on the simulation rate.

### StridePattern - list of shares
How the cycle's distance is split over the cycle: the cycle is divided into equal parts, each covering a given share of the distance (shares add up to 100%). **Each infantry unit type has its own stride** (user, 2026-12-15).

### MaxSpeed - number
The **average** speed over a full cycle; a cycle covers MaxSpeed × StrideCycle.

### TurnRate - number

### Rules
- **Real movement** (user): the simulation moves the unit by its stride's steps, frame by frame; the average is MaxSpeed. No Acceleration or Deceleration: the first step comes on the first frame of moving.
- **Speed changes play the stride faster or slower** (user, 2026-12-15, option b): a movement speed buff or debuff (e.g. Urgency, a Metabolism percentage) **shortens or lengthens the cycle** in proportion, with the same steps, so the legs visibly move faster. **An effect's own doc may instead give the unit a different stride pattern** (user: possibly the Cults augmentations; not decided).
- **Starting**: the stride starts at its first step.
- **Start jitter** (user, 2026-12-15; Q0267, option a, Brood War's): **after the move to 32 frames per second** (core/scale.md > FramesPerSecond), an infantry unit given an order **by the player** waits a **random 0, 1 or 2 frames** (0 to 0.0625 s at 32 fps) before setting off on its new path, so a group ordered together doesn't step in lockstep. Only player-given orders (not movement the unit starts by itself, e.g. chasing a target it acquired), only StrideMovement units. Its stride then starts at its first step. The random draw must be deterministic (same on every machine and in replays: Director). The order's marker shows at once (Director). **Until the 32 fps move, no jitter.**
  - **Whose orders** (user, 2026-12-18; Q0308): **every player's commands**, a person's or a **computer player's** alike (computer players give orders through the same commands). Movement a unit starts by itself (an acquired target, a building's rally point) still gets none.
  - **Queued orders: as in Brood War** (user, 2026-12-18; Q0308). Each command given to a unit, immediate or Shift-queued, **marks** it; the **next time it sets off on an order** it waits the 0–2 frames, and the mark clears. So:
    - an immediate order waits when the unit sets off;
    - a Shift-queued order waits when the unit reaches it and sets off, unless the unit has already set off on an order since that command (each command gives one wait, at the next set-off);
    - **any set-off uses the mark**, including on an order the game gives (a supply run, a landing; boarding a transport is such a set-off, so a unit is never ejected still marked: Q0316): the unit waits there and the mark clears (user, 2026-12-22; Q0311; as in Brood War, where the flag is used at a walking unit's next path start whoever gave the order);
    - e.g. Stop, then Shift-Move, for a group: each unit waits when it sets off on the Move, so the group doesn't step in lockstep. (Not Hold, then Shift-Move: a Hold never completes, so a Move queued behind it never starts: systems/controls/commands.md > HoldPosition; Q0310.)
  - **A unit already walking** (user, 2026-12-18; Q0309, option A): during its wait it **carries on as before the order** (walking its old path, standing or turning), then takes the new path. The order itself is the unit's at once (its marker, anything that reads its current order); only the switch to the new path waits. So redirecting a walking army doesn't stutter.
    Source (designer, 2026-12-18): OpenBW's re-implementation of Brood War (`actions.h`: every player command, queued or not, sets a flag on the unit; `bwgame.h > movement_UM_StartPath`: the next path start of a walking unit with the flag waits `lcg_rand(0..2)` frames and clears it). (In Brood War itself the computer's own orders don't set the flag; here they do, per the user.)
- **Stopping: at once, mid-stride** (user, 2026-12-15): on reaching its destination, or stopping to attack, the unit stops that frame; a final step that would carry it past the destination is **trimmed** to end on it. Locomotion = Stopping lasts no time.
- **Turning only between strides** (user, 2026-12-22; replaces "Turning: the fastest sequence" of 2026-12-15 and its follow-ups, Q0276, Q0278, Q0307, Q0312, below): an infantry unit **never turns while striding**. Each frame it picks one of these options:
  - **Not mid-stride** (standing, or on the frame a stride has just ended): **do nothing**; **just turn**; **turn and begin a stride**; or **just begin a stride**.
  - **Mid-stride**: **continue the stride** or **stop**.
  - **How far it turns in a frame**: **any angle from 0 up to its TurnRate's worth** (user): with TurnRate 1440°/s, **up to 45° per frame at 32 fps** (a U-turn takes 4 frames, 0.125 s; a correction of up to 45° fits into the frame a stride begins).
  - **During a stride it walks dead straight**, on the heading it had when the stride began, so its path is **straight legs, one stride long** (a Peacekeeper's stride covers 72 su), with **no curves**.
  - **Walking on**: when a stride ends and the unit keeps going, it may **turn and begin the next stride on that same frame** (user), so a long walk is a chain of strides with a heading correction (up to 45°) at each joint, every StrideCycle (0.5 s).
  - **Stopping mid-stride** is always allowed (user): a new order, or a destination reached, stops the unit at once (Stopping, above); a stride begun afterwards starts at its first step (Starting, above). So a new order never waits for a stride to finish.
  - Why (user, 2026-12-22): the curve rules kept raising questions (flip-flops between curving and turning at 32 fps; how far a curve may stray from the line); with turning only between strides, the only straying from a planned line is from collisions.
  - **Planning** (from 0841/0842, still in force): the unit plans its sequence of options **once** for the quickest arrival (how is the Director's call) and follows it; it **replans only on a new order or destination, or when it deviates from its expected position** (a small deviation steers it back onto the plan; a large one recomputes the path: systems/controls/command_behaviors.md > MovingToLocation, step 4). Thresholds: to define.
  - (Superseded 2026-12-22, kept for history:) - **Turning: the fastest sequence** (user, 2026-12-15; Q0276, option a; replaces "always walks the curve" of the same day): whenever an infantry unit must change direction, **standing or already walking**, it takes **whichever is faster**: **walking the curve** (each frame it rotates toward where it must go by at most its TurnRate, then steps along its new facing: a short arc) or **turning in place first** (it stops at once, turns at TurnRate (CanTurnInPlace) without stepping, then sets off along its path, its stride starting at its first step). The same principle as the vehicles' approach to a firing position (systems/controls/command_behaviors.md > AttackingObject, step 4): the pathing picks the optimal sequence of actions, turning in place included.
      - In practice (designer reading): small changes of direction are walked as a curve; a **big turn** (e.g. a destination behind the unit) is turned in place first, since a loop takes about as long and leaves the unit off its line. Most changes on the move are small, so walking units mostly curve.
      - How "faster" is computed is the Director's call; the requirement is the quickest arrival.
      - **Details** (user, 2026-12-15; Q0278, option A): a turn in place **steps in the frame its turn completes** (as any frame that turns and steps: turn, then step), so the first step comes on the turn's last frame, not the frame after. The quicker sequence is chosen **at every point of the stride**, with **no angle threshold**: e.g. a walker ordered straight behind it curves at the few stride positions where its next steps are short (curving is quicker there) and turns in place at the others. (Since 2026-12-22, Q0312: the choice is no longer re-made at every point of a turn. It is made **when a turn starts**, as a plan that may mix both, below; "at every point of the stride" now means a turn may start at any stride position.)
      - **Each turn is planned once, as the best mix** (user, 2026-12-22; Q0312; **replaces** "a turn in place, once begun, is finished in place" of 2026-12-18, Q0307): when a turn starts, the unit plans the **quickest way through the whole turn, including mixes**: turning in place for part of it and walking the rest as a curve (or curving, then turning in place), as well as a pure curve or a pure turn in place. It then **follows that plan without re-deciding each frame**. Why: re-checking every frame between the two pure options made units flip-flop mid-turn at 32 fps (a walker sent behind stepped sideways mid-pivot; a curving unit stopped and pivoted); the re-checks were in effect finding mixed plans, which are quicker. Planning the mix up front keeps the quickest arrival and makes each turn one consistent movement. Accepted: the best mix may itself be "pivot partway, then curve out", so a unit sent behind may step off before facing its destination fully.
        - **Replanning**: only when **a new order or destination** is given (including the next waypoint of its path, which starts a new turn), or when the unit meets **an unexpected collision that justifies it** (user). Which collisions count (user, 2026-12-22): the movement system's existing trigger, **the unit deviating from its expected position** (systems/controls/command_behaviors.md > MovingToLocation, step 4): a bump that leaves it on its plan changes nothing; a small deviation steers it back onto the plan; a large one recomputes the path, and the turn is planned again from there. Thresholds: to define.
        - (Superseded, 2026-12-18: **A turn in place, once begun, is finished in place** (user, 2026-12-18; Q0307, option B): the choice is made when the turn starts. A unit that starts turning in place keeps turning in place until it faces its way, then steps, even if walking the rest as a curve would become quicker partway through. Why: at 32 fps the re-made choice had a walker sent straight behind step sideways mid-turn; this keeps the behaviour the same at any simulation rate. It doesn't stop walking turns: a turn that starts as a curve is still walked, and a new order or destination makes a new choice.)
- **Collisions**: as every ground unit (Collision Response): the blocked part of a step is dropped; the stride's rhythm runs on (designer reading).
- **Unordered moves are walked too** (user, 2026-12-15; Q0275, option 2): the idle **make-way sidestep** (Friendly yielding) and the idle **push-apart nudge** (Units that already overlap) are walked like any walk: the unit turns toward where it must go at its TurnRate and strides there, ending facing that way. No gliding with the facing kept. (In Brood War, the reference the user picked for strides, an overlapping unit likewise makes a short ordinary move to the nearest free spot.)

**Placeholder** (designer, 2026-12-15; until each infantry type gets its own stride, in the numbers pass or with its walk animation): **every infantry type uses the default stride**: StrideCycle **0.5 s**, StridePattern **40% / 10% / 40% / 10%** (two quick footfalls with a slow part after each); **TurnRate 1440° per second** (90° per frame at 16 fps) (the user is open to "slowing it a little" from today's instant 180°/frame; a U-turn takes 2 frames). Each unit's MaxSpeed is unchanged.

## FixedTurnRadiusMovement
Unit cannot turn in place. Turns at a fixed minimum radius regardless of speed. Can stop and reverse. Models a simple wheeled vehicle with no drift or slippage.

### MinimumTurnRadius - number
### ForwardAcceleration - number
### ForwardMaxSpeed - number
### ReverseAcceleration - number
### ReverseMaxSpeed - number
### Deceleration - number

## SpeedTurnRadiusMovement
Unit can rotate in place by spinning treads in opposite directions. Turn radius increases with speed due to the mechanical constraints of tread width and differential tread speeds. Small directional adjustments at speed cost little momentum, but sharp turns require significant slowing or a complete stop.

### TrackWidth - number (space units: the distance between the two treads' **centre lines**; user, 2026-12-24: wider treads on the same hull put the centres closer together. With treads flush with the sides, TrackWidth = Silhouette width − one tread's width)
### SpinFactor (k) - number (default **3**; per vehicle, for its treads: grip pattern, tread width, pads; user, 2026-12-24)
### Acceleration - number
### Deceleration - number
### MaxSpeed - number
### ReverseMaxSpeed - number

**The turning law** (user, 2026-11-26; Q0153; replaces SpeedToTurnRadiusRatio, whose radius-proportional-to-speed law gave the same turning rate at every speed). It follows the two treads: forward speed is their average, turning comes from their difference, and each tread's top speed is MaxSpeed. At full speed both treads are already at maximum, so the vehicle **can't turn at all**.
- **Spin rate** (stopped, treads in opposite directions; **law F**, user, 2026-12-24; replaces SpinRate = 2 × MaxSpeed ÷ TrackWidth, which ignored the treads' sideways scraping and made small vehicles spin a full turn or more per second):

  **SpinRate = k × 2 × MaxSpeed ÷ Length × (1 − (Length ÷ TrackWidth) ÷ Limit)** radians per second (MaxSpeed in su/s, Length = the Silhouette's length in su).
  - **k** (SpinFactor): **3** by default, per vehicle if its treads differ.
  - **Limit**: **3**, the length-to-track-width ratio at which a vehicle couldn't pivot at all; every design keeps comfortably below it.
  - Why (real tracked-vehicle steering, simplified): to spin, the treads' ends scrape sideways, which resists in proportion to **length**, so spinning is limited by the engine (the same engine that sets top speed), giving 2 × MaxSpeed ÷ Length; and the farther the vehicle's length is from its track width's lever, the more its treads slip, falling to no pivot at the Limit.
  - So **equal top speeds still turn differently**: a long vehicle, or one long for its track width, turns slowly. The treaded vehicles' **effective speeds** are told apart this way (Treaded vehicle relationships).
  - A cap at the treads' own speed (2 × MaxSpeed ÷ TrackWidth) is not part of the law (open; it would only bind for very squat designs).
- **Sharpest turn at speed v**: **maxTurnRate = SpinRate × (1 − |v| ÷ MaxSpeed)**. It falls in a straight line from SpinRate when stopped to **0 at MaxSpeed**.
- **Tightest radius at speed v**: **|v| ÷ maxTurnRate** (designer arithmetic).
- **Reversing** uses the same law with the speed's size |v|; reverse is capped at **ReverseMaxSpeed**, which **equals MaxSpeed by default** (user, 2026-12-24: "let's make them being equal the new rule"; treads are symmetric, and reverse only happens on the Reverse order, so it changes no automatic driving; replaces the placeholder of half MaxSpeed). A unit may be given a slower reverse in its own doc, e.g. one that fires forward through a narrow turret arc, where full-speed reversing while firing would be a strong kite (to review for the Demolisher; the Laser Battery keeps the default, user, 2026-12-24). Vehicles reverse only on the Reverse order (UnitCollision, "Vehicles").
- Turning costs no speed by itself (no skid drag); to turn more sharply, the vehicle slows with its Deceleration.
- **Example** (Artillery Rig, MaxSpeed 160, 184 long, TrackWidth 90; designer arithmetic): Length ÷ TrackWidth ≈ 2.04, so SpinRate ≈ 3 × 2 × 160 ÷ 184 × 0.32 ≈ 1.66 rad/s ≈ **95° per second** when stopped; at half speed about 48° per second on a radius of about 96 su; at full speed it can't turn.
- **Placeholder TrackWidth** (designer, 2026-11-26): about **¾ of the Silhouette's width**: treads each about a **quarter of the width**, flush with the sides, have their centre lines ¾ of the width apart. Under law F, **wider treads** (smaller TrackWidth) mean a **slower** spin through the Limit term, unless the vehicle's k is raised for them. Each vehicle's tread width is set in its own doc.

**Pathfinding note** (user, 2026-11-23): tracked units can reach the same place along many different paths by trading speed for turning rate (slow down for a sharp turn vs keep speed on a wide arc). To choose the optimal path, the implementation may use **pre-computed values** (e.g. tables of maneuvers: time and space needed to turn by a given angle from a given speed).

**Tracked pathfinding approach** (user, 2026-12-24; Q0336 option A, the Director's proposal): **not** a full search over position, heading and speed (too costly on large maps, hard to keep deterministic, little gain when other units interrupt exact plans: "predictable, not optimal").
- **Route**: the common tile search, on tiles wide enough for the vehicle, smoothed into straight legs; tiles with little room to turn cost a little more. **Turns cost time** in the route search too (from the turning law), so a slightly longer route beats one with several stop-and-spins.
- **Corners**: at each corner the vehicle takes the quickest speed whose arc fits the free space, from full speed down to a stop and spin (the Pathfinding note's manoeuvre table, in closed form); each arc becomes waypoints.
- **Speed plan**: one pass along the whole path so the vehicle brakes in time for every corner, not only the next, and accelerates as the law allows.
- **Tight spots**: before driving a path, each corner is checked with the vehicle's real shape. Where neither an arc nor a spin fits, a small local search over position and heading (straight moves, arcs at a few speeds, spins by fixed angles; swept shapes may be pre-computed per vehicle type) finds a **forward-only** manoeuvre (reversing is the player's alone: systems/controls/commands.md > Reverse); if none exists, that corner is closed to the vehicle and the route is searched again. This is the creeping-turn mechanism (systems/controls/command_behaviors.md, 0910) used at every corner. **These planned turns touch nothing**: they don't count on a blocked turn's push (Collision Response > A blocked turn pushes the vehicle clear; Q0342), which only catches what the plan didn't foresee; a vehicle that **starts** pressed against an obstacle is the exception, its creeping turn counts on the push.
- **Consequence** (accepted): the planner never sends a vehicle where it can't turn out of forwards, unless that place is its destination, so in tight bases big vehicles may take longer routes or stop short, and the player backs them out with Reverse.

## DragMovement
Unit accelerates with thrust. OmniDirectionalAcceleration provides thrust in any direction. ForwardAcceleration provides additional thrust in the unit's forward facing only. Total forward thrust is OmniDirectionalAcceleration + ForwardAcceleration. Drag continuously opposes movement, and effective maximum speed is reached when total thrust and drag reach equilibrium (MaxSpeed = (OmniDirectionalAcceleration + ForwardAcceleration) / DragRatio). Air units typically have high drag and high acceleration, relying on drag alone to stop. Ground hover units have lower drag and actively thrust in the opposing direction to decelerate and change direction.

**One pathing algorithm for all DragMovement units** (user, 2026-12-22: "all hover vehicles should share the same pathing algorithm. Including hover aircraft I think"; first set for the Lancer, factions/colonists/units/lancer.md):
- **Controls per frame**: in each frame the unit may, each independently and each optionally: apply **omnidirectional thrust in any direction**, from none up to its OmniDirectionalAcceleration; apply **forward thrust**, forwards only, from none up to its ForwardAcceleration; **turn** either way, from none up to its TurnRate's limit per frame.
- **Moves**: told to move somewhere (e.g. a point behind it), the unit's pathing **picks the optimal path** over these controls, turning round to use forward thrust where that is fastest (designer reading: planned once, re-planned on deviation, as for StrideMovement: systems/controls/command_behaviors.md).
- Covers ground hover vehicles and hover aircraft alike (DragMovement units). **Stop and Hold Position brake without turning round** (user, 2026-12-23: "all hover units use that rule"; first the Lancer's own, factions/colonists/units/lancer.md > Braking on Stop and Hold Position): every DragMovement unit, ground hover vehicles and hover aircraft alike, brakes on Stop or Hold Position with **omnidirectional thrust and drag only**, never turning round to use its forward thrust.

### ForwardAcceleration - number
### OmniDirectionalAcceleration - number
### DragRatio - number
### TurnRate - number

## GliderMovement
Unit must always maintain movement to stay airborne. When idle, the unit circles at a low speed in tight loops. When given orders, the unit accelerates to max speed. Turn radius is governed by centripetal acceleration (r = v²/a), so higher speeds produce wider turns and lower speeds allow tighter circles.

### IdleSpeed - number
### MaxSpeed - number
### Acceleration - number
### Deceleration - number
### MaxCentripetalAcceleration - number

## UnitBase
Determines a Unit's movement behavior, physical characteristics, and interaction with terrain. Each UnitBase has a MovementModel and a set of properties that define how the unit navigates the battlefield.

### Value - UnitBaseEnum
### Domain - Ground | Air | Underground
### CanHaveTurret - boolean (renamed from HasTurret, user 2026-11-24: whether units of this base **can** carry a turret; whether a particular unit actually has one is set by its own TurretAttributes, e.g. the unarmed Drone's are None)
### DirectionalArmor - boolean
### RuggedTerrain - boolean (can the unit enter Rugged tiles? If false, Rugged tiles are **impassable** for it, like any non-Traversible tile: its Silhouette may never overlap a Rugged tile. User, 2026-11-23. Ground domain only: air units ignore terrain, so this flag has no effect for them)
### Crushable - boolean
### CanTurnInPlace - boolean
### CanReverse - boolean
### MovementModel - MovementModelEnum
### MovementModelAttributes[MovementModel] - struct

## Infantry by faction
(user, 2026-12-15: "the established standard") **Syndicate and Colonists infantry are HeavyInfantry; GDO and Cults infantry are LightInfantry.** A new infantry unit follows its faction's standard unless the user decides otherwise.
- **Infantry Silhouettes are near-circles** (user, 2026-12-15; replaces the 24x24 and 36x36 squares, and the Colonists' 36x36 of the same day): **LightInfantry 27 su across** (radius 13.5), **HeavyInfantry 41 su across** (radius 20.5). An **odd diameter**, so the shape has a true centre space unit (user). "Near-circle": a circle at space-unit resolution, or a close polygon (the Director's call). Being round, an infantry unit's shape is the same whichever way it faces, and its melee reach is its radius + 8 su from its centre (systems/combat.md > Range Measurement). The areas are about those of the old squares (573 su² vs 576; 1320 vs 1296), so area damage shares barely change.
- A new infantry unit takes its type's circle unless the user decides otherwise.
- **Heavy infantry are generally faster than light infantry** (user, 2026-12-15): heavy infantry aren't slow, armoured foot soldiers; they are **enhanced**. Exception: **heavily augmented Cults infantry** may outpace them (factions/cults/augmentation.md).
  - **Syndicate** heavy infantry: **cybernetic**, or supported by **exoskeletons**.
  - **Colonists** heavy infantry: **combat suits**, and **heavily biologically engineered / evolved** bodies.
  - **Light infantry** (GDO, Cults): ordinary humans with ordinary gear (designer reading from the contrast; the factions' own Look lines give the detail).

## Infantry relationships
(user, 2026-12-15; numbers pass, first batch: the **basic and tier 1 / 1.5 infantry and the workers**: Peacekeeper, Rocketman (GDO); Agent, Guard, Grenadier (Syndicate); Recruit, Militant, Gunner (Cults); Legionnaire, Slinger (Colonists). Not in it: Field Engineer, Drone Operator, Disciple, Psion; and the Colonists **Drone**, taken out by the user on 2026-12-16 (a hovercraft, left for later).)

The user sets **orderings first** ("ordinalities"); numbers are then chosen to fit them. Orderings settled so far:
- **Speed**: heavy infantry faster than light, as a rule (Infantry by faction). **Slowest: the Rocketman and the Gunner, tied.** The **Rifle Legionnaire and Slinger are faster than the Peacekeeper**; the **Guard is the exception among heavy infantry**, at the Peacekeeper's speed (user, 2026-12-15: a defensive unit, against the raiding Grenadier; see Base range and speed tiers).
- **Base range and speed tiers** (user, 2026-12-15; **before any range or speed upgrade**; replaces the "so far" chains of the same day). Units in braces share a tier (designer reading: equal or about equal):
  - **Range**: **Rocketman > Slinger (Missile) > {Grenadier, Gunner} > {Legionnaire (Rifle), Slinger (Rifle), Guard} > {Peacekeeper, Militant} > Agent > {Legionnaire (Sabre), Psion} > Recruit** (the last three melee: the Sabre and Psion with the shared 8 su reach, the Recruit with 4 su; user, 2026-12-16; Q0294; was {Legionnaire (Sabre), Recruit}).
  - **Ranges** (user, 2026-12-16; in grid units, measured from the attacker's centre to the target's edge: systems/combat.md > Range Measurement): **Rocketman 7**; **Slinger (Missile) 6**; **Grenadier, Gunner 5**; **Legionnaire (Rifle), Slinger (Rifle), Guard 4**; **Peacekeeper, Militant 3**; **Agent 2**; **Legionnaire (Sabre), Psion melee** (8 su gap); **Recruit melee, 4 su gap** (user, 2026-12-16; Q0294). One grid unit (64 su) between neighbouring tiers. **Lowered by one the same day** (user, against range power creep): first set at 8 / 7 / 6 / 5 / 4 / 3, which put the top infantry past every turret (5–6) and most vehicles (4–6), past their own sight by up to 2, and pushed the Demolisher to 9 and garrisons to 9. **Sight** (user, 2026-12-17): **all basic infantry and the Rocketman see 7 grid units** (was 5, the Rocketman 6), so **no batch-1 infantry out-ranges its own sight** (the Rocketman's Range equals its sight). Consequences (designer arithmetic): a 1 grid unit gap takes a tier-3 unit (144 su/s) about 0.44 s to close, and a tier-4 unit (128 su/s) 0.5 s.
  - **Speed** (revised by the user the same day, to set the defensive Guard apart from the raiding Grenadier: the Guard a little slower than the other heavy infantry, the Grenadier a little faster): **{Grenadier, Agent} > {Legionnaire (both forms), Slinger (both forms)} > {Guard, Peacekeeper, Militant, Recruit} > {Rocketman, Gunner}** (the Agent joined the Grenadier's tier, user, 2026-12-15: same exoskeleton chassis, and it needs the speed to deliver resources and scout new Tunnel locations). The other Cults infantry (Disciple) move with the Militant.
  - **Speeds** (user, 2026-12-16; in space units per second; 1 grid unit = 64 su): **tier 1 Grenadier, Agent 192 su/s** (3 GU/s); **tier 2 Legionnaire, Slinger (both forms) 176 su/s** (2.75 GU/s); **tier 3 Guard, Peacekeeper, Militant, Recruit 144 su/s** (2.25 GU/s; the GDO's Field Engineer and Drone Operator too: user, 2026-12-17, A0005; the Disciple with the Militant); **tier 4 Rocketman, Gunner 128 su/s** (2 GU/s). Reference points the user looked at (in each unit's own collision widths per second): a StarCraft: Brood War Marine about 5.6 (8.4 stimmed); a Red Alert 3 War Bear about 8.5; a Red Alert 3 Imperial Warrior about 3.6–5 walking, 5.4–7.5 in Banzai charge. Ours: light infantry (27 su) at 144 about 5.3 widths/s; heavy infantry (41 su) at 192 about 4.7. **The Psion** joins **tier 1, 192 su/s** (user, 2026-12-16: "because he's only carrying 1 weapon"). Consequences (designer arithmetic): a tier-2 unit gains 32 su/s (half a grid unit per second) on a tier-3 unit when kiting; Cults infantry with both augmentations at Level 3 (+60%) move about 230 su/s, faster than tier 1, as intended (Infantry by faction).
- **Range**: **the Rocketman has the longest** (it can't chase, so it needs reach). It is GDO's answer to kiting: it keeps Peacekeepers from being endlessly kited by faster, longer-ranged enemies (factions/gdo/units/rocketman.md > Gameplay uses), so its range must beat theirs. The Slinger (Rifle)'s equals the Rifle Legionnaire's; the Slinger (Missile)'s is longer, second only to the Rocketman's (Base range and speed tiers).
- **Kiters of the Peacekeeper** (user, 2026-12-15): the **Rifle Legionnaire and the Slinger** are each **faster and longer-ranged than the Peacekeeper**, so Peacekeepers alone can be kited by them; the **Rocketman out-ranges them**. (The **Guard** was named too, but the revised speed tiers put it at the Peacekeeper's speed: it out-ranges the Peacekeeper but can't out-run it.) The **Guard's range is raised above the Peacekeeper's** (user: "otherwise Syndicate anti air just seems way too weak"; replaces "tougher but shorter range", 2026-11-24). The other candidates (Agent, Recruit, Militant) were not named. By the base tiers (above), the **Grenadier** is also faster and longer-ranged than the Peacekeeper; the **Agent** is faster but shorter-ranged.
- **The Peacekeeper** (user, 2026-12-15): **shorter-ranged than both heavy-infantry generics** (Guard, Rifle Legionnaire) and **slower than the Rifle Legionnaire** (the Guard's speed was later set equal to it), so it needs long-range support (the Rocketman). Its attack is **not too fast** (so armour doesn't blunt it much), with **most of its cycle in Reload**, so it can shoot and move (factions/gdo/units/peacekeeper.md > Gameplay uses).
- **The Militant** (user, 2026-12-15): **the same speed and range as the Peacekeeper**. So the Peacekeeper's kiters (Rifle Legionnaire, Slinger, Grenadier) out-speed and out-range it too, until Metabolism augmentation speeds it up; the Gunner is the Cults' answer. A **crystal-cheap, Recruit-expensive all-rounder** that provides anti-air and grows tankier (Constitution) or faster (Metabolism) with augmentation (factions/cults/units/militant.md > Gameplay uses).
- **Cults infantry speed** (user, 2026-12-15): Recruit, Militant (and the other Cults infantry) share **one speed**, the Peacekeeper's; **only the Gunner is slower**, weighed down by its heavy rifle.
- **The Recruit** (user, 2026-12-15): a worker that grows into a fighter: fully augmented (both at Level 3) **85 MaxHP**, considerably faster, stronger melee; in the late game a **complement to the Militant**. MaxHP 45 **settled**.
- **The Guard** (user, 2026-12-15): **the most well-rounded all-rounder** (barring the Colonists' Sabre Legionnaires: high DPS, very efficient in small engagements), with tactical advantages over Peacekeepers and Militants but **quite expensive**. **Damage per shot: Peacekeeper = Guard > Militant**, with the **Guard firing faster than the Peacekeeper** (user, 2026-12-16; replaces "Peacekeeper > Guard", a little less bursty) and nowhere near as rapid-fire as the Militant; **less microable than the Peacekeeper** (less Reload, more Cooldown). Its cost or build time must stop Guards or Grenadiers being spammed to win early (e.g. from a forward Tunnel) (factions/syndicate/units/guard.md > Gameplay uses).
- **The Agent** (user, 2026-12-15): a **cyborg, exoskeleton-assisted worker**, **reasonably tough**, with a **very microable pistol** (most of its cycle in Reload); **as fast as the Grenadier** (factions/syndicate/units/agent.md > Gameplay uses).
- **The Gunner** (user, 2026-12-15): **range as high or higher than any infantry faster than it** (every infantry but the Rocketman), so no faster infantry can kite it; the Rocketman out-ranges it, and so does the Slinger (Missile), which hits air only. Against the **Militant**: harder-hitting and slower-firing (for armoured targets), slower, more expensive, longer Aim, no anti-air, and it can miss. Its **effective DPS is lower than on paper** (overkill; during its long Aim its targets regularly die, or move out of range, and it re-aims), while the Militant opens fire more readily (factions/cults/units/gunner.md).
- **Projectile speed**: the **Rocketman's missile is among the slowest projectiles**; **grenades** (the Grenadier's, the Guard's Sonic grenade) are about as slow, maybe slower. The Grenadier makes up for it by moving faster.
- **Attack feel** (user, 2026-12-15; phases: long Aim worst, long Cooldown middle, long Reload most control-friendly: systems/combat.md > AttackPhase): **clunkiness Gunner > Legionnaire (Rifle) > Guard > Peacekeeper** (the Peacekeeper and the Agent are the microable ones, most of the cycle in Reload). The **Militant** isn't clunky, but attacks so fast there's little to squeeze out of it with micro. **Burst per shot: Legionnaire (Rifle) > Guard; Peacekeeper = Guard > Militant** (Peacekeeper = Guard: user, 2026-12-16; was Peacekeeper > Guard). **Overall DPS: Guard > Legionnaire (Rifle)**; the **Legionnaire (Sabre)** has **high** overall DPS. **DPS, Peacekeeper vs Militant** (user, 2026-12-16): the **Peacekeeper's DPS is 1.25 times the Militant's** (1.75, then 1.5, were considered and dropped the same day: with the settled 8 vs 4 per shot they left the Militant firing barely faster than the Peacekeeper). With 8 vs 4 per shot, the **Militant fires 1.6 times as often as the Peacekeeper** (designer arithmetic), so the Guard and the Sabre, which fire faster than the Peacekeeper, fit between the two. **Anchor** (user, 2026-12-16): the **Peacekeeper's whole attack cycle is 1 s** (8 damage per second). So the **Militant's cycle is 0.625 s** (6.4 per second), the **Slinger (Missile)'s about 1 s** (15 per second), and the **Guard's and Sabre's cycles fall between 0.625 and 1 s** (Guard shorter than the Sabre): **Guard 0.75 s** (about 10.7 per second), **Legionnaire (Sabre) 0.875 s** (about 13.7 per second) (user, 2026-12-16). So the **Legionnaire (Rifle)**'s cycle must be **longer than 0.9375 s** for its DPS to stay below the Guard's: it is **1.25 s** (user, 2026-12-16; the Slinger (Rifle)'s too, the same gun), **8 damage per second**, the same as the Peacekeeper's. **Gunner 1.5 s** (user, 2026-12-16; first 1.625 s the same day): about **9.3 per second** on paper (8.7 against armour 1), above the Militant's 6.4 (4.8 against armour 1); lower in practice (overkill, re-aiming). **Agent 0.875 s** (user, 2026-12-16): about **5.7 per second** (4.6 against armour 1). **Rocketman 2.5 s** (user, 2026-12-16): per target caught, about **7.1 per second** to light infantry, **16.4** to heavy, **40** to anything covering the blast. **Grenadier 1.5 s** (user, 2026-12-16): per target caught, about **4.0 per second** to light infantry, **9.1** to heavy, **50** to anything covering the blast, so it out-damages the Rocketman against buildings (fitting its raider role) while hitting each unit far less. **Recruit 0.75 s** (user, 2026-12-16, as a starting point): about **4 per second** unaugmented; fully augmented (7 per hit, +60% attack speed) about **14.9 per second**.
- **Phase splits** (user, 2026-12-16; systems/combat.md > AttackPhase). **Firing**: **0.0625 s** (1/16 s, the minimum) **for ranged weapons**; **0.094 s** (3/32 s) for the **Slinger (Missile), Grenadier and Rocketman** (user, 2026-12-16). The melee Sabre and Recruit keep the even split below.
  - **Rocketman** (2.5 s): **moderate Aim**, **short Cooldown**, **longer Reload**.
  - **Legionnaire (Sabre)** (0.875 s): **half Cooldown**; the rest split evenly (designer reading: between Aim, Firing and Reload, about 0.146 s each).
  - **Recruit** (0.75 s): **half Cooldown** (0.375 s); the rest split evenly (designer reading: Aim, Firing and Reload 0.125 s each).
  - **Grenadier** (1.5 s): **half Reload** (0.75 s), the rest **mostly Cooldown** (Aim and Firing short).
  - **Gunner** (1.5 s): **Firing 0.0625 s**, the minimum (user, 2026-12-16), so walking unaugmented Peacekeepers, Militants and Recruits can't dodge it (they need 0.094 s to move their radius off the locked point); only light Cults infantry at +4 net Metabolism or more can. Aim relatively long; the rest still to set. **Attack rate** (user, 2026-12-16): **Guard > Legionnaire (Sabre) > Peacekeeper** (the Sabre's swings are not too slow: a little faster than the Peacekeeper, a little slower than the Guard). With 12 per hit against the Guard's 8, this gives the Sabre the higher DPS (designer reading of the arithmetic).
  - **All batch-1 splits** (user, 2026-12-16: the designer's proposal following the descriptions above, Rocketman's Aim halved by the user; seconds, all multiples of 1/32 s):

    | Unit (cycle) | Aim | Firing | Cooldown | Reload |
    |---|---|---|---|---|
    | Militant (0.625) | 0.125 | 0.0625 | 0.125 | 0.3125 |
    | Guard (0.75) | 0.094 | 0.0625 | 0.219 | 0.375 |
    | Recruit (0.75) | 0.125 | 0.125 | 0.375 | 0.125 |
    | Legionnaire (Sabre) (0.875) | 0.156 | 0.125 | 0.4375 | 0.156 |
    | Agent (0.875) | 0.094 | 0.0625 | 0.0625 | 0.656 |
    | Peacekeeper (1) | 0.125 | 0.0625 | 0.125 | 0.6875 |
    | Slinger (Missile) (1) | 0.094 | 0.094 | 0.125 | 0.6875 |
    | Psion (1; melee; user, 2026-12-16: more Reload than Cooldown, compared with the Sabre) | 0.156 | 0.125 | 0.3125 | 0.406 |
    | Rifle, Legionnaire and Slinger (1.25) | 0.3125 | 0.0625 | 0.4375 | 0.4375 |
    | Gunner (1.5) | 0.5625 | 0.0625 | 0.4375 | 0.4375 |
    | Grenadier (1.5) | 0.125 | 0.094 | 0.531 | 0.75 |
    | Rocketman (2.5) | 0.25 | 0.094 | 0.25 | 1.906 |
- **Projectile speeds** (user, 2026-12-16; dodgeable shots): **Rocketman missile 832 su/s**, **Grenadier grenade 512 su/s**. At max range they land after about 0.54 s and 0.625 s (plus Firing). Reference: a watching player can react and walk a light infantry unit clear of the blast at max range; StarCraft II's dodgeable Fungal Growth projectile, scaled to our units, gives about 600–770 su/s. The Slinger (Missile)'s missiles home in (HeadDisjointed), so their speed only delays the hit. **Other projectiles** are still placeholders in su per frame at 16 fps; the ordering "among the slowest" for these two is to be checked when they are converted.
- **Area damage, Rocketman vs Grenadier** (user, 2026-12-15): **damage per shot Rocketman > Grenadier**; **blast area Grenadier > Rocketman**. So the Grenadier, though fast and long-ranged enough to kite much infantry, is not very effective against infantry unless they are grouped up.
- **Damage per shot** (user, 2026-12-16; single-target weapons, before upgrades and armour; **settled**, user, 2026-12-16): **Gunner 14 > Legionnaire (Sabre) 12 > Legionnaire (Rifle) = Slinger (Rifle) 10 > Peacekeeper = Guard 8 > Agent 5 > Militant 4 > Recruit 3** (the Recruit unaugmented; the Sabre's 12 added by the user the same day, **not yet settled**). The **Guard** was first given 7, then raised the same day to the **Peacekeeper's 8**, with the Guard **firing faster** (user, 2026-12-16). Area weapons: Area damage per shot, below. The **Slinger (Missile)** (user, 2026-12-16): **3 missiles per salvo**, a salvo **about as often as the Peacekeeper fires**, DPS **about 2.5 times the Militant's**; which would make a missile about 5.3 (10/3 × 1.6, from the Peacekeeper's DPS being 1.25 times the Militant's); the user set **5 per missile** (15 per salvo, about 2.3 times the Militant's DPS; factions/colonists/units/slinger_missile.md). Against **armour 1** (Peacekeeper, Guard) each hit loses 1, a quarter of the Militant's and a third of the Recruit's (systems/combat.md > DamageModifierOrder). Attack rates (and so DPS) are still to be set to fit the Attack feel orderings.
- **Area damage per shot** (user, 2026-12-16): an area weapon is set by **what one light infantry unit fully inside the blast takes**, to compare with the single-target values; the blast's total Damage follows from that and the radius (a unit's share = Damage × its area / the blast's area: systems/combat.md > AoEDamage). A **heavy infantry** unit covers about **2.3 times** a light one's area, so it takes about 2.3 times the share; anything covering the whole blast takes the whole Damage.
  - **Rocketman**: **AoERadius 32 su, Damage 100 total** (first set at 20 to light infantry, about 112 total, then scaled down to 100 by the user): about **18 to light infantry**, about **41 to heavy infantry**, **100** to a target covering the blast. Hits to kill, unupgraded: Militant, Recruit, Gunner 3; Rocketman 4; Peacekeeper 5; Legionnaire, Slinger, Agent, Grenadier 3; Guard 3 (just).
  - **Grenadier** (user, 2026-12-16): **AoERadius 48 su, Damage 75 total**: about **6 to light infantry**, about **14 to heavy infantry**, **75** to a target covering the blast (less than the Rocketman's 100, so it also hits buildings less per shot). Hits to kill, unupgraded: Militant, Recruit, Gunner 8; Rocketman 10; Peacekeeper 16; Legionnaire, Slinger 7 (before Shield regeneration); Agent, Grenadier 8; Guard 10. Its strength is the area: the 48 su circle covers 2.25 times the Rocketman's.
- **The Grenadier** (user, 2026-12-15): a **raider**, the offensive version of the Guard: harasses and damages buildings; the EMP Grenade is its escape from chasing vehicles; the fastest infantry, tied with the Agent (factions/syndicate/units/grenadier.md > Gameplay uses).
- **Toughness** (user, 2026-12-16; HP and armour per unit, not per cost):
  - **Softest: Recruit, Militant, Gunner**: **MaxHP 45, armour 0** (**settled**).
  - **Rocketman**: **MaxHP 55** (settled; from a range of 50–55, 60 at most); **armour 0**. Frailer than the Peacekeeper (2026-12-15).
  - **Peacekeeper, Guard**: **armour 1**.
  - **Agent ≈ Grenadier** (very similar): **armour 0**, **more HP than the Peacekeeper**.
  - **Guard**: **more HP than the Agent and Grenadier**.
  - **Colonists**: Shields add an ambiguous amount of toughness (they regenerate continuously, but armour doesn't reduce damage to them: systems/combat.md > Shields), so **no Colonists object should just be given a lot of Shields** (user, 2026-12-16: for all of the Colonists; systems/combat.md > Shields).
  - **Values** (**settled**, user, 2026-12-16, in the README's sense: real values to playtest): **Peacekeeper 75 HP**; **Agent and Grenadier 100**; **Guard 120**; **Legionnaire and Slinger 80 HP + 15 Shields** (both forms, armour 0). Chain by HP: Guard 120 > Agent = Grenadier 100 > Legionnaire = Slinger 80 (+15 Shields) > Peacekeeper 75 (armour 1) > Rocketman 55 > Recruit = Militant = Gunner 45.
  - **Psion** (user, 2026-12-16; outside batch 1): **90 HP** (the Legionnaire's 80 + 10) **+ 25 Shields** (was 50 + 50, designer placeholders).

Considerations the user wants kept in mind (not rules):
- **Early engagements must be balanced** ("if they're not there won't be late game"). Later, large armies favour **small units**: they pack more tightly without blocking each other's fire, so more of them fire at once.
- **Costs aren't comparable across factions** (a Cults unit uses up a Recruit; GDO production is gated by building times, etc.), so balance is judged by **unit-against-unit interactions**.
- **Faster and longer-ranged is a hard counter** (it can kite), unless the slower unit has a way to close: the faster unit's long Aim or Cooldown, a hard-to-hit projectile, or another mechanic.
- **Colonists Shields** (continuous regeneration) give them a big advantage in **small** fights. Fine and expected. Together with their **fast infantry**, this is why the Colonists should **not** have a **dedicated back-line infantry for ground-against-ground fights** (user, 2026-12-16): their ranged ground options (the Legionnaire's and Slinger's rifle) stay the weaker, clunky ones.

## Light vehicle relationships
(user, 2026-12-22) The numbers pass for the four **light vehicles**, the **Seeker** (Cults), **Raptor** (GDO), **Assault Bike** (Syndicate) and **Lancer** (Colonists), is done like the infantry's: **orderings first**, then numbers. Standing points from their docs: the Bike is the **fastest wheeled vehicle**, with a wide turning radius; the Seeker is **neither the fastest nor the longest-ranged**; the Raptor is **very fast**; the Lancer is a **fast** light vehicle built to meet the other three head on.
- **Speed**:
  - **Every light vehicle is faster than the fastest infantry** (user, 2026-12-22): above **192 su/s** (the Grenadier's and the Agent's).
  - **Movement orderings** (user, 2026-12-22; ">" more, ">>" much more, ">>>" far more; the Lancer is a HoverVehicle, so it has no reverse and no turning radius):
    - **Max forward speed**: Assault Bike >> Lancer > Raptor = Seeker.
    - **Forward acceleration** (effective): Assault Bike >> Raptor > Seeker >> Lancer.
    - **Max reverse speed**: Seeker > Raptor >> Assault Bike (Lancer: n/a).
    - **Reverse acceleration** (effective): Assault Bike >> Raptor > Seeker (Lancer: n/a).
    - **Braking** (effective): Assault Bike >> Raptor > Seeker >>> Lancer (**floaty**).
    - **Turning radius** (larger = wider turns): Assault Bike >> Raptor > Seeker (Lancer: n/a).
  - Readings (designer): the **Bike** is the quickest in everything forward (speed, getting up to speed, stopping) but turns widest and reverses slowest, though it gets to its low reverse speed quickly; the **Seeker** reverses fastest and turns tightest; the **Lancer** is fast once going but slow to get going and very slow to stop (it drifts).
  - **Movement numbers** (user, 2026-12-22: the designer's proposal, sped up about 20% "in both directions" at the user's request, reverse raised by the user so things "shouldn't be that much slower going in reverse"):

    | | Assault Bike | Raptor | Seeker |
    |---|---|---|---|
    | Top speed | 384 su/s | 288 su/s | 288 su/s |
    | To top speed | 0.4 s | 0.8 s | 1.0 s |
    | Stop from top speed | 0.2 s | 0.4 s | 0.6 s |
    | Top reverse speed | 160 su/s | 224 su/s | 256 su/s |
    | To reverse top | 0.0625 s | 0.4 s | about 0.67 s |

    **Lancer**: top speed **320 su/s**, **2 s to reach it** (user; 95% of it); ForwardAcceleration **448**, OmniDirectionalAcceleration **32 su/s²** (user), DragRatio **1.5 per second**; hull TurnRate **240° per second** (user); about **21 su/s** sideways or backwards; **on Stop and Hold Position it brakes with omnidirectional thrust and drag only, never turning round to use forward thrust** (user, 2026-12-22); so it stops from top speed in about 1.85 s; on other orders its pathing picks the optimal path, which may turn it round (factions/colonists/units/lancer.md > Braking on Stop and Hold Position, Controls per frame). **Turning radii** (MinimumTurnRadius; user, 2026-12-22, "for now"): **Bike 160**, **Raptor 112**, **Seeker 72 su** (was 128, 80, 64).
- **Turret TurnRate** (user, 2026-12-22): **480° per second** for the narrow turrets (Assault Bike 40°, Raptor 60°, Lancer 30° arcs); **240° per second** for the Seeker's full-circle turret.
- **Sight** (user, 2026-12-22): **Assault Bike 8**, **Seeker 8**, **Raptor 7**, **Lancer 6** grid units.
- **Attack upgrades per level** (user, 2026-12-22): Raptor **+4**, Assault Bike **+12** area, Seeker **+1**, Lancer **+1** per hit (it starts the ramp higher).
- **Toughness** (user, 2026-12-22; revised 2026-12-23): MaxHP **Raptor 125** > **Seeker 100** > **Assault Bike 85**; **Lancer 80 HP + 20 Shields** (back down from 85, user, 2026-12-22). PointArmor **Assault Bike 0** (user, 2026-12-22) and **Seeker 0** (user, 2026-12-23), **Lancer 0** and **Raptor 0** (user, 2026-12-25; were 1), so **no light vehicle has armour** (was Raptor 130, Seeker 115 with PointArmor 1: the Seeker was "too strong" against two Gunners, user, 2026-12-23; its cost rose to 100 Space Crystals with it); FullArmor follows the area rule (systems/units.md > FullArmor).
- **Damage** (user, 2026-12-22): **Seeker 5 per bullet** (can't miss), one every **0.5 s** (the Militant's phases with Reload 6/32 s; 10 per second); **Raptor: homing area damage, 30 over a 24 su radius**, one missile every **1.75 s** (Aim 0.375, Firing 0.125, Cooldown 0.25, Reload 1.0); **Assault Bike: non-homing area damage, 80 over its 48 su blast every 2 s, with a quite short Aim** (the mortar); **Lancer: ramps per uninterrupted hit, 1, 2, 3, …, no cap, one hit every 0.75 s**.
- **Range** (user, 2026-12-22; grid units, on the infantry ladder, systems/units.md > Infantry relationships > Base range and speed tiers > Ranges): **Assault Bike 6** (as the Slinger (Missile); still longer than the Grenadier's 5) > **Raptor 5** (as the Grenadier and Gunner) > **Seeker 4** (as the Guard and the Rifle forms) > **Lancer 2** (as the Agent; it must close in).

## Non-treaded vehicle relationships
(user, 2026-12-23) The numbers pass for the remaining **non-treaded** ground vehicles, the **Twister** (GDO), **Prayer-mobile** (Cults), **Shadebringer** (Syndicate) and **Warden** (Colonists), done **one unit at a time** (Shadebringer first), against the light vehicles' values (Light vehicle relationships).
- **Shadebringer** movement (factions/syndicate/units/shadebringer.md > Placeholder stats): top speed **240 su/s**, halfway between the fastest infantry (192) and the slowest light vehicles (288); top speed in 0.8 s; stops in 0.5 s; reverse 160 su/s in 0.5 s; turning radius **128 su**, a little larger than the Raptor's.
- **Shadebringer** size and toughness (user, 2026-12-23): **104 × 60 su**, longer than the Raptor (96), as wide as the Seeker and Lancer; **MaxHP 150**, **PointArmor 1** (FullArmor about 10.9 by the area rule): tougher than the light vehicles (Raptor 125).
- **Shadebringer** sight **6** grid units (kept), Tunnel Space **2** (kept); **sludge and smoke trails both 1 grid unit wide** (user, 2026-12-23).
- **Shadebringer** cost **175 Space Crystals, 20 s** (user, 2026-12-23): as dear as the Raptor and Lancer, built more slowly than any light vehicle.
- **Twister** movement (user, 2026-12-23; factions/gdo/units/twister.md > Placeholder stats): top speed **240 su/s** and turning radius **128 su**, as the Shadebringer; top speed in **1.0 s** (slower than the Shadebringer's 0.8 s); stops in 0.5 s; reverse **192 su/s** (a bit faster than the Shadebringer's 160) in 0.5 s.
- **Twister** role and gun (user, 2026-12-23): GDO's anti-air against **fast aircraft** (the Raptor's narrow arc and long Aim make it weak there); mines may be its primary job in practice. Gun: **12 per shot every 0.625 s** (19.2 per second), relatively high calibre, barrels firing in turn (look only); Aim 0.125, Firing 0.0625, Cooldown and Reload 0.21875 s each; range **6**; turret **240° per second** (as the Seeker's).
- **Twister** size and toughness (user, 2026-12-23): **104 × 60 su** (as the Shadebringer), **MaxHP 175**, **PointArmor 1** (FullArmor about 10.9): the toughest of the non-treaded and light vehicles so far.
- **Twister** sight **6** (kept; 8 with Improved Communications), range **6** at the start (8 with Reinforced Barrels); Barrel Weapons **+1 per shot** per level (user, 2026-12-23; briefly +2); Vehicle Plating +1.
- **Twister** cost **150 Space Crystals + 1 Supply, 15 s**, Unit Control **3** (user, 2026-12-23).
- **Prayer-mobile** movement (user, 2026-12-23): top speed **240 su/s** (as the Shadebringer and Twister) in 1 s; stops in 0.5 s; reverse **210 su/s** in 1 s; turning radius **112 su** (the Raptor's).
- **Prayer-mobile** size and toughness (user, 2026-12-23): **88 × 52 su**, **MaxHP 90**, **PointArmor 0**: the frailest of these vehicles, above only the Assault Bike (85) and the Lancer (80 + 20 Shields).
- **Prayer-mobile** sight **6**; cost **125 Space Crystals + 2 Recruits, 5 s** (as the Seeker's build time) (user, 2026-12-23).
- **Warden** (user, 2026-12-23): ranged fire support with a minimum range, needing close-range support; top speed **160 su/s** (the asymptote; the slowest vehicle set so far, under the Legionnaires' 176); hull **90° per second**, turret **180° per second**; **MaxHP 115 + 20 Shields** (the Lancer's shields), **PointArmor 0**; a **trapezoid 112 su long, 68 su wide at the front and 84 at the back** (2026-12-24; was 112 × 80), too wide for one-tile gaps.
- **Warden** torpedo (user, 2026-12-23): **100 over 48 su every 1.5 s** (Aim 0.25, Firing 0.125, Cooldown and Reload 0.5625), **728 su/s**, MinRange **2**; sight **7**; cost **175 Space Crystals + 50 Alloys, 20 s**, Beacon Capacity 3.

## Treaded vehicle relationships
(user, 2026-12-24) The numbers pass for the **treaded** vehicles (SpeedTurnRadiusMovement: TrackedVehicles, and the DrillUnit Subterranean Transport above ground): **Artillery Rig**, **Prospector** (GDO); **Bastion**, **Hand of Heaven** (Cults); **Laser Battery**, **Subterranean Transport** (Syndicate); **Demolisher**, **Shield Battery** (Colonists). Speeds **vary by role, mostly** (user).
- **Top speed ordering** (user, 2026-12-24; slowest first, "=" the same tier): **Artillery Rig = Bastion** ("definitely the slowest") < **Demolisher = Prospector** < **Laser Battery = Shield Battery** < **Subterranean Transport** < **Hand of Heaven**.
- **Top speeds, revised** (user, 2026-12-24): **160 su/s minimum**: **Artillery Rig, Bastion, Demolisher, Prospector, Laser Battery, Shield Battery 160**; **Subterranean Transport** (above ground) and **Hand of Heaven 192**. Why: tracked vehicles brake for corners and turn slowly, so they **average well below their top speed** on a winding route and would fall behind units with the same number. **Their effective speeds are to be told apart by a turning formula** (how fast each can turn, from its size and treads), not by top speed (user). The ordering above is kept as the intended order of **effective** speed (designer reading). (First set the same day as steps of 16: Rig, Bastion 128; Demolisher, Prospector 144; Laser Battery, Shield Battery 160; Transport 176; Hand of Heaven 192. Were 56–80 su/s at 16 fps values.)
- **Turning law F adopted** (user, 2026-12-24; SpeedTurnRadiusMovement > The turning law): spin from length and the length-to-track-width ratio, k 3, Limit 3; no turning at full speed (user: kept). Each vehicle's **tread width** sets its TrackWidth.

## LightInfantry
Ground infantry unit. Small, responsive, and able to traverse rugged terrain. Receives a damage reduction bonus on rugged terrain. Can be crushed by Tracked Vehicles and Mechs.

### Domain - Ground
### CanHaveTurret - false
### DirectionalArmor - false
### RuggedTerrain - true
### Crushable - true
### CanTurnInPlace - true
### CanReverse - false
### MovementModel - StrideMovement
### RuggedTerrainDefenseBonus - number

**Which tile counts** (user, 2026-11-23): a unit is "on Rugged terrain" when the tile under its **centre** is Rugged. This applies to the RuggedTerrainDefenseBonus and to the HoverVehicle's double drag. (Passability is different: a unit that can't enter Rugged terrain may not overlap a Rugged tile at all.)

## HeavyInfantry
Ground infantry unit. Sturdier than Light Infantry and cannot be crushed. Traverses rugged terrain but does not receive a defensive bonus there.

### Domain - Ground
### CanHaveTurret - false
### DirectionalArmor - false
### RuggedTerrain - true
### Crushable - false
### CanTurnInPlace - true
### CanReverse - false
### MovementModel - StrideMovement

## WheeledVehicle
Ground vehicle that behaves like a simple car. Cannot turn in place, has a fixed turn radius, and can reverse. Has directional armor with frontal damage reduction and rear damage increase. Typically has wide to full turret turn angles.

### Domain - Ground
### CanHaveTurret - true
### DirectionalArmor - true
### RuggedTerrain - false
### Crushable - false
### CanTurnInPlace - false
### CanReverse - true
### MovementModel - FixedTurnRadiusMovement

## TrackedVehicle
Ground vehicle on treads. Can rotate in place by spinning treads in opposite directions. Turn radius widens with speed. Crushes enemy Light Infantry. Has directional armor with frontal damage reduction and rear damage increase. Typically has wide to full turret turn angles.

### Domain - Ground
### CanHaveTurret - true
### DirectionalArmor - true
### RuggedTerrain - false
### Crushable - false
### CanTurnInPlace - true
### CanReverse - true
### MovementModel - SpeedTurnRadiusMovement

## DrillUnit
Underground variant of a tracked vehicle. Operates underground. **While underground it is hidden** from other players unless **revealed by a detector**, and can only be targeted while revealed (user, 2026-11-25; replaces "visible while subterranean"; detection: systems/mechanics/stealth_and_detection.md). **Area (AoE) damage still affects it** underground (user, 2026-11-25, Q0071): see systems/combat.md > AoEDamage. Can travel across all drillable tiles while underground. Cannot fire while underground. Has an above-ground mode in which it is stationary or behaves as tracked. Has directional armor with frontal damage reduction and rear damage increase. Typically has wide to full turret turn angles.

### Domain - Underground
### CanHaveTurret - true
### DirectionalArmor - true
### RuggedTerrain - false
### Crushable - false
### CanTurnInPlace - true
### CanReverse - true, **above ground only** (user, 2026-12-25: the Subterranean Transport, the only DrillUnit, can't reverse while burrowed: factions/syndicate/units/subterranean_transport.md)
### MovementModel - SpeedTurnRadiusMovement

## HoverVehicle
Ground vehicle that hovers above the surface. Accelerates omni-directionally with thrust and uses a combination of drag and opposing thrust to decelerate and change direction. Feels momentum-heavy and slidey. Has directional armor with frontal damage reduction and rear damage increase. Typically has wide to full turret turn angles.

### Domain - Ground
### CanHaveTurret - true
### DirectionalArmor - true
### RuggedTerrain - true, with **double drag**: while over Rugged terrain, the HoverVehicle's DragRatio is doubled (halving its effective MaxSpeed and making it decelerate faster). No defense bonus. (User, 2026-11-23.)
### Crushable - false
### CanTurnInPlace - true
### CanReverse - false
### MovementModel - DragMovement

## Mech
Large ground walker that can traverse rugged terrain. Crushes enemy Light Infantry. Has directional armor with frontal damage reduction and rear damage increase. Typically has very narrow to narrow turret turn angles.

### Domain - Ground
### CanHaveTurret - true
### DirectionalArmor - true
### RuggedTerrain - true
### Crushable - false
### CanTurnInPlace - true
### CanReverse - false
### MovementModel - TurnRateMovement

## HoverCraft
Air unit that can hover in place (hold a stationary position in the air). Relies on high drag to decelerate passively. Can turn in place or while moving. Typically has very narrow to narrow turret turn angles.

### Domain - Air
### CanHaveTurret - true
### DirectionalArmor - false
### RuggedTerrain - false
### Crushable - false
### CanTurnInPlace - true
### CanReverse - false
### MovementModel - DragMovement

## Glider
Air unit that must always maintain movement to stay airborne. Circles at idle speed when not given orders. Cannot turn in place or stop. Turn radius widens at higher speeds due to centripetal acceleration constraints. Typically has very narrow to narrow turret turn angles.

### Domain - Air
### CanHaveTurret - true
### DirectionalArmor - false
### RuggedTerrain - false
### Crushable - false
### CanTurnInPlace - false
### CanReverse - false
### MovementModel - GliderMovement

## TurretAttributes
Physical rotation properties of a unit's turret. Only present on units whose UnitBase has CanHaveTurret = true; a unit of such a base may still have TurretAttributes = None (no turret). The turret is centered on the unit's facing direction, with TurnAngle split equally clockwise and counter-clockwise from center.

**Aiming** (user, 2026-12-25): turret first, then hull; always towards the target's centre, every frame; it may fire whenever any part of the target's footprint is on its line of fire (systems/controls/command_behaviors.md > AttackingObject > Algorithm, step 2). **TurnAngle 0** means a weapon **fixed to the hull** (e.g. the Demolisher's tube): its line of fire is straight ahead and the hull does all the aiming.

### TurnAngle - number (degrees, full arc, max 360)
### TurnRate - number
