# Controls: Unit Commands

## Unit Command
An order issued to a unit, produced by a CommandIssuingTransition from the Control System. A unit maintains a command queue; the current command is dequeued and sets the BaseCommandState, which drives the unit's behavior. When the current command's behavior completes, the next command is dequeued. Commands are queued by holding **Shift** while issuing them (right-click, command hotkey + target click, etc.): the new command is appended to the end of the queue instead of replacing it. Without Shift, issuing a command replaces the whole queue (user, 2026-11-23). Commands only mutate BaseCommandState — TurretCommandState is managed by the base behavior.

### Value - UnitCommandEnum

## Group Destinations (Magic Box)
When a location-targeted movement order (Move, Attack Move, Patrol, Reverse: Q0172, a Reverse is a Move with reversing locomotion; also the Twister's **Lay Mine**, Q0210) is given to several units at once, each unit's destination is decided by the **magic box** (user, 2026-11-23; StarCraft's model, the user's reference):
- **The box** is the bounding rectangle around the **full Silhouettes** (collision shapes) of the units receiving the order, not just their centre points, so a click on or between the units of a straight line counts as inside. The group's centre (used for offsets) is the centre of this box (user, 2026-11-23).
- **Click outside the box: keep the arrangement.** Each unit's destination is the click point plus that unit's current offset from the group's center. The group arrives in the same shape it had (a line stays a line).
- **Click inside the box: converge.** Every unit's destination is the clicked point itself. The units gather around it, stopping where the crowd blocks them (see systems/controls/command_behaviors.md > MovingToLocation for when a blocked unit stops).
- **Queued (Shift) group orders: the box is built from where the units will be** (user, 2026-11-23). For a Shift-queued order, each unit's position for the box and offsets is the **destination of its last queued movement order** (the place it will be standing when this order starts), not its current position. Example: queue a group to X, then back to the start. The return trip is outside the box around X, so the group returns in formation instead of converging. If the previous queued move was a converge, all planned destinations are one point and the future box is tiny, so the next queued click moves the group on as the blob it will be.
  - This assumes every unit reaches its planned spot. If a unit falls short (blocked, stuck, crowd), it still walks to its pre-computed spot on the next leg and rejoins the shape there.
  - Fallback: a unit with no queued order that ends at a known location (empty queue, or its last queued order targets an object, e.g. Attack a unit or Move to an object) uses its current position.
- **Destinations are resolved when the order is given** (user, 2026-11-23). At the moment of the click, the game computes every unit's own destination (offset point, or the converge point) for the whole group and stores that **resolved destination** in each unit's command queue. A unit later executes it alone, whenever it reaches that point in its queue, with no recalculation. The group shape therefore appears at each destination even though units travel and start legs individually. (Recomputing when each unit starts the leg would break this: each unit would be a group of one and everyone would converge on the click point.)
- **No formation movement:** each unit travels to its destination at its own speed. The group does not wait for its slowest member and strings out if speeds differ.

Rejected alternative (user): a fresh compact grid of spots around the click point. It felt "a little bit too random from a player's perspective".

An offset destination that is unreachable is handled like any unreachable location: the unit goes to the nearest reachable point (systems/controls/command_behaviors.md > MovingToLocation > Unreachable target location).

TBD: whether the box has a size limit (for widely scattered selections the box covers most of the map, so most clicks converge).

## Move
Order the unit to move to a target location or object. Moving to a **unit** makes the ordered unit **follow** it until given another order (systems/controls/command_behaviors.md > MovingToObject > Completion). Right-clicking one of your own units therefore makes the selected units follow it.

**Following itself = Stop** (user, 2026-11-24): if the target unit is itself one of the units receiving the order (e.g. right-clicking one unit of the selection), that unit's order is equivalent to **Stop**: its order ends at once, as if it had arrived (with Shift, as a queued step it ends immediately when reached). The other units follow it as usual.

### Sets BaseCommandState:
- CommandType = Move
- TargetLocation = location | None
- TargetObject = ObjectInstance | None (one of TargetLocation or TargetObject must be set)

## Attack
Order the unit to attack a specific destructible object instance (unit or structure).

**Any destructible target** (user, 2026-11-23): an explicit Attack order (Attack command + click) may target enemy, **own** and **neutral** destructible objects (force-attack). Right-click never does this: it attacks enemies, and moves to or follows own and neutral objects (systems/controls/interface.md > RightClickResolution). Auto-targeting never picks own or neutral objects.

### Sets BaseCommandState:
- CommandType = Attack
- TargetLocation = None
- TargetObject = Destructible ObjectInstance

## AttackGround
Order the unit to attack a specific ground location. Only available to units whose AttackType has CanTargetGround = true.

**It keeps firing at the location until given another order** (user, 2026-11-26; Q0083; systems/controls/command_behaviors.md > AttackingLocation).

### Sets BaseCommandState:
- CommandType = AttackGround
- TargetLocation = location
- TargetObject = None

## AttackMove
Order the unit to move to a target location, engaging enemies encountered along the way.

**Units that can't attack** (user, 2026-11-24): AttackMove is still issued to units that can't attack, whether they have no attack at all (e.g. an unarmed Supply Chopper) or can't attack right now (a Peacekeeper with its Riot Shield up). For them it simply never finds anything to engage, so it plays out as a move to the location. This keeps a mixed army together on an attack-move. Since they never stop to fight, such units may arrive ahead of the units that do.

### Sets BaseCommandState:
- CommandType = AttackMove
- TargetLocation = location
- TargetObject = None

## Patrol
Order the unit to move back and forth between its location **when the Patrol starts executing** (for a queued Patrol: where the previous order ended) and a target location, engaging enemies encountered along the way.

### Sets BaseCommandState:
- CommandType = Patrol
- TargetLocation = location
- TargetObject = None

## HoldPosition
Order the unit to remain stationary. The unit will not move for any reason.

**Queueing, as in Brood War** (user, 2026-12-22; Q0310): HoldPosition **can be Shift-queued** (it starts when the order before it completes) and it **never completes** (systems/controls/command_behaviors.md > HoldingPosition, step 5). So **an order Shift-queued behind a Hold never starts**; the Hold lasts until a new, unqueued command replaces it. (Considered and not taken: making Hold and Stop unqueueable, with a queued order after them starting at once.)

### Sets BaseCommandState:
- CommandType = HoldPosition
- TargetLocation = None
- TargetObject = None

## Stop
Order the unit to cease all current activity.

### Sets BaseCommandState:
- CommandType = Stop
- TargetLocation = None
- TargetObject = None

## Reverse
Order the unit to reverse to a target location. Only available to bases with CanReverse = true (WheeledVehicle, TrackedVehicle, DrillUnit; a DrillUnit **above ground only**, not while burrowed: user, 2026-12-25).
- **Reversing is entirely a player action** (user, 2026-12-24; Q0336): a vehicle **never backs up by itself**, not even for a short manoeuvre in a tight spot; automatic driving only ever goes forwards. (A blocked turn's push may move a vehicle backwards a little, as collision handling, not driving: systems/units.md > UnitCollision > Collision Response (Un-sticking); Q0342.)
- **The Reverse order has its own pathfinding** (user, 2026-12-24; Q0336): it plans a path to the target location **driven backwards** the whole way, with the vehicle's own locomotion (its turning law or turning radius applied in reverse), rather than turning round and driving there forwards.
- **Reverse is forward driving mirrored** (user, 2026-12-24; Q0339): "basically the same as forward driving, just with different stats for acceleration and max speed". Every rule of forward driving (pathing, corners, the turning law, collisions, the blocked turn's push: Q0342) applies with the direction flipped; only its own reverse stats differ (ReverseMaxSpeed and reverse acceleration, where the unit's doc gives them; tracked vehicles default to the forward values: systems/units.md > SpeedTurnRadiusMovement).

### Sets BaseCommandState:
- CommandType = Reverse
- TargetLocation = location
- TargetObject = None

## Enter
Order the unit to enter an own structure that can hold units. The unit walks to the structure's entrance side and goes inside. Valid targets:

- **Syndicate — Tunnel**: any Syndicate unit, when the target Tunnel's tier is sufficient for the unit's base category. The unit walks to Side A and enters the Tunnel Network.
- **Cults — Altar**: any Cults infantry (Recruit, Militant, Gunner, Disciple), up to the Altar's InternalUnitCapacity.
- **Cults — Armory, Cathedral**: Recruits only (to be trained), up to the building's internal capacity.
- **Cults — Temple, Gunworks, Grease Pit, Scrap Hangar**: Recruits only (to staff research). (both enterable from 2026-12-14, when their research was designed; were not enterable before, 0319)
- **Cults — Shrine**: Recruits only (to join the ritual).
- **Cults — Garrison** and **Bastion** (a vehicle; factions/cults/units/bastion.md): Recruits, Militants, Gunners, and Disciples (up to 4; Recruits fire as Militants; Disciples and their illusions are sheltered but don't fire; **range bonuses**, by occupant, in factions/cults/structures/garrison.md and factions/cults/units/bastion.md; Q0281).
- **GDO — Bunker**: all GDO infantry (up to 4; fire their own weapons, with the **range bonus** in factions/gdo/structures/bunker.md; Q0281).
- **Carriers** (units that carry units): eligible units walk to the carrier and board it (systems/mechanics/carrying.md > Loading).

Each faction's unit and building docs define the right-click resolution and capacity details (factions/syndicate/, factions/cults/).

### Sets BaseCommandState:
- CommandType = Enter
- TargetLocation = None
- TargetObject = the structure being entered (ObjectInstance): a Tunnel, Armory, Altar, Garrison, Bunker, or any other structure that holds units (Q0108)

## BaseCommandState[UnitBase]
The parameters set by the currently executing command that define the unit's objective. Set when a command is dequeued and executed. Read by the base behavior to determine what the unit should be doing. Parameterized by UnitBase as different bases may require different command parameters.

### CommandType - UnitCommandEnum
### TargetLocation - Coordinates | None
### TargetObject - ObjectInstance | None

## TurretCommandState
The parameters that define the turret's current objective. Set by the base behavior (not directly by commands). When the base behavior identifies a target, it updates the TurretCommandState. When the base behavior does not specify a target, the turret retains its previous TurretCommandState. If the turret has no assigned target, it falls back to autonomous target scanning.

**When a lock ends** (user, 2026-11-27; Q0137):
- A turret keeps a lock **while its base is engaging that target** (carrying out an Attack on it, **including backing off from it** when it is inside MinRange: systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange; Q0284: the turret stays on it and fires as soon as the unit has backed clear), or otherwise **while it can fire at it**: in range, **beyond MinRange** (user, 2026-12-15; Q0279: a target inside MinRange is ignored), in its arc (any part of it), and seen by its owner. When neither holds, it drops the lock and scans for a new target in the same tick.
- **Commands that set no target leave the lock alone**: a Move keeps a lock set by an earlier Attack, friendly or enemy, for as long as the turret can fire at it (firing on the move).
- **Stop clears the lock**: "press Stop if you want it to stop targeting the current target". The turret then scans, and may pick the same enemy again.
- A turret turns only toward a lock its owner sees.

### LockedTarget - ObjectInstance | None
