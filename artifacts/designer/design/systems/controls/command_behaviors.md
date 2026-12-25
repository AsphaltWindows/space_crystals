# Controls: Command Behaviors

One behavior per command (systems/controls/commands.md).
See also: `systems/controls/behaviors.md`, `systems/controls/command_behaviors.md`, `systems/controls/action_channels.md` (split from `behaviors.md`, 2026-11-27).

## MovingToLocation
Base behavior for moving to a static target location.

### Reads: BaseCommandState.TargetLocation

### BaseBehaviorState contains:
- Plan: sequence of (Locomotion, Orientation) channel state pairs, respecting LocomotionOrientationConstraints[MovementModel]
- CurrentStep: index into the plan
- ExpectedPosition: the unit's expected position at the current step

### Algorithm:
1. Compute path from unit's current position to TargetLocation
2. Translate path into a plan of (Locomotion, Orientation) pairs
3. Store plan in BehaviorState, set CurrentStep = 0, compute ExpectedPosition
4. Each tick:
   - If unit position deviates from ExpectedPosition: recompute plan from step 1
     - **Small vs large deviations** (user, 2026-12-22): for a **small** deviation (e.g. a bump in a crowd), the unit first **steers back onto its original plan** (a short rejoining move, cheaper than a new path); only a **large** derailment **recomputes the whole path** (step 1). A deviation within a small tolerance is ignored. Values (user, 2026-12-22; Q0315, the Director's proposal with the boundary changed):
       - **Deviation** = the unit's distance from its route, measured **square to the leg it is on** (from where the leg began to its next waypoint). Being held back on the line doesn't count.
       - **Each locomotion type has its own pathing algorithm** (user, 2026-12-22; Q0320): walkers (StrideMovement), wheeled vehicles (FixedTurnRadiusMovement), tracked vehicles (SpeedTurnRadiusMovement; the **Subterranean Transport above ground** included: user, 2026-12-24) and DragMovement units (hover vehicles and hover aircraft, one shared algorithm: systems/units.md > DragMovement) each plan in their own way. **Vehicles' paths get extra waypoints through their turns** (user): where a vehicle's planned path turns, waypoints are placed along the turn to guide it through, so its legs follow the arc it drives and its own turning doesn't take it off its route. (Designer reading: spaced closely enough that a vehicle driving its planned turn stays within the tolerance; the spacing is the Director's choice.) The deviation rule above then applies to every unit as written; only movement the unit didn't plan (pushes, slides along walls, stepping aside) takes it off its route.
       - **Tolerance 8 su**: within it, nothing happens.
       - **Two kinds of re-path** (user, 2026-12-22; Q0320): **(1) Rejoin**: the unit tries to **get back onto its original path somewhere further ahead of where it left it**, not back at the point it left; **(2) Full re-path**: if it **wandered too far away**, it computes a whole new path.
       - **Small (rejoin): over 8 su and up to 1 grid unit (64 su)**, with **nothing solid (terrain or a structure) between the unit and the point where it rejoins**: it heads for **a point on its original route further ahead than where it left it** (replaces "heading for its next waypoint") (user, 2026-12-22, "let's try it as proposed"; Q0321, the Director's proposal):
         - **The rejoin point** is the point on its route **2 grid units (128 su) further along** than the point of the route nearest the unit, measured along the route (through its waypoints), and at most the route's end. It takes the unit past a small group it stepped round, merging at a gentle angle (at most about 27° from 1 grid unit off).
         - **Chosen once**, when the unit is found off its route; it heads straight for it (a straight leg like any planned leg), then carries on as planned. Pushed off again on the way, it chooses again the same way.
         - **Nothing solid between** is checked on the **line from the unit's centre** to the rejoin point: terrain or a structure across it means a full re-path (a unit grazing a wall in a crowd keeps its route).
         - **Vehicles plan their way back** (user, 2026-12-23; Q0329; replaces the straight leg and the centre's line for vehicles): the pathing algorithm takes the **vehicle's size** into account, and a vehicle that is off its path **uses its own pathing algorithm to find a path that rejoins the original path** further ahead (aiming at the rejoin point above), with its turns and its body's width, rather than heading straight for the point. If no such path is found close by, it re-paths in full.
         - **Walkers too** (user, 2026-12-23): walkers also **path back onto the original path** with their own pathing algorithm, rather than walking a straight leg checked on the centre's line. So **every unit plans its way back** with its own locomotion's algorithm. (The straight leg and centre's-line check above are superseded for all units; the rejoin point, 2 grid units ahead, still applies.)
         - **"Close by": the way-back test** (user, 2026-12-23; Q0331, option A, the Director's recommendation; the user's trigger idea of 0915, taken out of reserve): a unit that strays **plans its way back**; if that way is **more than 1.5 ×** the length of **(the straight line back to where it left its route + the route from there to the rejoin point)**, **and at least 1 grid unit longer**, it **re-paths in full** instead (1.5 and 1 grid unit are placeholders). This is the "close by" limit above (replaces the Director's 2 × the straight distance to the rejoin point + 1 GU): following the route round its corners measures the expected way better than a straight line that cuts them. The way-back search can stop as soon as no path within the limit is left. Units don't count (every path search plans on terrain and the structures the player knows: systems/units.md > What pathfinding knows). Its detection is local (only when a unit has strayed, only over that stretch), its response a full re-path; a blockade far ahead is met when seen (user: "blockades far away are rarely things you know about until you see them anyways").
         - **Re-routes on discovery** (the Director's build, confirmed with Q0331): when a player's knowledge changes (it sees a structure, or sees a remembered one gone), each of its moving units checks its remaining route against what the player knows, and a unit whose route is now blocked plans again. It reacts only to what the player has seen, so nothing leaks.
 (a walker at its next stride joint, or at once if standing), and drives or walks the rest of its route as planned, with no new path.
       - **Lane shifts are deviations like any other** (user, 2026-12-22; Q0320): a unit that shifts to a clear lane to pass units ahead (systems/units.md > Moving units steer around blockers themselves) has left its route; it **rejoins further ahead** once past them, or **re-paths in full** if the shift took it too far (more than 1 grid unit). (Superseded wording, 2026-12-22: **Small: over 8 su and up to 1 grid unit (64 su)**, with **nothing solid (terrain or a structure) between the unit and its next waypoint**: it rejoins, heading for that waypoint (a walker at its next stride joint, or at once if standing) and walking the rest of its route as planned, with no new path.)
       - **Large: more than 1 grid unit off its route** (user: "if a unit gets 1 grid unit off course then we need to do a full replan"; the Director proposed 2), **or terrain or a structure between it and the point where it would rejoin**: it computes a new path at once, without waiting for the stuck clock (Failure).
   - If current step is complete: advance CurrentStep, update ExpectedPosition
   - Set action channels to the current step's values
5. Final step: Locomotion = Stopping, Orientation = Maintaining
6. When stopped: behavior complete

### GliderMovement exception:
Final step is Locomotion = Moving(idle circle over TargetLocation), Orientation = Turning(circle path). **The behavior completes when the glider first reaches TargetLocation** (user, 2026-11-27; Q0148; replaces "does not complete"): the next queued order then starts; with nothing queued it keeps circling there, as when idle (systems/units.md > GliderMovement).

### Failure:
If the unit repeatedly fails to make progress toward TargetLocation, set Locomotion = Stopping. When stopped, behavior complete.

**"Repeatedly fails to make progress"** (placeholder values, user 2026-11-23, tune later):
- **Stuck** (user, 2026-12-23; Q0326, option D, the designer's proposal; replaces "without getting any closer to its target"): the unit has gone **1.5 s (48 frames at 32 fps)** **without advancing along its plan**. **Progress is measured against the plan, not straight-line distance to the target**: a unit is making progress while it moves along its planned route or completes its planned steps (e.g. a planned turn), even when that takes it away from its target for a while (a detour round a long building; a vehicle creeping round against a wall). Stuck means falling behind where the plan expected it to be.
  - **The planner plans the creeping turn itself** (user, 2026-12-23): a vehicle starting pressed against terrain or a structure gets the slow turn along it **in its plan** (its own locomotion's pathing algorithm, with the extra waypoints through turns), rather than meeting it as an unplanned reaction; so following that turn is progress. That turn is a turn freed by the blocked turn's push, which may move the vehicle sideways, forwards or **backwards** off the obstacle (systems/units.md > UnitCollision > Collision Response (Un-sticking); Q0342): a vehicle starting nose-flat against a wall creeps round to face away by itself.
- **Re-route attempts**: a stuck unit looks for another route, at most **3 times**, waiting **0.5 s, 1 s and 2 s** before each attempt.
- **Give up**: if it is still stuck after the third attempt, the behavior fails as above (about 7 s worst case).

This definition applies wherever a behavior says "repeatedly fails to make progress" (MovingToObject, AttackingObject, etc.).

### Unreachable target location:
If TargetLocation can't be reached (impassable terrain such as water or a cliff, inside a structure, or an area cut off from the unit), the unit moves to the **reachable point nearest to TargetLocation** and the behavior completes there (user, 2026-11-23). The order is never refused for being unreachable.

### Occupied target location:
If the unit is stuck **within 3 grid units** of TargetLocation and what blocks it are units that aren't moving (e.g. a crowd standing at the destination, units on Hold Position, a group that already converged there), it counts as **arrived**: it stops and the behavior completes normally, without re-route attempts (user, 2026-11-23; radius raised from 2 to **3 grid units** by the user, 2026-11-24, after crowd tests in which large units stuck just beyond 2 gave up; placeholder).

## MovingToObject
Base behavior for moving to a mobile or static object instance. Similar to MovingToLocation but the target position may change over time, requiring smarter replanning.

### Reads: BaseCommandState.TargetObject

### BaseBehaviorState contains:
- Plan: sequence of (Locomotion, Orientation) channel state pairs
- CurrentStep: index into the plan
- ExpectedPosition: the unit's expected position at the current step
- Additional intermediate state for optimizing recomputation when TargetObject moves (to be defined)

### Algorithm:
Same as MovingToLocation, except:
- Target position is derived from TargetObject's current location
- Recomputation is also triggered when TargetObject has moved sufficiently from its position at plan computation time
- Optimization of recomputation frequency is stubbed out for future refinement

### Proximity:
"Within proximity" = a gap of at most **8 space units** between the unit's Silhouette and the TargetObject's shape, measured edge to edge (User, 2026-11-23). **Exception: the Recruit, 4 su** for every order and its attack (user, 2026-12-16; Q0294), **except Enter**, which stays at 8 su (user, 2026-12-16; Q0296: entering isn't affected by the lack of a tool): factions/cults/units/recruit.md > Gathering > Reach. **Kept edge to edge** when weapon Range moved to centre-to-edge (user, 2026-12-15, option b: exact from every side for vehicles; for round units, i.e. infantry, it equals radius + 8 su from the centre): systems/combat.md > Range Measurement.

### Completion:
- **Static TargetObject** (structure, resource, Supply Delivery Station): behavior complete when the unit is within proximity of the TargetObject.
- **Unit TargetObject: Follow** (user, 2026-11-23). The behavior does **not** complete on reaching the target. While within proximity, the unit stops and waits. When the target moves out of proximity, the unit follows again. Following continues until the player gives a new order, or the target dies, leaves the map (e.g. enters a transport, a building or the Tunnel Network) or **goes out of the owner's vision** (user, 2026-11-25; Q0051, same as AttackingObject > Target lost from vision); then the behavior completes, and the unit stops where it is (or goes on to its next queued order).
- **Blocked near the target**: if the unit is stuck within **3 grid units** (same radius as MovingToLocation; 2026-11-24) of its TargetObject, **measured from the unit's centre to the target's edge**, as Range is (user, 2026-12-15; Q0282; edge to edge until then: systems/combat.md > Range Measurement), blocked by units that aren't moving, that counts as having reached it, like MovingToLocation > Occupied target location. For a static target the behavior completes. For a followed unit the unit waits there (no re-route attempts) and keeps following. (User, 2026-11-23.)

### Failure:
Same as MovingToLocation.

## AttackingObject
Base behavior for attacking a destructible object instance. The unit moves toward the target and engages when the target becomes attackable.

### Reads: BaseCommandState.TargetObject

### BaseBehaviorState contains:
- MovingToObject sub-behavior state (for approach)
- AttackPhaseState: current phase of the attack sequence when engaged

### Algorithm:
1. Begin MovingToObject toward TargetObject
2. Each tick: check if TargetObject is within Range, beyond MinRange, and within turret arc (turret units) or unit facing (infantry). **Within the arc** (user, 2026-12-15; Q0273): **any part of the target's shape** (a unit's Silhouette, a building's footprint) inside the arc counts, not only its centre, as Range is measured to the target's edge (systems/combat.md > Range Measurement).
   - **Aiming: turret first, then hull; always at the centre** (user, 2026-12-25; the rule for **every unit**):
     - **Turret first, then hull**: a unit aims with its **turret** where the turret's arc allows; when the target is beyond the arc, it turns its **hull** to bring it within reach. Units with no turret, or a **0° turret** (a weapon fixed to the hull, e.g. the Demolisher's tube), always aim with the hull.
     - **Always towards the target's centre, every frame**: while it attacks, the turret (or the hull) keeps turning towards the target's **centre** every frame, at its own turn speed, so drift is corrected as it happens, not only at each Aim phase.
     - **It may fire whenever its line of fire meets the target's footprint within Range** (and beyond MinRange): the straight line along its current aim (the turret's direction, or the hull's facing for a 0° or no turret), measured to where it first meets the footprint (user, 2026-12-25: systems/combat.md > Range Measurement, Firing: range along the line of fire). The approach aims for positions where the line to the target's **centre** does. Hitting part of the footprint only gives **permission to fire**; the aim keeps homing on the centre. For a **0° turret**, "within the arc" (above) means its line straight ahead crosses the target's shape.
     - **Hull aiming is for attacking only** (designer reading, confirmed by the user): a unit on a plain Move keeps its hull on its path, and only its turret fires at what comes within reach (TurretAutonomousScanning).
     - **What a shot hits is unchanged** (designer reading, confirmed by the user): beams hit the target; projectiles go to where the target was (systems/combat.md > AttackType). The rule only decides when a unit may fire.
3. When targetable:
   - Locomotion = Stopping, Orientation = Maintaining (or Turning toward target for infantry)
   - Begin attack sequence on BaseAttackChannel (infantry) or set TurretCommandState.LockedTarget = TargetObject (turret units)
4. If target moves out of range or arc: resume MovingToObject toward TargetObject.
   - **Approach to a firing position** (user, 2026-12-15; Q0273; replaces "units that aim with their hull", Q0179): a unit whose **turret arc is less than full** (TurnAngle under 360°: e.g. the Lancer, the Laser Battery while mobile, the Demolisher, the Hand of Heaven), **except gliders** (they can't stop at a firing position; they fly their strafing runs: GliderMovement exception, below; Q0285), **plans its way to a firing position**: the **fastest way** to a position **and heading** from which the target is in Range, beyond MinRange and **inside its arc** (step 2). Its end orientation is part of the path calculation, not a correction at the end.
     - **It needn't face the target squarely** (user): inside the arc is enough, so attacking a building it doesn't have to turn to face it fully; it turns only as much as the way it takes requires.
     - **Turning in place is part of the same calculation** (user): for a unit that can turn in place, if turning on the spot reaches a firing position faster than driving round, it turns in place (e.g. a target in Range beside it: it turns until the target is inside its arc).
     - **Moving targets** (user): the same, together with Pursuit braking (below) while the target is in Range and arc.
     - Full-arc turrets (360°) and infantry need none of this: in Range is enough (infantry turn to face as before).
     - How the path and the heading are computed is the Director's call (user: "a pathing algorithm problem"); the requirement is the fastest way to a firing position, end heading included.
   - **Pursuit braking** (user, 2026-12-15; Q0266, option A with a margin): for **units with a turret** (they fire on the move: systems/controls/commands.md), **except gliders** (GliderMovement exception, below), step 3's stop is replaced by a per-frame check while the target is in Range: the unit **brakes this frame only if, after braking, the target would still be within Range minus a margin** next frame (the target assumed to keep its current velocity for that frame); **otherwise it keeps driving toward the target at full thrust**, its turret firing whenever the target is in Range and arc. The check repeats every frame, braking included, so a frame of braking is undone by the next frame's thrust when needed.
     - **Why** (user): today's stop makes a vehicle brake all the way to a standstill while a fleeing target drives away, then restart from rest: a lurching stop-start chase with the turret silent much of the time. With this rule a chaser **follows a fleeing target without stopping**; against a target that stops, it stops as before (coasting in a little inside Range; its stop starts one look-ahead step early: Approach look-ahead, below). Its speed may flicker slightly as it alternates braking and thrust; the user preferred this to an explicit speed-matching goal (Q0266 option C, not chosen) and to a full-stop look-ahead (option B: it stops at the edge, so the stop-start remains).
     - **Stop-start accepted when it starts well inside Range** (user, 2026-12-23; Q0334 option A): well inside Range the check allows braking frame after frame, so a chaser can **brake to a standstill** and then, restarting from rest, let a fleeing target slip out of Range during its reload, which cuts the next aim (e.g. a Raptor from rest chasing a fleeing Peacekeeper launches every 2.5 s, not every 1.75 s). Accepted as is; neither a speed floor (never braking below the target's speed away) nor a catch-up margin was taken.
     - **Margin**: **the distance the unit covers in 1/16 s at its top speed** (user, 2026-12-23; Q0334: written in seconds, matching the code; e.g. 18 su for a Raptor or Seeker at 288 su/s; was "one frame of the unit's top speed", written at 16 fps), so a target's sudden spurt doesn't take it out of Range.
     - **Every limited-arc turret unit too, the Hand of Heaven included** (user, 2026-12-15; Q0273): no exception for a long aim. With the one-frame look-ahead a fleeing target may leave Range before a long Aim ends, so such a unit may rarely fire at a fleeing target; the user accepts this.
     - **Unchanged**: infantry (they stop instantly), MinRange handling, a target faster than the chaser (it never comes into Range), and vehicles don't reverse to keep a target.
   - **Approach look-ahead** (user, 2026-12-25; after Q0346: the chase look-ahead used "to help slightly, but no more than that"): a **vehicle** closing on a target that is **not moving away from it** (standing still, or coming closer) **starts its stop one look-ahead step early**: it brakes from the frame in which, at current velocities (the target assumed to keep its velocity, as in Pursuit braking), the target **will be in Range within the next 1/16 s** (the Margin's look-ahead time), and keeps braking to a stop (step 3). From top speed it so stops **about one Margin less deep** inside Range (designer arithmetic: the Demolisher from 160 su/s stops about **30 su** inside its Range, instead of about 50 with braking starting a Margin inside Range).
     - **Only a slight help, not a planned stop** (user): it is **not** a stop at the edge of Range (Q0346 option A, not taken); positioning a unit to out-range a target stays the **player's** responsibility (factions/colonists/units/demolisher.md > Range constraint).
     - **A target moving away** keeps Pursuit braking as written, its Margin included; if the target starts moving away during the stop, Pursuit braking takes over (designer reading: the look-ahead shortens the stop, not the chase).
     - **Not**: infantry (they stop instantly, in Range as before) and gliders (they don't stop: GliderMovement exception).
5. If target is destroyed: behavior complete
6. **Target lost from vision** (user, 2026-11-25; Q0051, replaces the 2026-11-23 walk to the last seen position): if TargetObject is no longer visible to the unit's owner (it went into the fog of war), the **behavior completes at once**, exactly as when the target is destroyed. The unit **stops where it is** and is idle, or goes on to its next queued order if it has one. It does not walk to the last seen position or track the target through the fog; pursuing into the fog is the player's call. Once idle, normal idle auto-targeting (Idle behavior, with IdleLeashDistance) applies if the enemy is visible again. (The fog delay, core/vision.md > Visible > Fog delay, still keeps a target on tiles that just left sight visible for its 0.5 s.)
   - **Gliders too, through their loops** (user, 2026-11-29; Q0226): no exception for a glider looping round to line up on its target; if the target leaves its owner's vision during the loop, the Attack completes there. The player attacks from farther off or head on, or provides other vision.

### GliderMovement exception:
Gliders cannot stop. Instead of stopping when in range, the Glider performs strafing runs:
1. Fly toward TargetObject
2. When in range and turret arc: fire while passing through
3. Continue past the target until the target's **centre** is out of weapon range (user, 2026-11-26; Q0149: measured from the glider's edge to the target's centre, not as Range is, so the loop is the same size whatever the target's size and a lone glider's sight covers it; firing itself uses normal Range, centre to edge since 2026-12-15; whether this pass distance should also move to the glider's centre: open)
4. Loop around for another pass
5. Repeat until target is destroyed or a new command is issued

### Failure:
If the unit repeatedly fails to make progress toward the target, behavior complete.

### Can't aim from where it stands
(user, 2026-11-27; Q0179) A unit in range that **can't bring its weapon to bear from where it stands** (e.g. a limited-arc turret unit whose turn is stopped by a wall or cliff beside it; normally the Approach to a firing position, above, avoids this):
- **Explicit Attack**: it **keeps trying to get into a position from which it can attack** the target: it moves to a nearby spot from which it can aim (in range, beyond MinRange, with room to turn), then aims and fires. It doesn't wait in place, and doesn't give up for this reason (it still ends for the usual reasons: target destroyed, lost from vision, a new order). How the spot is chosen is the Director's call.
- **Auto-acquired targets** (idle auto-targeting, AttackMove, Patrol): the same repositioning, under the **normal leash rules** (systems/controls/behaviors.md > BaseAutoTargeting, IdleLeashDistance; AttackMovingToLocation, AttackMoveLeashDistance): if it would take the unit past its leash, it disengages as usual.


### Blocked by its own side
(user, 2026-11-25; Q0057; applies systems/controls/behaviors.md > Core principle) An attacker whose way to its target is blocked by other units, its own side's included:
- **Within 3 grid units of the target** (MovingToObject > Blocked near the target; from the attacker's centre to the target's edge, as Range: Q0282): the approach counts as arrived. So a unit with Range of 3 grid units or more is always in range when it counts as arrived, and only shorter-ranged units (melee) give up here. If it is **not in weapon range** there (typically melee units behind the front rank), it **gives up the target**: an explicit Attack completes and the unit is idle; an AttackMove treats it as a failed chase (AttackMovingToLocation > Algorithm, "A failed chase counts as can't reach"). An idle unit then re-acquires targets by itself (systems/controls/behaviors.md > BaseAutoTargeting > Unreachable auto-targets).
- **Farther out**: it pathfinds around the occupied space if there is a way round (systems/units.md > UnitCollision > Ground Collision). If there isn't, the normal **Failure** rule applies (re-route attempts, then give up after about 7 s); it does **not** wait behind the blockers indefinitely.
- No special crowd logic (rings, queueing, re-checking for spots opening along a row): getting units into good positions is the player's job.

### Target inside MinRange
(user, 2026-11-24) On an explicit Attack whose target is inside the weapon's MinRange, a unit that can move **backs off** until the target is outside MinRange, then attacks. A unit that can't move (e.g. a deployed Artillery Rig) can't carry it out: the order fails with feedback ("Target too close"; same channel as other refusals).
- **How far it backs off** (user, 2026-11-27; Q0179; replaces "to the middle of the band", Q0054): to **MinRange + 1 grid unit** (never beyond Range), every unit. A target that keeps stepping closer may make it back off again; accepted. (The band's middle took the Hand of Heaven, 9 GU, beyond its own 7 GU sight, so alone it lost the target and never fired.)
- **A unit that can't back off** (cornered, or blocked behind): it **gives up the order** with the same "Target too close" feedback, like an immobile unit (user, 2026-11-25; Q0054; for now).

## AttackingLocation
Base behavior for attacking a ground location. Only available to units whose AttackType has CanTargetGround = true.

### Reads: BaseCommandState.TargetLocation

### BaseBehaviorState contains:
- MovingToLocation sub-behavior state (for approach)
- AttackPhaseState: current phase of the attack sequence when engaged

### Algorithm:
Same as AttackingObject, except:
- Target position is BaseCommandState.TargetLocation (static)
- Uses MovingToLocation sub-behavior instead of MovingToObject
- Range/arc check is against the target location
- TurretCommandState.LockedTarget is not set (turret fires at location, not a unit)
- **Can't aim from where it stands** applies (user, 2026-11-27; Q0184): a unit in range of the location that can't bring its weapon to bear (e.g. a narrow-arc wheeled vehicle beside the spot) **repositions** to a spot from which it can fire, as AttackingObject > Can't aim from where it stands for an explicit Attack; it doesn't circle the spot forever. **Target inside MinRange** applies to the location too (it backs off to MinRange + 1 GU). **During the back-off the turret stays on the location** (Q0284, Q0286: backing off is part of carrying out the attack, as for an object): it ignores enemies, and fires at the location as soon as the unit is clear. Throughout an Attack Ground the turret is held on the location, never scanning for enemies (an Attack Ground is deliberate: systems/controls/behaviors.md > Not active during).
- **It keeps firing at the location** (user, 2026-11-26; Q0083; replaces "complete after the attack effect is applied"): like an attack on a unit that never dies, the behavior repeats its attack cycle at the location until the player gives another order (or Stop). Queued orders after an Attack Ground therefore never start on their own. (A Specter's Attack Ground follows its own ammo rules: the location always "persists", so after its bomb it flies home to re-arm, factions/syndicate/units/specter.md.)

### GliderMovement exception:
Same strafing run pattern as AttackingObject, targeting the ground location.

## ReversingToLocation
Base behavior for reversing to a static target location. Only available to bases with CanReverse = true. Identical to MovingToLocation except the plan uses Reversing locomotion instead of Moving.

### Reads: BaseCommandState.TargetLocation

### BaseBehaviorState contains:
- Same as MovingToLocation

### Algorithm:
Same as MovingToLocation, except:
- Plan uses Reversing(path) instead of Moving(path)
- LocomotionOrientationConstraints[MovementModel] are evaluated for Reversing combinations

### GliderMovement: not applicable (CanReverse = false)

### Failure:
Same as MovingToLocation.

## AttackMovingToLocation
Base behavior for moving to a target location while engaging enemies encountered along the way. The unit follows its path but breaks off to attack enemies that enter its SightRange, returning to the path if the chase strays too far.

### Reads: BaseCommandState.TargetLocation

### Global Constant: AttackMoveLeashDistance - 6 grid units

### BaseBehaviorState contains:
- MovingToLocation sub-behavior state (for pathing to TargetLocation)
- AttackingObject sub-behavior state (when engaged with a target)
- CurrentTarget: ObjectInstance | None
- PathReference: the path planned when the AttackMove started (used for leash distance calculation). It is **not** replaced after fights (the walking path is re-planned, the leash line isn't), so fights can't drag the unit progressively off course. It **is** replaced when the unit has to re-route because its way is **blocked** (a detour), so the unit can fight and chase normally along the detour (user, 2026-11-24).

### Algorithm:
1. Begin MovingToLocation toward TargetLocation
2. Each tick while moving:
   - Scan for ValidTarget enemies within SightRange
   - If enemy detected: set CurrentTarget, switch to AttackingObject sub-behavior targeting CurrentTarget, **but only if it is a chase the unit can finish** (below)
   - **Only take targets you can reach** (user, 2026-11-25; Q0058, replaces Q0054's "left alone for the rest of the leg"): an enemy **within weapon range** is always taken. An enemy out of weapon range is taken only if the **path** to a firing position (the path the unit plans when it takes a target anyway) **stays within AttackMoveLeashDistance of PathReference and keeps the target within the unit's SightRange**. Otherwise the unit doesn't take it and walks on. So the unit never starts a chase it would have to abandon, and its choice depends only on the current situation. Easy to explain: *"an attack-moving unit fights what it can reach without leaving its route or losing sight of it."*
   - **Re-checking a rejected enemy** (user, 2026-11-25): only when something relevant changes, i.e. the enemy moves a meaningful distance, **the unit itself has moved a meaningful distance since it judged that enemy** (placeholder 1 GU; Q0074, so the same situation always gets the same response; to be revisited if too expensive), or the obstacle knowledge the path used changes (systems/controls/behaviors.md > PathKnowledge). Otherwise a rejected enemy costs nothing more. **Performance is a priority here** (large armies attack-moving past many unreachable targets); the exact triggers and caching are the Director's call, with performance and predictability as the goals.
   - For turret units: set TurretCommandState.LockedTarget = CurrentTarget
3. While engaged with CurrentTarget:
   - **The leash limits chasing only** (user, 2026-11-24): a CurrentTarget **within weapon range is always fought**, wherever the unit is. The unit does not **move** to chase a target if that would take it beyond AttackMoveLeashDistance (perpendicular distance from PathReference). If the target is out of weapon range and can only be reached by going beyond the leash: disengage, clear CurrentTarget, resume MovingToLocation from current position toward TargetLocation (recompute path). So an attack-moving unit is never shot without fighting back by an enemy it can reach from where it is; it only ignores enemies that outrange it from beyond the leash.
   - **A failed chase counts as "can't reach"** (user, 2026-11-25; Q0073): if a chase is given up by the Failure rule (e.g. the way is blocked by the unit's own side, which the path check can't see, AttackingObject > Blocked by its own side), the enemy is treated like one the reach rule rejected: judged again only on the same change triggers (it moves a meaningful distance, the obstacle knowledge changes, or PathReference is replaced). Within weapon range it is still always fought. This stops the give-up/re-take cycle in crowded corridors.
   - A target dropped at the leash (the case above) is judged again like any other enemy by the reach rule in step 2, so it is not re-taken while the chase still can't be finished. There is **no** memory of dropped targets (user, 2026-11-25: the same enemy, or an identical one swapped in unseen, must get the same response).
   - If CurrentTarget is destroyed: clear CurrentTarget, resume MovingToLocation from current position toward TargetLocation (recompute path)
4. When unit arrives at TargetLocation: behavior complete

### GliderMovement exception:
Glider follows its path, performing strafing runs on enemies within SightRange. On arrival at TargetLocation, transitions to idle circling.
- **For a glider the leash is measured on the target, not the glider** (user, 2026-12-13; Q0257, option b; replaces "Leash is measured the same way"): an enemy is taken, and kept, while **the target** is within **AttackMoveLeashDistance** of PathReference (and seen). The glider makes **repeated strafing runs** on it, **however far its loops swing** off the path, until it is destroyed, leaves vision, or **moves beyond the leash**: then the glider disengages and resumes its path. Its own distance from the path never ends the fight.
- **Why** (user, 2026-12-13): a glider can't stop, and its loop (which begins only once it has flown past the target: AttackingObject > GliderMovement exception) is about as wide as the 6 GU leash (a Talon's turning radius is about 4.7 GU), so measuring the glider cut almost every second pass and left targets met side-on unattacked. Measured on the target, the rule means the same as for every unit, *fight what is near your route, don't chase far off it*, and the glider's drift stays bounded by the target's position plus one loop.
- Applies to **Patrol** too (built on this behavior).

### Failure:
Same as MovingToLocation.

## Patrolling
Base behavior for moving back and forth between two locations while engaging enemies encountered along the way. Combines AttackMovingToLocation with automatic waypoint cycling.

### Reads: BaseCommandState.TargetLocation (patrol destination), unit's position when the Patrol starts executing (patrol origin)

### BaseBehaviorState contains:
- AttackMovingToLocation sub-behavior state
- ConsecutiveFailedLegs: number
- PatrolOrigin: Coordinates (unit's position when the Patrol **starts executing**, not when it was issued; for a Shift-queued Patrol that is where the previous queued order ended. User, 2026-11-23)
- PatrolDestination: Coordinates (BaseCommandState.TargetLocation)
- CurrentLeg: origin-to-destination | destination-to-origin

### Algorithm:
1. Set PatrolOrigin = unit's current position, PatrolDestination = TargetLocation
2. Begin AttackMovingToLocation toward PatrolDestination
3. When AttackMovingToLocation completes (arrived at destination): swap legs, begin AttackMovingToLocation toward the other endpoint
4. Repeat indefinitely until a new command is issued

### Failed legs (user, 2026-11-23):
- A leg that fails (the unit gives up per MovingToLocation > Failure) **counts as arrived**: the unit turns around and patrols back toward the other endpoint.
- If **two legs in a row** fail (stuck in both directions), the Patrol ends and the unit goes idle.
- Unreachable or crowded endpoints are not failures (MovingToLocation > Unreachable / Occupied target location), and neither is stopping to fight.

### Behavior never completes on its own (except two failed legs in a row) — continues cycling until interrupted by a new command.

## HoldingPosition
Base behavior for remaining stationary. The unit does not move for any reason but will turn and fight if able.

### Reads: BaseCommandState (no target parameters needed)

### Algorithm:
1. Locomotion = Stationary at all times
2. For turret units: TurretCommandState is unchanged — turret continues autonomous scanning and engaging targets within range and arc
3. For non-turret units with CanTurnInPlace = true: scan for ValidTarget enemies within weapon range. If enemy detected, Orientation = Turning(enemy position), engage via BaseAttackChannel
4. For non-turret units with CanTurnInPlace = false: can only engage ValidTarget enemies that happen to be in the unit's current facing and weapon range
5. Behavior never completes — continues until a new command is issued

## StoppingBehavior
Base behavior for ceasing all current activity.

### Reads: BaseCommandState (no target parameters needed)

### Algorithm:
1. Locomotion = Stopping, Orientation = Maintaining
2. Clear TurretCommandState.LockedTarget (turret falls back to autonomous scanning)
3. When stopped: behavior complete, unit has no active behavior
