# Movement, pathfinding and collision: technical design

**Status: approved by the Director on 2026-11-23.** This is binding for movement work, alongside `ARCHITECTURE.md`.
- **Decisions:**
  - Order commands drop ids that no longer exist, and reject only when no unit remains or one isn't owned.
  - f32.
  - Paths are hashed state.
- **The gaps in section 2** (G1 to G14) are answered by the design except G14. Where the design answers one, its row
  says so. G13, the queue cap, is technical and set to 32. Until the design answers a gap, implement the default from
  the table, behind a named constant or switch that names the gap.
- **The benchmark** cited in 5.8 is a throwaway spike file and isn't in the repo.
- **Steering and collision** are in `crates/sim/src/movement.rs` and `movement/`, `paths.rs` and `mover.rs`.
- **Group destinations follow the magic box** (6.4). The code is `crates/sim/src/orders/destinations.rs`,
  `nav::reachable_point`, the group field of `nav::serve`, and the steering rule for group shapes (6.3,
  `movement/collide.rs`).
- **Friendly yielding, the give-up schedule and occupied targets follow the design**: 6.6 is the yielding, 5.6 and 6.5
  the schedule, and the magic box is drawn around the silhouettes (6.4). The code is
  `crates/sim/src/movement/yielding.rs`, `movement/stuck.rs` and `mover.rs`.
- **Shift-queued group orders follow the design**: the magic box of a queued order is built at the units' planned end
  positions; destinations are resolved at the click and kept per unit (6.4). The code is
  `crates/sim/src/orders/destinations.rs`.
- **Object goals and the behaviours**: `MoveGoal::Object` has its meaning (3, 5.6, 6.5), answering G6, and the
  behaviours set goals (`docs/architecture/behaviours.md > Behaviours`). The code is `crates/sim/src/orders/`,
  `shape.rs`, `paths.rs` (`chase_check`), `movement.rs` and `movement/stuck.rs`.
- **Crowds and nav performance** (no design rule): units seek lanes among the units they have to pass (6.3), an idle
  group parts for a group that walks through it instead of being shoved along (6.6), and a group's field is built only
  as far as the group stands (5.5). The code is `crates/sim/src/movement/collide/lanes.rs` (`World::lane`),
  `movement/yielding.rs` (`ask_ahead`), `movement/space.rs` (the cells' marks), `nav/search.rs` (`Search::field_to`)
  and `nav/serve.rs` (`smooth_shared`).
- **Paths are planned from what the owner knows** (`systems/controls/behaviors.md > PathKnowledge`): the grids are split
  into the true ones, which units collide on, and one set per player, which its units plan on (5.2, 5.7), and the
  staggered check follows the owner's knowledge (5.6). The code is
  `crates/sim/src/paths.rs` and `paths/` (`knowledge.rs` has the rules), `nav/grid.rs` (`NavGrid::restamp`) and
  `nav/serve.rs` (`serve_on`).
- **DragMovement, and idle units that overlap move apart** (for hover units, and the design): 6.7 is the model, 6.8
  the separation, and I3, I5 and I7 are amended in 8. The code is
  `crates/sim/src/movement/drag.rs`, `follow.rs` (one unit's tick) and `separate.rs`, `Mover::momentum`, and one
  steering rule for units with momentum in `movement/collide.rs` (`World::around`, the near side).
- **The occupied-arrival radius is 3 GU**: 6.5's rule 1, for a point and for an object goal alike, and with it a unit
  walled out of its magic-box spot by its own group. The code is `mover::OCCUPIED_ARRIVAL_GU`.
- **A queueing unit goes round the row in its way**, so that a unit behind its owner's firing line fires: 6.5's rule 2.
  The code is `crates/sim/src/movement/round.rs`, `stuck.rs` (`queues_behind`), `Mover::go_round` and
  `Mover::detour_end`.
- **A queueing unit with no way round gives up**: 6.5's rule 2, the Failure rule applying to it as to any stuck unit.
  The code is `stuck.rs` (`after_move`).
- **A leg can be exempt from the occupied-target rule**: 6.5's rule 1 doesn't apply to an Agent's leg back to its
  Tunnel's crystal hatch. The code is `Mover::presses_on`, `stuck.rs` (`target_is_occupied`) and
  `crates/sim/src/orders/gather/legs.rs` (`return_leg`).
- **Gliders fly, and air units keep apart**: 6.9 is GliderMovement, 6.10 the soft separation of air units, and 8 has the
  invariant G1 and the amendments of I3, I5 and I7. The code is
  `crates/sim/src/movement/glider.rs`, `movement/air.rs`, `mover/flight.rs` (`Mover::orbit`, `Mover::strafe`),
  `tuning/air.rs`, `Object::map_pos` and the gate's clamp of an order's point onto the map (`sim/gate/orders.rs`).
- **The Sparrow sees 8 grid units, a Glider's Move completes on arrival, and Gliders push apart slowly**: a lone
  Sparrow's loops keep a small target in its own sight, so its Attack goes on pass after pass (the tests of 8); a Move
  ends where 6.9's Glider arrives, so the orders queued after it start; and 6.10's push is a base's own, a Glider's a
  quarter of a HoverCraft's (a third from the design), with the Sparrow's SeparationRadius at 48 su. The code is the
  Sparrow's def (`crates/sim/src/defs/cults/units/sparrow.rs`), `crates/sim/src/orders/run.rs`, the unit bases
  (`defs/units/bases.rs`, `UnitBaseDef::separation_strength`) and `movement/air.rs`.
- **Silhouettes turn with the facing** (`systems/units.md > UnitCollision > Silhouette Rotation`): a Silhouette that
  isn't square lies along its unit's facing for collision, range and proximity (3), and a turn that would carry it into
  a unit or a wall is cut as a blocked move is (6.3); a polygon Silhouette, the Assault Bike's trapezoid, the Lancer's
  near-ellipse or the Warden's rounded trapezoid, collides and crowds as that polygon, turned with the facing
  (`space::Oriented::outline`). Square ones are axis-aligned boxes whatever the facing, and round ones, the
  infantry's (`systems/units.md > Unit > Silhouette`), circles (`Body::radius`). The code is
  `crates/sim/src/shape.rs`, `movement/space.rs` (`Body::oriented`, `space::Face`), `movement/collide.rs`,
  `movement/collide/turn.rs` (`World::turn`), `movement/follow.rs` (`creep_on`) and `movement/collide/contact.rs`.
- **Wheeled vehicles can't turn in place, and back up on W** (`systems/units.md > FixedTurnRadiusMovement`): 6.11 is
  FixedTurnRadiusMovement, the forward loop, the Reverse order, turn and graze, and the vehicles' yielding, with the
  invariant W1. The code is `crates/sim/src/movement/wheeled.rs`, `movement/model.rs`,
  `movement/collide/turn.rs` (`World::push_clear`), `movement/collide/contact.rs` (`ContactStep::Graze`),
  `movement/yielding.rs`, `orders/run.rs` and `sim/gate/orders.rs` (`OrderKind::Reverse`).
- **Tracked vehicles spin in place and slow for corners** (`systems/units.md > SpeedTurnRadiusMovement`): 6.12 is
  SpeedTurnRadiusMovement, the tread law, the corner choice, its tight spots, what a tracked unit does at rest, its
  Reverse order and its yielding, with the invariant S1 (8). The code is
  `crates/sim/src/movement/tracked.rs`, `movement/tracked/corner.rs`, `movement/tracked/tight.rs`, `movement/follow.rs`,
  `movement/collide/contact.rs` (a turned Silhouette's contact step), `movement.rs` (`turn_rate`) and
  `defs/units/movement_attrs.rs` (`MovementAttrs::spin_rate`, `reverse_speed`).
- **Crushers drive through enemy Light Infantry and kill it** (`systems/units.md > UnitCollision > Crushing`): 6.13 is
  crushing, the third exception of 6.1's filter, the spin that crushes, and the kill at the crusher's commit, with the
  soak's checks (8). The code is `crates/sim/src/movement/crush.rs`, `movement/space.rs` (`space::blocks`,
  `Body::crushes`; the `Body` type in `movement/space/body.rs`), `movement.rs`, `sim/phase.rs` (the removal in 5d),
  `defs/units/bases.rs` (`UnitBaseDef::crushes`) and `events.rs` (`SimEvent::Crushed`).

Design references are `path/file.md > Section`, with paths relative to `artifacts/designer/design/`.
Every number marked *(placeholder)* becomes a named const tagged with the question that covers it (section 2).

## 1. Requirements from the design

| Topic | Rule | Source |
|---|---|---|
| Time, space | 32 ticks/s; speeds in su/s (the sim steps su/tick); 64 su = 1 tile | `core/scale.md` |
| Infantry | Peacekeeper: LightInfantry, round, 27 su across, 144 su/s (72 with Riot Shield up), Range 3 GU, Sight 7 GU. Guard: HeavyInfantry, round, 41 su across, 144 su/s, Range 4 GU. Both: TurnRate 1440°/s (8π rad/s), infinite acceleration and deceleration, so their kinematics are instant | `factions/gdo/units/peacekeeper.md`, `factions/syndicate/units/guard.md` |
| Vehicles and others | Silhouettes 24–60 su so far (vehicles TBD, may exceed a tile); speeds 56–288 su/s; five movement models (TurnRate, FixedTurnRadius, SpeedTurnRadius, Drag, Glider) | `systems/units.md > MovementModel` ff., faction unit files |
| Domains | Ground, Air, Underground per UnitBase | `systems/units.md > UnitBase` |
| Ground collision | Hard, never overlapping; shape is the Silhouette, a rectangle, a polygon or a circle (3); **friendly yielding**: an idle unit takes one short sidestep for a blocked moving unit of its owner (not on Hold, not busy, not if it can't move, not for its own group order); enemies never yield, and moving units never yield or swap; moving units path around occupied space; ground units collide with ground units and structures | `systems/units.md > UnitCollision > Ground Collision` |
| Air collision | None with ground or structures; soft separation among air units (SeparationRadius) | `systems/units.md > Air Collision` |
| Crushing | TrackedVehicle/Mech with any speed (Moving, Reversing or Stopping) pass through and kill enemy LightInfantry; not friendly; stationary crushers are solid. The collision filter allows it (6.13), with a crusher turning in place crushing too; the surfaced DrillUnit's waits for its above-ground mode | `systems/units.md > UnitCollision > Crushing` |
| Sub-tile lanes | A 64 su gap fits two light infantry (27 su across) side by side, one lane each way | `factions/cults/units/recruit.md` (throughput note) |
| Terrain | Non-Traversible tiles block ground units. RuggedTerrain = true bases (infantry, Mech) cross Rugged tiles. Drill units travel on Drillable tiles | `core/map.md > Tile`, `systems/units.md > UnitBase`, `systems/units.md > DrillUnit` |
| Elevation | Slopes change neither speed nor path cost; cliffs are non-Traversible tiles; corners are shared, so two adjacent Traversible tiles are always connected | `core/map.md > Elevation` |
| Underground | Expansions are walked over by surface units | `factions/syndicate/structures/README.md > Tunnel Expansions` |
| Move | To a location or an object; ends with Stopping, complete when stopped; completes "within proximity" of an object; on repeated failure to progress: stop, complete. Stuck after 1.5 s without getting closer, 3 re-route attempts after waits of 0.5, 1 and 2 s, then give up; an unreachable target becomes the nearest reachable point; stuck within 3 GU of the target behind units that aren't moving is arrived | `systems/controls/command_behaviors.md > MovingToLocation`, `systems/controls/command_behaviors.md > MovingToObject` |
| Chase | AttackingObject approaches until the target is within Range, beyond MinRange and in facing; resumes when it leaves range. Infantry (UnitBaseSource) cannot move during Aiming, Firing, Cooldown | `systems/controls/command_behaviors.md > AttackingObject`, `systems/combat.md > AttackPhase` |
| Range | ±1 GU by elevation level difference, ground and underground only | `core/vision.md > ElevationModifier` |
| AttackMove, Patrol | Leash 6 GU perpendicular to the path, recompute the path on resuming; Patrol swaps legs forever | `systems/controls/command_behaviors.md > AttackMovingToLocation`, `systems/controls/command_behaviors.md > Patrolling` |
| Idle | Auto-acquire in the acquisition reach (`docs/architecture/behaviours.md > Behaviours`), leash 4 GU from IdleOrigin, return to it | `systems/controls/behaviors.md > BaseAutoTargeting` |
| Hold, Stop | Hold: Locomotion Stationary always, never completes. Stop: Stopping, then no behaviour | `systems/controls/command_behaviors.md > HoldingPosition`, `systems/controls/command_behaviors.md > StoppingBehavior` |
| Queue | Shift appends, otherwise the command replaces the whole queue; next order starts when the current behaviour completes | `systems/controls/commands.md > Unit Command` |
| Channels | Locomotion (Moving, Reversing, Stopping, Stationary) and Orientation (Turning, Maintaining) are named state; combat and crushing read them | `systems/controls/action_channels.md > BaseActionChannels`, `systems/combat.md > LocomotionOrientationConstraints` |
| Group moves | The magic box: a location order (Move, AttackMove, Patrol) to several units keeps their arrangement when the click is outside the bounding box of their silhouettes (each goes to the click plus its offset from the group's centre) and converges on the click when it is inside. No formation movement. Selection has no size limit | `systems/controls/commands.md > Group Destinations (Magic Box)`, `systems/controls/selection.md` |

## 2. Design gaps and contradictions

Top five first. Each default is what this design implements until answered.

| # | Question | Proposed default |
|---|---|---|
| G1 | Several units are ordered to one point and cannot all stand on it. Where does each end up? | **Answered by the design** (part 1): the magic box, 6.4. A compact lattice of slots around the point is not used. Units move at their own speed, not the slowest's |
| G2 | **Contradiction with the Director's brief**, which assumes idle units make way. `systems/units.md > Ground Collision` says they don't. Confirm: no pushing or yielding at all, even for own units blocking a chokepoint? | **Answered by the design**: idle own units yield with one short sidestep (6.6) |
| G3 | With hard collision and no yielding, two units meeting head-on in a corridor too narrow to pass (two Guards, 72 su, in one tile) deadlock. Is it intended that both give up and stop? | **Answered by the design**: yes, both give up; moving units never yield or swap |
| G4 | Repeated failure to make progress has no numbers. | **Answered by the design** with these numbers: stuck after 1.5 s without progress; at most 3 repaths per order after waits of 0.5, 1 and 2 s; then fail (6.5 s in total, the design's about 7 s). The schedule is 5.6 |
| G5 | Move target that cannot be reached (cliff, water, inside a structure, cut-off area), or whose point is occupied by a unit that won't move. | **Answered by the design**: go to the reachable point nearest the target and complete there; arrived when stuck within **3 GU** of the goal behind units that aren't moving (6.5, rule 1) |
| G6 | Does the Silhouette rectangle rotate with facing? All specified ones are square. | **Answered by the design**: it rotates with the facing. For a Silhouette that isn't square (3, 6.3). `shape.rs` serves range and proximity; collision tests boxes of its own |
| G7 | How are Range and "within proximity" measured for large targets? | **Answered by the design** (`systems/combat.md > Range Measurement`): Range and MinRange from the attacker's centre to the target's shape (`shape::Shape::range_to`); proximity and melee edge to edge, the gap between the two shapes (`shape::Shape::gap`); proximity is a gap of 8 su. |
| G8 | The attack target leaves the attacker's owner's vision during a chase. | **Answered by the design**, as proposed: the Attack or Follow, of an enemy as of any target, completes at once, where the unit stands |
| G9 | Patrol: is the origin the position at issue or when a Shift-queued Patrol starts (`systems/controls/commands.md > Patrol` vs `systems/controls/command_behaviors.md > Patrolling` step 1)? What if a leg fails? | **Answered by the design**, as proposed: when it starts executing. A failed leg counts as arrived; two failed legs in a row end the Patrol |
| G10 | Do map resources (patch, station) block ground units? "Structures" doesn't name them. | Yes, their footprints block |
| G11 | RuggedTerrain = false: is a Rugged tile impassable for that base? Implied, never stated. | Yes, impassable |
| G12 | Do units path with knowledge of structures their owner has never seen? | **Answered by the design**: no. Paths are planned from what the owner knows: terrain, its own structures, others' structures once seen (a wall at the last-known position until seen otherwise) and the map's resources from the start (5.2, 5.6, 5.7). |
| G13 | Command queue length. Orders queued behind Patrol or Hold never run. | Cap 32 *(technical)*; the rest as written |
| G14 | Underground units: do they collide with each other? Can air cross every tile? | Not yet specified. Assume hard collision among themselves; air crosses everything inside the map |

Note for the Designer, not a question: `MovingToLocation` describes a Plan of channel pairs with an ExpectedPosition
and recomputing it on deviation. Under hard collision units deviate constantly, and replanning on every deviation would
be a repath storm. This design keeps the named channels as state but replans only by the rules in 5.6.

## 3. Sim data model

Two capabilities, each `Option` on `Object` with its own module (`docs/architecture/object-model-types.md > Object model`), both fully hashed
and serialized. Paths are **state, not cache**: a save loaded mid-game continues bit-identically.

```rust
// defs.rs: ObjectDef has `unit: Option<UnitDef>`; one static UnitBaseDef per UnitBase (systems/units.md > UnitBase).
pub struct UnitBaseDef { domain: Domain, rugged_terrain: bool, crushable: bool, can_turn_in_place: bool, can_reverse: bool,.. }
pub struct UnitDef { base: UnitBase, movement: MovementAttrs /* enum per MovementModel; None accel = infinite */ }
pub enum Domain { Ground, Air, Underground }             // also the collision layer
pub enum NavClass { Ground, GroundRugged, Underground }  // passability predicate; air needs none
// size class: u8 = ceil(min(silhouette w, h) / 64 su), at least 1: a path is planned by the unit's width
// (systems/units.md > UnitCollision > Ground Collision, Vehicles through one-tile gaps).

// orders.rs: the command queue and behaviour state (commands.md, behaviors.md)
pub struct Orders { queue: VecDeque<Order> /* cap MAX_QUEUED_ORDERS */, current: Option<ActiveOrder>,
                    auto: Auto /* what the unit does on its own without an order */ }
pub struct ActiveOrder { order: Order, since: Tick, state: Behaviour /* the behaviour's working state */ }
pub struct Order { kind: OrderKind, group: OrderGroup /* units of one command share it */,
                   slot: Option<Vec2> /* this unit's own destination by the magic box (6.4); None: the click */ }
pub enum OrderKind { Move(Target), Attack(ObjectId), AttackMove(Vec2), Patrol(Vec2), Hold, Stop }
pub enum Target { Point(Vec2), Object(ObjectId) }  // the point is the click

// mover.rs: goal in, motion out. Behaviours write `goal` and read `status`; nothing else moves a unit.
pub struct Mover {
    goal: MoveGoal,            // None | Point(Vec2) | Object { id, reach: f32 }: reach is a gap between shapes
    status: MoveStatus,        // Idle | Moving | Arrived | Failed | TargetLost
    locomotion: Locomotion, orientation: Orientation,   // the design's channels
    velocity: Vec2, speed_factor: f32,                  // Riot Shield: 0.5
    group: Option<u32>,                                 // the order group of this goal, kept after it ends (6.5)
    path: Vec<Vec2>, next: u16, path_state: PathState,  // PathState: None | Wanted { since: Tick } | Ready
    nav_version: u32, planned_target: Vec2,             // staleness checks
    repaths_left: u8, last_repath: Tick, avoid_tiles: Vec<TilePos> /* cap 16 */,
    best_remaining: f32, last_progress: Tick, blocked_ticks: u16,
    avoid_side: Side, avoid_until: Tick,
    sidestep: Option<Sidestep>,                         // the sidestep of a yielding unit (6.6)
}
```

- **Collision shape**: `half = silhouette / 2`, an axis-aligned box at `pos`. Two boxes overlap only if
  `|dx| < hw_a + hw_b && |dy| < hh_a + hh_b`, strictly: touching is free. Contact positions are *assigned*
  (`obstacle edge ∓ half`), never accumulated, so resting units sit at exact values and don't drift.
  A Silhouette that isn't square (`ObjectDef::silhouette_turns`) lies along the unit's facing, its length along it: a
  rectangle turned by `facing` (`shape::Shape`). A polygon Silhouette, a trapezoid, a near-ellipse or a rounded
  trapezoid (`defs::Footprint::Trapezoid`, `Footprint::Oval`, `Footprint::RoundedTrapezoid`: the Assault Bike's, the
  Lancer's, the Warden's), turns the same way, and its unit collides, crowds, yields and sweeps as that polygon on its
  def's vertices (`space::Oriented::outline`, `Shape::polygon`), not as the rectangle around it. Where either of two
  shapes is turned, they overlap by the separating-axis test on their edge directions (a polygon's edge normals),
  strictly, and a move meets the other where the sweep of the two shapes says (`Shape::sweep`); a rounding that leaves
  that point inside is halved away (`World::free_part`), so such a contact is found, not assigned. Against the tiles a
  turned shape is tested by its bounding box first and, where that isn't clear, by the shape itself (`Shape::clear_on`,
  `Shape::tile_contact`): a path cuts a corner by less than a turned Silhouette's box, but not by less than the
  Silhouette. Its body's `half` is that bounding box (a polygon's out to its farthest vertices, `Oriented::bound_half`),
  for the spatial grid, lane seeking and the contact step. Where a unit is put when it is made or unloaded, and the path
  search's clearance, keep the rectangle around a polygon, which holds it.
  A round Silhouette (`defs::Footprint::Round`: the infantry's, `systems/units.md > Unit > Silhouette`) is a circle of
  its diameter at `pos`, the same whatever the facing (`Body::radius`, `Shape::circle`): its unit collides, crowds,
  yields and sweeps as that circle, two round units touching with their centres their two radii apart, a round one
  and a box with its circle on the box's edge or corner. Its contacts are the sweep's, as a turned shape's are. Its
  body's `half` is the square around the circle, for the spatial grid, the tiles' first test, lane seeking, the contact
  step and where it is put when it is made or unloaded.
- **Derived, not hashed** (`#[serde(skip)]`, rebuilt on load and on change, excluded from `PartialEq`): the `NavGrid`s
  and their component labels. **Scratch** (rebuilt every tick, carries nothing across ticks): the spatial grids and
  the A* arrays. A save/load test (section 8) proves neither leaks into behaviour.
- `Sim` holds `next_group: u32` and `nav_version: u32` (hashed). And `path_knowledge` (hashed and
  serialized: history): per player, the map resources it still assumes and the version of its knowledge.
  `Mover::nav_version` holds the owner's knowledge version the path was planned on (the true grids' `nav_version`
  for a unit without an owner).
- **Commands**: `Command::Order { units: Vec<ObjectId>, kind, queue: bool }`. Gate: owner check per unit, target
  finite and on the map, at most `MAX_ORDER_UNITS`, duplicates dropped. **Gate rule**:
  ids that no longer exist are *dropped* rather than rejecting the command (a unit can die in the tick the order
  arrives; under lockstep delay this is routine). Reject only if no unit remains or one isn't owned.
- **Spawn and teleport** must keep the invariants: `SpawnProblem::Blocked` / `Occupied` when a unit's box would
  overlap a blocked tile or another unit of its layer, in scenario validation, debug `Spawn` and `SetPosition`.

## 4. Movement in the tick pipeline

Phases 1–4 move nothing. Order commands (phase 4) only write `Orders` queues and compute group destinations
(6.4); they never move anything. Then, each walking units in id order over `..first_new`:

| Phase | Does | Why here |
|---|---|---|
| 5a `orders::update` | Pops completed orders, runs the behaviour state machine, writes `mover.goal`, reads `mover.status` and last tick's positions and visibility. Every behaviour reads one snapshot of the objects, taken before any of them runs (`orders::world::World`) | After commands, so an order acts in its own tick; before movement, so there is one writer of goals |
| 5b `paths::sync` | If a tile-blocking object changed: rebuild the **true** NavGrids and components, bump `nav_version`. Then build the grids of a class whose first unit came in, or was queued (5.2) | The movement below must collide with this tick's obstacles |
| 5c `paths::serve` | Runs the deviation check (5.6) every tick and the staggered path checks (5.6, 6.2), then serves `Wanted` requests within the budget (5.5). Each unit on its owner's known grids, as of the end of the last tick | After goals, before steering; a repath a check asks for is served in the same tick |
| 5d `movement::step` | **The one movement pipeline**: steer, resolve collisions, commit `pos`/`facing`/`velocity`/channels, set `status`. A Glider flies instead (6.9); after every unit has moved and yielded, air units are pushed apart (6.10). The units crushed in it leave the game at its end, through the removal path (6.13) | Single place that writes `pos` |
| 5e combat | Attack phases, hit list, damage, deaths | Shoots from post-move positions |
| 5f vision | Visibility per player | Sees final positions |
| end: path knowledge | `PathKnowledge::observe`, the grids of the units the tick brought (5.2), then `paths::sync_known`: each player whose known footprints changed gets a new knowledge version and its grids rebuilt | After the vision and its records, which it follows from; once per tick, so a player's grids are rebuilt at most once per tick and between ticks they follow from the state alone |

- 5d builds the spatial grids first from **all** units, including this tick's spawns (obstacles, though not updated),
  then moves units one by one, updating the grid at each commit. A unit tests against movers already at their new
  position and the rest at their old one. Sequential commit makes "no overlap" hold by construction, and id order
  makes it deterministic. The grid holds copies (`id, box, velocity, stationary, owner`), so no second borrow of the
  object map is needed.
- `status` set in 5d is read by 5a next tick. A Shift-queued unit that arrives at tick `t` requests, receives and
  follows its next path at `t + 1`, so it never stands idle between waypoints.
- **Events**: `MoveFailed { unit }` only. Indicators and paths are read from state. Per-tick counters (expansions,
  searches, collision queries) are output outside the hash, for tests and the perf overlay (`Sim::nav_counters`,
  `Sim::move_counters`).

## 5. Pathfinding

**5.1 Algorithm.** Two levels. Global: tile A* over static obstacles, then any-angle smoothing. Local: steering and
collision against units (section 6). Rejected: a sub-tile global grid (1M cells on 256², too slow), navmesh (building
changes are costly, hard to verify), hierarchical/portal graphs (unneeded at these sizes, see 5.7; revisit only if
`MAX_MAP_SIDE` grows), flow fields as the *steering* model (tile-quantised directions, poor with hard collision).
A Dijkstra field is used only to mass-produce paths for group orders (5.5).

**5.2 NavGrid.** One per `(NavClass, size class)` in use: a `blocked` bit per tile plus a component label per tile
(flood fill, row-major seeds, so labels are deterministic). **In use**: a unit in the game walks on it,
on the map, held off it or queued at a producer. A grid is built with the first such unit, in the true grids and in
each player's, and never dropped; built late, it is the grid an eager build would have made (the same terrain, each
set's own footprints), so which grids a game has never shows in its play and is not state. A unit without its grid
is a bug, loud in debug builds.
- `Ground`: blocked if not Traversible, or Rugged, or under a blocking footprint. `GroundRugged`: not
  Traversible, or under a footprint. `Underground`: not Drillable. Blocking footprints: surface structures and
  resources, never underground expansions. Slopes never matter.
- **Whose footprints.** The sim keeps the **true grids** (every blocking footprint) and one set of **known
  grids per player** (`systems/controls/behaviors.md > PathKnowledge`): the footprints the player owns, those of
  its vision's records (seen, and not seen gone: `core/vision.md > Explored`), and the map's resources it hasn't
  seen the place of yet, which it assumes to be where the map put them. Planning reads the
  owner's known grids: path requests, the staggered checks, a chase's line of sight, `reachable_point` for
  destinations and object goals. Collision reads the true grids: the movement step (section 6), the spawn and
  teleport checks, invariant I2. A unit without an owner plans on the true grids. A player's grids are built
  lazily, with its first unit that walks on one, and hold the classes the true grids hold.
- Size class `k > 1`: a tile is passable if the `k × k` block anchored on it is (true-clearance).
- Map edge: a unit's box stays inside the map; tiles outside are blocked.

**5.3 A\*.** 8-connected; a diagonal step needs both orthogonal neighbours free, so nothing squeezes between
diagonal obstacles. Integer costs 10 and 14, octile heuristic, all `u32`: no float enters the search.
- **Closed set and best-cost map**: per-tile `g`, `parent`, `stamp`, `closed` arrays with a generation counter
  (no clearing). A node is expanded once; a neighbour is relaxed only on a **strictly** lower `g`, so equal-cost
  parents are never overwritten (the zigzag bug).
- **Tie-break**: heap key `(f, h, tile index)`, neighbours in a fixed order (E, S, W, N, SE, SW, NW, NE).
- **Unreachable goals never search**: if the goal tile is blocked or in another component, first retarget to the
  tile of the unit's component nearest the goal (ring scan outward from the goal, ties by tile index). So no search
  can fail, and none floods the map.
- **Avoid tiles**: a repath treats the unit's `avoid_tiles` as blocked (6.5). Only this search can fail.
  When it fails, the unit drops its avoid tiles and plans again in the next tick and doesn't fail its move: a
  tile is 64 su and a unit 24, so avoid tiles overstate what is blocked and can't prove that there is no way. The
  smoothed path and the steering target also stay out of the avoid tiles (`nav::smooth_avoiding`,
  `nav::segment_avoids`), since string-pulling by terrain alone would pull every detour straight again.
- **Room to turn**: a unit plans by its width (its size class, 5.2), and a tile where it fits by its width but has no
  room to turn by its longest side costs it more, never blocks it: passability stays the width grid's. The room is
  `nav::turning_room`, its longest side's size class less its width's (1 for each light vehicle, 0 for a unit as wide
  as it is long); a step onto a tile with a blocked or off-grid tile within that many tiles of it costs
  `Paths::cramped_cost` = 5 on top (`nav::search`). Placeholder (not in the design). The value is half an orthogonal
  step, picked between two bounds. Low enough that every gap test of `tests/vehicles/gaps.rs` still routes through
  the gap: straight at it, the way through costs 4 cramped steps (the tile before the 2-tile-deep building line, its
  two, the tile after), 120 + 4c, against 158 round the end of the line with none, so the gap wins while c ≤ 9 (at 10
  the path goes round). High enough that a lane one tile off a wall beats the tiles along it over any run of 2 or
  more: stepping out and back costs two diagonals, 8 more than two straight steps, against 5 a cramped step. A group
  shares a path field only among units that need the same room (`nav::serve`).

**5.4 Smoothing and line of sight.** `nav::los(class, half, a, b)`: walk the tiles the segment crosses
(Amanatides–Woo) and slab-test the segment against each blocked tile in their 3×3 neighbourhoods, inflated by `half`.
Exact for boxes up to one tile. Smoothing is greedy string-pulling: from an anchor, keep the farthest tile centre
with LOS. Waypoints are tile centres, plus the exact start and goal, which leaves `32 − half` su of corner clearance.

**5.5 Requests and budget.** `PathState::Wanted { since }` on the unit; each tick 5c sorts requests by `(since, id)`
and serves them until `Paths::path_budget` = 32 000 node expansions is spent *(tunable)*. A job starts while budget
remains and always finishes, so every request is served within bounded time. Units waiting for a path stand still.
- **Group orders**: when at least `Paths::group_field_min` = 4 requests share an `OrderGroup`, nav class and component, run
  **one** Dijkstra from the group's anchor tile (same code, `h = 0`), and give each member the parent chain from its
  own tile, smoothed, with its own destination (6.4) as the last waypoint. The field is scratch, dropped in the same
  tick. The anchor is the click's tile, and only requests whose goal the anchor tile's centre sees (for the
  unit's box) count and share the field; the others plan alone with A\*. With the magic box a destination is the
  unit's place in the group's shape, which can lie behind an obstacle from the click (on the near side of a wall
  the click is beyond, say), and the way through the anchor would be a detour. A converging group has every goal on
  the anchor's tile, and a group moved over open ground sees all of its goals, so both still cost one field.
- **The field reaches only as far as the group stands** (`Search::field_to`). The search from the anchor heads
  for the bounding rectangle of the members' tiles (the heuristic is the octile distance to it, which is
  consistent, so an expanded tile has its final cost and parent) and stops when every member's tile is expanded.
  The paths cost what the whole field's would. A group standing together pays for the tiles between itself and
  the anchor, not for the map: the two 250-unit orders of the perf test cost 9 000 expansions each, where the whole
  field is 62 000, and both fit into one tick's budget. Units of an AttackMove group that resume together
  after a fight don't cost a field over the whole map (0.7 ms at worst in a 250 v 250 battle).
  Members scattered all over the map still cost the whole field, the bound of 5.8.
- **The members share their smoothing** (`nav::serve::smooth_shared`). The paths of a field are chains of one
  tree, so from a tile on two members walk the same tiles, and the waypoint that follows a tile's centre depends
  on that chain alone while the member's own goal is out of sight. It is found once per tile for the whole group.
  The waypoints are exactly those of `smooth`.
- The budget counts expansions, never time, so it is deterministic: a job
  starts while budget remains and always finishes, and a field is one job.
- **A tracked unit's path has its corners checked** with its Silhouette as it is served (6.12, tight spots;
  `paths::serve`, `movement::tight_route`). A corner no manoeuvre gets it round is closed to it: the tile its path is
  anchored on there (`NavGrid::tile_of`) is avoided, as the request's own avoid tiles are, and the route is searched
  again, up to 8 corners closed (`MAX_CLOSED`, a technical bound), outside the budget. With no route left it stops
  short: its first path ends a Silhouette's length short of the first corner closed, measured back along it. The
  path's end is no corner: a unit is sent where it can't turn out forwards when that is where it was told to go.
- **Limit**: a member whose goal the anchor can't see plans alone, within the budget. A group ordered into
  cluttered ground, where the anchor sees few of the goals, is therefore pathed over several ticks, not in the
  tick of the order (the last case `nav_perf` prints: 4 of 200 served in the first tick on its bad-case map).

**5.6 Repath policy.** Per order leg, `repaths_left = MAX_REPATHS` (3). Every counted
repath waits `Movement::repath_waits` (0.5, 1 and 2 s: 16, 32 and 64 ticks) since the unit became stuck or since the
repath before
(`Mover::last_repath`), whichever is later.

| Trigger | Check | Counts against the cap |
|---|---|---|
| Stuck (6.5) | every tick, cheap | yes; with none left, `Failed` 1.5 s (48 ticks) after the last one |
| The owner's knowledge version changed (`PlayerKnowledge::version`; `nav_version` for a unit without an owner) | once, on the unit's stagger tick: LOS along the remaining path on the owner's known grid; repath only if a segment is now blocked. This is the re-route on discovery: the unit plans again within 0.25 s (8 ticks) of its owner seeing an obstacle on its way | no (bounded by how often the knowledge changes) |
| Chase target moved | on the stagger tick (`paths::chase_check`): with a clear line for its box, the unit's path becomes the one leg straight to the target, no search; without one, a new plan once the target is farther than `max(1 GU, 25 % of the distance)` from `planned_target`, at most every 0.5 s (`Paths::chase_replan_ticks`, 16 ticks) | no (rate-limited) |
| Lost LOS to the steering waypoint | on the stagger tick, after being pushed off the path by sidesteps, and only when a stuck repath is due (the schedule below) | yes |

Stagger tick: `(tick + id) % Movement::stagger == 0`, `stagger` being 0.25 s (8 ticks). While a chaser has LOS to its
target it steers straight at it with no path.

**Object goals.** A path to an object is planned to the point nearest its centre that the unit can stand on
(`nav::reachable_point`, as for an unreachable point, 6.4): for a structure or a map resource, whose own tiles are
blocked, that is right at its wall, within proximity. Of the points equally near its centre (the middles of a square
structure's sides), the one nearest where the path starts (`nav::reachable_point_from`): the unit makes for the side
that faces it. A box over a tile wide, whose point 6.4 doesn't make exact, makes for the centre of the tile whose
centre is nearest the point of the object's shape nearest where its path starts (`Shape::nearest_point`), of those as
near the one nearest where its path starts: it makes for the part of the object nearest it, a long building's short
side too, though the middles of the long sides lie nearer the centre. `planned_target` notes where the object's centre
was. The unit
has `Arrived` when the gap between its shape and the object's is within the goal's `reach` (checked before it
moves); at the end of its path if the object is still where the path was planned to (the nearest point it can
reach); or by rule 1 of 6.5. At the end of a path to an object that has moved on, it plans
again (not counted). An object that is gone ends the move `TargetLost`.

Timing as the design words it (`systems/controls/command_behaviors.md > MovingToLocation > Failure`). A unit is
**stuck** when 1.5 s has passed without progress (`Movement::stuck_ticks`, 48 ticks; `Mover::is_stuck`; nothing restarts
that clock but progress). A stuck unit waits 0.5 s and tries another route, waits 1 s and tries again, waits 2 s and
tries a third time; if it is still stuck 1.5 s after the third attempt, it gives up (`Mover::recovery_due`). So a unit
that never gets on repaths 64, 96 and 160 ticks after its last progress and fails at 208 ticks
(`Movement::give_up_ticks()`, 6.5 s: the design's figure of about 7 s). A unit that gets on after a repath is stuck
again 1.5 s after its last progress, and its next wait runs from then. A unit blocked for less than 1.5 s never
repaths. A unit that lost sight of its waypoint but is still getting on slides
back by itself and keeps its repaths.

**Deviation from the leg** (`systems/controls/command_behaviors.md > MovingToLocation > Algorithm`, step 4). A unit's
leg runs from where it began (`Mover::leg_start`: the path's first point, then the unit's position each time `next`
changes) to the waypoint it heads for. Its deviation is its distance to the line through them, square to it: ahead or
behind on the line counts for nothing. Its route is the path it planned. Every tick, for every unit with a ready path
(`paths::checks::deviation_check`, in 5c before the staggered checks and the requests, on the grid the unit plans on):

1. More than `deviation_repath_gu` (1 grid unit) off its route: `Mover::deviation_repath` at once, served in the same
   tick, outside the cap. Off its route is its deviation; on its way back to it (below), its distance from its planned
   route, or from the legs still ahead of it to the point (its way back and its turns) where nearer
   (`paths::checks::from_route`).
2. Within `deviation_tolerance_su` (8 su) of the leg it is on: nothing.
3. Otherwise it rejoins its route, with no new path: the **rejoin point** is `rejoin_ahead_gu` (2 grid units) along
   the planned route past the point of it nearest the unit, at most the route's end. It is chosen once and goes into
   the path, the waypoints it passes over dropped from the path. Then:
   - **Every unit plans its way back** to it (`paths::checks::WayBack`), walkers and vehicles alike: an A\* from where
     it stands to the point on the grid it plans on, by its width and the room it needs to turn, round its avoid
     tiles, smoothed by its box: its own planner, as its path requests are (5.3, 5.4; `nav::find_path_bounded`). Units
     don't count: the grid holds the terrain and the structures its owner knows (5.2). Its waypoints go into the path
     before the point, the first leg (its rejoin leg) from where it stands, and its turns get waypoints as every
     path's do (below).
   - **The way-back test** decides whether that way is close by: it is, unless it is more than `way_back_ratio` (1.5)
     times the way the unit expects back and at least `way_back_slack_gu` (1 grid unit) longer, so up to the larger of
     the two. The way it expects is the straight line from where it stands to where it left its route, and the route
     from there to the rejoin point, along its legs (`paths::checks::along_route`). Where it left its route
     (`Rejoin::left_at`) is the point of its planned route nearest it when first found off it, noted with the
     rejoin (hashed and saved with it), kept by a rejoin chosen again, and gone with the rejoin: once the unit is back
     within the tolerance of its route past the point, or plans a new path. The way back's own length, from where the
     unit stands through its waypoints, is held to that limit. Its search gives up once the tile path would cost more
     than the limit and a diagonal step, in orthogonal steps of `step_cost` (the tile path runs between the centres of
     the tiles the unit and the point lie in, each up to half a diagonal step from them), so it costs at most that
     much, outside 5c's budget. With no way back close by (or one that would end elsewhere, or none from where it
     stands) it plans a new path at once instead, as in 1. The two numbers are placeholders (the design's).

   Then it goes on along its route. That way back is not a new route: until the unit reaches the point or plans a new
   path, the part of the route it left is kept (`Mover::rejoin`), and it is measured from that route, with the
   waypoints still ahead of its way back and of its turns, for 1. The point ends the rejoin wherever it lies
   in the path: those waypoints go before it and don't end it (`Mover::rejoin_ahead`), and the staggered check skips
   to it, no farther. Pushed more than the tolerance off the leg it is on, it chooses again. On a leg of the Reverse
   order all of this holds driven backwards (`systems/controls/commands.md > Reverse`, forward driving mirrored): the
   unit backs along its way back, its turns planned for it backing up, and never moves along its facing
   (`tests/movement_deviation.rs`).
4. Past the point (its path moved on), the unit within the tolerance of its planned route has rejoined it. One still
   off it passed over the point (a wheeled unit's waypoint inside its turning circle, which no turn reaches and which
   gets no turn waypoints, below): it heads for its next waypoint as planned and chooses no other point on that leg,
   keeping 1 and planning a new path if terrain or a structure crosses the line from its centre to that waypoint.
   Placeholder (not in the design: a rejoin point the unit can't reach; choosing again would choose another it can't
   reach, over and over, while its turn takes it off its leg).

**Turn waypoints** (`systems/controls/command_behaviors.md > MovingToLocation > Algorithm`, step 4: each locomotion
type's own pathing; `movement::turns`). A wheeled or tracked unit's own turning would take it off the leg it is on at
every corner, and off a leg handed it that points away from its facing. So where it begins a turn, waypoints along the
arc its steering drives go into its path, from where it stands and the way it heads until it heads for the waypoint
after the turn: in place of the corner's at a corner of its path (a planned one, a way's, a rejoin's or a group
member's alike), before the leg's waypoint on a leg handed it (a new path, a detour, a rejoin leg, a staggered check's
cut). Not on a cut past the last waypoint of a turn under way and no farther: that turn turns the unit onto the leg
already, and a turn begun again there would end where the one cut short did, over and over. The path searches plan as
ever. The waypoints are its route: the deviation check, the rejoin and `Mover::planned_route` measure against them, but
for those before a rejoin point, which go with its way back (5.6); the staggered check skips none of them but the last
(steering across the arc, the unit's turning would take it off the leg it cut); a chase counts them as the one corner
they stand in for, or as none on a turn onto a leg (`Mover::planned_left`: Pursuit braking on the last leg as
planned). The arcs are 6.11's and 6.12's, on a leg of the Reverse order those the unit backs along, by its own law
in reverse the whole way; the spacing: each chord between two waypoints, the first from where the turn begins, strays
from the arc by at most `turn_sagitta_su` (2 su, a quarter of the tolerance), so on a radius `r` the arc between two
turns by at most `2 × acos(1 − 2 ÷ r)`, the turns between them even, the last where it heads for the waypoint after
the turn. A turn
waypoint is passed within two steps, not one: heading straight for it from nearer, the unit would turn by less than its
tick's turn and fall behind the arc. The arc must be clear: the unit's Silhouette meets no blocked tile of its grid
along it (the corner choice's test), nor its box the line from the arc's end to the next waypoint.
`MoveCounters::turn_waypoints` counts, by movement model, the turns at corners given waypoints where the unit first
tried them, those given them later along the leg, those blocked, and those onto a leg: one handed it, and apart, one
its steering cut short from where it stands (`turns::handed`).

A path a deviation asks for keeps the stuck clock as it is (`Mover::keeps_clock`: `best_remaining` and
`last_progress` stay), so that a unit jammed in a crowd, which strays and plans again and again, doesn't count its
jostles on each new path as progress (6.5). While the unit follows such a path it is marked (`Mover::strayed`): it
planned again for straying, not for a way blocked, and an AttackMove keeps its PathReference
(`docs/architecture/behaviours.md`). A way a behaviour handed the unit is checked the same. Air units have no
grid and one leg to their goal, and a unit still in an exit doorway stands on its building's tiles: both are left
out. The rule applies to every unit. The stuck clock's re-route stays for the unit within the tolerance.
`MoveCounters::deviations` counts, by movement model, the new paths beyond 1 grid unit, those with the line cut, and
the rejoins.

**5.7 Dynamic obstacles.** A building placed or removed sets a dirty flag; 5b rebuilds grids and components in full
(65k tiles, about 1 ms, and rare). Units are never in the NavGrid. Stationary units reach the search only
through `avoid_tiles`.

With path knowledge one death can change five sets of grids (the true ones and four players'), so a
rebuild is cheap: a grid keeps its terrain's part and is stamped again with the footprints
(`NavGrid::restamp`), and the components are labelled by runs of free tiles with a union-find, which gives the
same labels as the flood fill (first tiles in row-major order). The true grids are rebuilt in 5b, and again after
a death in 5e. Each player's known grids are rebuilt at the end of the tick, when the set of footprints it knows
changed, so at most once per player and tick; a map resource seen for the first time changes nothing (the same
footprint, remembered instead of assumed). During a tick a player's grids are those of the end of the tick
before: an own structure placed by a command joins them at the end of its tick. **Measured**
(`tests/nav_perf/`, release, 256 × 256): one grid restamped in 0.17 ms on the bad-case map of 5.8 (a full build takes
1.4 ms); with 4 players, 412 units (400 on the move) and 160 patches, the tick in which ten
Generators go in sight of all four players rebuilds 5 sets of grids and takes 1.0 ms in all, the worst tick of
the units' path checks after it 1.3 ms, against 0.27 ms for the ticks before.

**5.8 Performance.** Measured with a throwaway benchmark (not in the repo: this exact A\* on 256×256,
10 % random obstacles plus six map-high walls with one gap each, a deliberately bad case):

| Case | Expansions | Time (opt 3 / dev profile) |
|---|---|---|
| Open map, corner to corner | 256 | 19 µs / 26 µs |
| Pairs within 30 tiles | 2 200 avg | 160 µs / 190 µs |
| Random pairs, avg path 270 tiles | 15 000 avg, 49 000 max | 1.4 ms / 1.8 ms |
| Full Dijkstra field | 65 536 | 3.0 ms / 3.5 ms |
| Unreachable goal without the component check | 65 531 | 6.1 ms / 7.2 ms |

About 70–120 ns per expansion. Consequences: a 200-unit group order costs one field (3 ms), not 200 searches
(up to 280 ms); the component check is mandatory; a hierarchy is not needed at 256².
**Targets** (release, 500 moving units, 256×256): movement phase ≤ 1 ms; path serving ≤ 3 ms in a normal tick and
≤ 8 ms worst (budget plus one field); a group order of any size is pathed in the tick it is issued; whole sim tick
≤ 10 ms worst, leaving 3× fast-forward (a tick is 31.25 ms at 32 a second). Tests assert the deterministic counters,
not wall time.
**Measured** (`crates/sim/tests/movement_perf.rs`, release, two armies of 250 crossing a 256×256 map):
the whole sim tick takes 0.19 ms on average and 0.64 ms at worst with 450 or more units moving (2.7 sweeps and 5.9
box tests per unit and tick); the tick of a 250-unit group order (one field, 62 000 expansions, 250 smoothed paths)
takes 6 to 10 ms.
**Measured with the crowd and nav rules** (the same test, and `behaviours_perf.rs`):

| Case | Measured |
|---|---|
| Group orders of the two armies of 250 | 5.9 ms, both in one tick (18 700 expansions) |
| Whole tick, 450 or more of 500 units moving, the armies crossing | 0.40 ms mean, 0.79 ms worst |
| 500 units attack-moving, up to the first shot | 0.33 ms mean, 0.38 ms worst |
| 250 v 250 AttackMove battle | 0.28 ms mean, 0.67 ms worst (940 expansions) |
| The winners going on | 0.07 ms worst |

Lane seeking (6.3) costs the crossing armies 10 % of their tick: each unit looks through the cells ahead of it for
units coming its way. The cells' marks (6.1) keep that to one look at a few cells for a unit that has nobody to
pass, and the grid's hot path doesn't call `floor`.

## 6. Collision and steering

**6.1 Layers.** One spatial grid per `Domain`, cell = one tile, a unit listed in every cell its box overlaps.
Ground: hard, vs ground units and the NavGrid of its class. Underground: its own layer. Air: no hard
collision; soft separation is a velocity bias inside SeparationRadius (6.10). A filter
`blocks(mover, other) -> bool` is the single place for exceptions.
Two exceptions, both read off the two bodies, no pair state: two
Drones on a Gather job don't block each other; and two units whose boxes already overlap as the mover's turn
begins ignore each other until they are apart, with no push-apart (`docs/architecture/movement-and-collision.md > Movement and collision >
Collision exceptions`).
 A third, read off the mover's body alone: while a crusher's move crushes, its
crushable enemies don't block it, and it kills those it overlaps or sweeps (6.13).
A cell also notes the **kinds** of unit listed in it since the grid was built: the 45° sector of each
one's heading, and whether it yields (`Body::kinds`, `Layer::near_any`). A mark is never taken back within the
tick, so it means "maybe": lane seeking (6.3) asks the marks first and looks at the bodies only where a unit
coming its way, or an idle unit that would make way, may be. And `NavGrid::open_around` says whether a tile and
its eight neighbours are free of solid tiles: there a unit's box and its step are clear of the tiles without a
look at them.

**6.2 Steering target.** The farthest path waypoint with LOS, advanced on the stagger tick; a waypoint is never
required to be touched. This keeps a group's lateral spread through corridors instead of funnelling every unit
through the same tile centres. The stagger tick scans forward from the current waypoint (at most 8), and
every tick a waypoint within one step is passed, so a unit rounds a corner without stopping on it. A unit that
strays from its leg is checked every tick, not on the stagger: it rejoins its route at the point 2 grid units along
it past the point nearest it by a way back it plans, if one is close by, or plans again (5.6, deviation
from the leg; `systems/controls/command_behaviors.md > MovingToLocation > Algorithm`).

**6.3 One unit's step.** `step = max_speed × speed_factor`; `d` = vector to the steering target, clamped to `step`.
- **Arrival**: if the distance to the final goal is ≤ `step`, set `pos = goal` exactly and stop. The arrival
  radius is one tick of travel by construction, so overshoot is impossible. A finite-deceleration model starts
  braking at `v² / (2 · decel) + v`. DragMovement's `step` is its approach speed (6.7), which falls to
  the distance itself next to the goal: the same rule lands it.
- **Lane seeking** (`World::lane`, `World::lane_step`), before the sweep. In two dense groups that meet head-on,
  both groups are moving, so nobody yields, and the rules below only act on contact, one blocker at a time. A unit
  therefore looks ahead for the units it has to pass and steps towards a lane between them, as pedestrians do:
  - **Whom it has to pass**: units within 4 of its own lengths ahead (`Movement::lane_look`; 108 su for a Peacekeeper)
    and nearer than the end of its way, that are **oncoming** (heading against its own by more than 120°, by where
    they are going, `Body::heading`, not by their latest step; moving or jammed), or **idle units that yield to
    it** (6.6). The object it heads for doesn't count, nor do units beyond its goal: units converging on one
    point aren't in each other's way.
  - **Lanes**: each such unit bars a range of sideways shifts of the mover, those at which the two boxes would
    meet, plus `Movement::lane_margin_su` = 2 su of clearance. With the lanes that hang together around the unit:
    a **clear lane** within 3 of its widths (`Movement::lane_reach`) is taken, the nearer side, and on a tie (4 su) its
    `avoid_side`, so head-on units still pass on the Right. With **none within reach** (a dense group ahead) it
    takes the middle of the widest gap between two neighbouring lanes, a nearer gap before a slightly wider one
    (`Movement::lane_near`).
  - **The step**: forward and sideways at once, at most 45° off its way; if that isn't free, sideways alone,
    which counts as blocked like a step along a face. If neither is free, the rules below apply. The side taken
    becomes its `avoid_side`. A walker (`systems/units.md > StrideMovement`) lanes a stride at a time: where the
    forward and sideways step is free, its stride aims a whole stride ahead and the shift across; where only the
    sideways one is, the stride goes straight across and stops on the lane, as a contact step's stride stops on the
    step's end (`movement/follow.rs`), and the unit walks on from there.
  - **Why dense groups get through**: the units of both groups aim at the gaps of the other, so the groups mesh
    like combs. The gaps are too narrow at first (13 su for 27 su units), but the units on the outside find a
    clear lane and move out, the gaps next to them widen, their neighbours centre themselves again, and the comb
    spreads until every lane is clear. Collision stays hard throughout: every step is committed through
    `World::is_free` like any other.
  - **Deterministic**: the lanes are sorted by their bounds, then by body index (bodies are in id order); the
    cells are visited in a fixed order; every decision compares `f32`s made with `+ − ×` only (the heading test
    is in squares, without a root); nothing is kept between ticks except `avoid_side`, which is state already.
  - **One idle unit alone** in the way is no lane: the unit walks on and asks it to step aside (6.6).
  - **Results** (`movement_crowds.rs`): 18 v 18 Peacekeepers 40 su apart: at most 2 of 36 fail, and none 56 su apart,
    with one owner or two. Blocks of any shape and kind, gaps of 8 to 24 su, pass through each other with at most a
    fifth of the units failing (the test's bound; the sweep of 192 layouts, `crowd_sweep`, measures the share).
  - **Known limits**: in a passage too narrow for two lanes nothing changes: head-on movers fail there, by
    design. Blocks of Guards lose a few units, but never in the crossing: none of the sweep's failures
    has an oncoming unit near it. The crossing reorders a block, and its late units find their places walled
    off by the group's earlier arrivals, which don't make way, with less room between two Guards than a Guard is
    wide; stopped farther than 2 GU from their places, they give up (6.5, rule 1). Their re-route goes
    round the whole group (6.5, rule 3). What is left are places the group closes in on every side: no route
    reaches them, and nor does the design's placeholder radius of 2 GU.
- **A turn first** (`World::turn`; `movement/collide/turn.rs`): a unit whose Silhouette turns with its facing (3)
  turns before it moves, and only as far as its shape stays free (I1 and I2). The turn is tried in parts across which no
  corner moves more than `Movement::turn_try_su` (4 su), so that a corner can't pass through the tip of a unit or a tile
  between two tries; the first part that isn't free is halved `Movement::step_halvings` (5) times, and the free part is
  kept. A turn cut short is a blocked move: `Mover::momentum` is zeroed, the unit that cut it is asked to yield (6.6),
  the stuck clock runs (6.5), and the unit doesn't stand and wait: it takes its step in the shape it has
  (`follow::creep_on`), as the design has a blocked unit creep and turn clear instead of standing frozen
  (`systems/units.md > UnitCollision > Collision Response (Un-sticking)`). A vehicle's turn cut short is made as far as
  a push out of the contact frees it, the least push that frees it in any direction: sideways or ahead along what it
  is pressed against, or back off it (same section; 6.11,
  6.12); boxed in, with no push freeing it, that part of the turn isn't made. Not tried together with the move: the
  halving
  of one whole step would test only where it ends, and a long unit's corner passes through another's corner in a turn of
  20°. The move is then the sweep of the shape the turn left, with every rule below; where it meets a turned shape, the
  face it reads is the edge direction the two meet on, no axis (`space::Face`).
- Sweep the box along `d` and find the first blocker (earliest contact; tiles before units, then lowest id):
  1. **Nothing**: commit `d`.
  2. **Tile or structure**: slide. Both axis components `(d.x, 0)` and `(0, d.y)`, the larger first, each as far
     as tiles and units allow (the usual per-axis resolution).
  3. **Unit moving the same way** (`velocity · d > 0`): follow. Advance to contact and wait; no detour.
  4. **Unit stationary or oncoming**: go around it. Boxes are axis-aligned, so "sideways" is along the
     blocker's face: `d` turned 90° leans into the blocker whenever `d` isn't square to the face, and is then never
     free. `d` splits into a part straight at the face and a part along it, its lean:
     - *Glance* (the lean is at least half of `d`, squared): slide along the face, the lean alone.
     - *Leaning* (the lean is at least 30 % of `d`): go around on the side the unit leans to, by the **contact
       step** that way (below). Never a step back along the face. The side taken becomes `avoid_side`. The unit's own step along the face can drop its lean below 30 %, and head-on with
       the other `avoid_side` would then step it straight back, for good (a unit pressed against an idle Guard by the
       crossing lanes of two magic-box groups).
     - *Head-on*: the **contact step** towards `avoid_side`. `avoid_side` starts **Right** for everyone on every
       leg, so head-on units pass like traffic with no randomness. Switch side only if the step that way can't
       begin and `avoid_until` has passed; a switch commits for 1 s (`Movement::avoid_commit_ticks`, 32 ticks; no
       left-right flutter). A blocker that itself moves along its face is passed *behind*: once `avoid_until` has
       passed, the
       side switches to the one the blocker comes from. Otherwise an eastbound unit and a crossing or
       side-stepping one would walk side by side to the map's edge.
     - **The near side, for a unit with momentum at a blocker that stands**: it takes the side of the blocker's middle
       it is on, the shorter way, whatever its lean; `avoid_side` decides only dead in the middle; if that side is shut
       it takes the other and commits for 1 s (32 ticks). Otherwise a gatherer would step to and fro in front of an
       enemy's
       Drone parked on its line, for good: its target lay so close behind the Drone that every step aside turned its
       lean back across the face. Seen from the blocker's middle the side never changes. It is for units with momentum
       only: one that stops within the tick loses a few steps by the lean rule, while one with momentum would lose all
       its speed at every turn and deliver one load a minute. With the near side it delivers 9 or more where the free
       strip gives 12, wherever the Drone is parked (`tests/gathering_pass_through.rs`).
     - **The contact step** (`systems/units.md > UnitCollision > Ground Collision`; `movement/collide/contact.rs`): for
       infantry, hover vehicles and tracked vehicles the step is straight sideways, 90° to its heading, and as long as
       the unit's own width across its heading, enough to leave its lane. Which step a base takes is data on its def
       (`UnitBaseDef::contact_step`): `Sideways` for the bases the design names and for the Mech and for the DrillUnit;
       `Diagonal`, `d` turned 45° (which gets the unit on, else one tick's step along the face), for the air bases
       alone, which ground collision never reaches (the WheeledVehicle turns and grazes instead: `Graze`, 6.11). The
       technical decisions, each the simplest predictable rule:
       - **Straight sideways is along the blocker's face**, as every sidestep here: for a unit that meets the face
         squarely that is 90° to its heading; the quarter turn of a leaning heading leans into the blocker on one
         side and is never free there. **Its own width** is its box's extent along that face. At a
         turned shape the face is the edge direction the two meet on: the glance and the lean follow it, and
         so does the contact step of a turned Silhouette (the Hand of Heaven's, a TrackedVehicle's):
         straight along the face, by the turned shape's own extent along it (`StepAside::end`), which is its width
         where the face lies across its heading. A box's stays along the axis of the face.
       - **Over several ticks** (`Mover::step_aside`: the axis, and the coordinate the step ends on, fixed when it
         begins; hashed and saved only while set). Each tick the unit moves its speed towards that coordinate,
         the last part exactly onto it, and nothing else: no step forward and no lane seeking, even if the way
         ahead comes free meanwhile. An Agent takes 6 ticks over its 41 su, a Peacekeeper 4 over its 27 in its
         strides (`tests/stride.rs`). A unit with momentum thrusts towards each part (6.7) and has made the step
         once it is on the coordinate or past it.
       - **It begins only if its first part is wholly free**, as every candidate of this rule; else that side is
         shut, and the sides are tried in order (Right first, the other once `avoid_until` has passed).
       - **Partly blocked, it ends there**: a part that isn't wholly free is taken as far as tiles and units allow,
         and the step is over. From the next tick the unit steers as ever, and a contact begins a new step.
       - **It is a step aside**: it doesn't get the unit on, `blocked_ticks` counts its
         ticks (rule 5; not for a unit with momentum that moves), and the stuck clock runs (6.5). The unit still
         in the way ahead, if there is one, stays the unit's blocker for the stuck rules, and is asked to yield
         (6.6).
       - **A step commits its side** for 1 s (`Movement::avoid_commit_ticks`, 32 ticks), as a switch of sides does: it
         becomes `avoid_side`, and until
         `avoid_until` the unit takes its next step to the same side whatever its lean (the design has it go right first
         and switch sides after 1 s). A step of a whole width can leave the unit just short of clear of a blocker that
         stands a little to that side, leaning back the way it came; by its lean it would then step straight back, to
         and
         fro for good (a Guard between two of its firing line). A step that began is finished whatever `avoid_until`
         says.
       - **At a blocker that stands, the near side** (the rule above for units with momentum, here for every base that
         takes the contact step, for the reason given there: seen from the
         blocker's middle the side never changes as the unit steps). `avoid_side`, Right at first, decides dead
         in the middle. At a blocker that moves the sides are chosen by the lean, `avoid_side` head-on,
         the pass behind.
       - **Why the near side**, measured against the other choices of side at a standing blocker (the Agents' 30
         layouts, each with the commitment): the lean when the unit leans and Right first head-on leaves the hatch
         locked up at 1 grid unit to its side, and so does the lean with the near side head-on; the near side
         throughout, or when the unit leans, doesn't. Without the commitment some layouts have an Agent a minute
         without a load.
       - **What it costs**: units that converge on an occupied point, or crowd a doorway or a patch's face, step a whole
         width round the unit in their way, and settle later and elsewhere than a shuffle would; a unit stopped by a
         standing unit beside the thing it heads for goes round on its near side even where that leads away from it.
       - **A worker on its site** (`orders/build.rs`: a worker held up by a blocker on its way, already overlapping the
         footprint, begins deploying where it stands): beginning a contact step there counts as stopped, since the step
         would take it off the footprint.
     Every candidate is taken only if it is wholly free.
  5. **All fail**: advance to contact or stay; `blocked_ticks += 1`. A whole step along a face (no
     progress) counts as blocked too, so units dancing in a corridor count as stationary after `Movement::jammed_ticks`
     (0.75 s, 24 ticks).
- Rotations use constants (`(x, y) → (−y, x)`, and `(x − y, x + y) × FRAC_1_SQRT_2` for the `Diagonal` step), no
  trigonometry. Facing follows the path direction, not the sidestep, turning by at most TurnRate; when the turn
  completes within the tick, velocity is `d` itself. TurnRate is one budget per tick: the aim in
  phase 5e turns a unit only by what this turn left of it (`movement::Turns`), so a unit that moved never turns more
  than its TurnRate in a tick. Other movement models replace only this desired-direction-to-velocity-and-facing step;
  path following and collision stay shared. For a unit with momentum a step aside (along the face, or across to a lane:
  `Moved::aside`) isn't blocked while the unit moves: it needs many more ticks than the others for it, and
  would count as jammed, and as arrived behind an occupied target (6.5 rule 1), just as it gets round.
- A unit counts as **stationary** for others when its locomotion is Stationary or
  `blocked_ticks ≥ Movement::jammed_ticks`.
- A unit with `goal = None` moves only by its own sidestep for a blocked unit of its owner (6.6); nothing
  pushes it. And by braking off its momentum (6.7), or off a unit it overlaps (6.8).
- **No overlap by construction, in floats.** A position is committed only if it passes the overlap predicates
  of I1 and I2 against the tiles and every unit where it stands now (`World::is_free`); a candidate that fails by a
  rounding corner case is dropped and the unit stays. The sweep works on the same differences as the predicate
  (`a − b` against `half_a + half_b`), and an assigned contact that rounds to the inside is moved away float by
  float (`space::resting`).

**6.4 Group destinations: the magic box.**
(`systems/controls/commands.md > Group Destinations (Magic Box)`). At command application (phase 4), a location
order (Move to a point, AttackMove, Patrol) to more than one unit gives each unit its own destination
(`Order::slot`, `orders/destinations.rs`):
- The **box** is the bounding rectangle of the units' full Silhouettes, their collision boxes. The **group's centre** is the box's centre, so a group arrives centred on the click.
- **Click inside the box, edges included: converge.** Every unit goes to the click itself (`slot = None`), and those
  the crowd blocks stop by 6.5 rule 1: within 3 GU of the click behind units that won't
  move, which the members that arrived before them are (they don't yield to their own group order, 6.6). A unit
  shut out farther than that re-routes and gives up. A group in a line has a box as high as its units, so a click
  on or between them converges it.
- **Click outside: keep the arrangement.** Every unit goes to its position plus the vector from the box's centre to
  the click, so the group arrives in the shape it had.
- **No formation movement**: each unit goes at its own speed, and a mixed group strings out.
- **Resolved at the click**: the destinations are computed once, as the command applies,
  queued or not, and each unit keeps its own in its order (`Order::slot`). A unit starts a queued leg alone, when
  its earlier orders are done, and nothing recomputes its destination then: as a group of one it would converge on
  the click. So the shape appears at every destination, a unit that falls short of a spot still heads for its own
  spot on the next leg, and a member that dies on the way moves nobody's spot.
- **Shift-queued orders: the box at the planned ends** (`destinations::planned_end`). Under a queued order a unit
  counts, for the box and its offset, from where its earlier orders leave it: the destination of its last order that
  moves it, the current one included, if that order ends at a known location (a Move to a point or an AttackMove: its
  own spot, or the click it converges on). Stop and Hold move nobody, so the order before them decides. If no order
  moves the unit, or the last one ends somewhere unknown (an Attack or a Move to an object; a Patrol, which never
  completes), its current position stands in, the design's fallback. The silhouettes are put at these positions. So a
  move far north and then back brings a line back as the line; and after a queued converge the box is one silhouette
  around the converge point, so the next queued click outside it sends every unit to that click, and the blob moves on
  as a blob. A destination is still made reachable from the unit's current position (its component).
- **Unreachable destinations** (the design confirms this: the reachable point nearest the target): a
  destination beyond the map's edge is clamped so that the unit's box lies inside the map. A destination the unit
  can't stand on (a blocked tile, a box not clear of one, another component) moves to the nearest point it can stand
  on (`nav::reachable_point`): in rings of tiles outward from it, the point of each tile of the unit's component
  nearest to it where the box is clear, ties by tile index; exact for boxes up to a tile wide. That is 5.3's
  retargeting with points for tile centres, so a group that meets a cliff lines up along its edge instead of piling
  onto tile centres. It never searches. Air units are only clamped to the map.
- A single unit has no box: it goes to the click (`slot = None`).
- **Paths**: the group shares one field anchored on the click's tile; a member whose destination the anchor can't
  see plans alone (5.5).
- The box has no size limit (TBD in the design): a widely scattered selection mostly converges.

**6.5 Stuck detection and recovery.** Progress is measured against the unit's plan
(`systems/controls/command_behaviors.md > MovingToLocation > Failure`): advancing along it, or completing a step of
it. Advancing is the remaining length along the planned path beating `best_remaining`, the best so far, by half the
step the plan expects where the unit is: on a planned creep (6.11, 6.12; `Mover::creep_end`) the creep's step,
elsewhere the unit's. A planned turn in place, a tracked unit's spin at rest on its path (6.12) or a planned creep, is
a step of the plan: its heading coming round toward the heading the plan gives is progress, the least angle between
them kept best-so-far (`Mover::best_turn`, measured afresh on a new path and toward another waypoint, a first measure
being no progress) and beaten by half the turn the plan expects in a tick (`stuck::turn_gained`), so a unit that turns
back and forth gains nothing and runs out its clock. Only its plan's own steps count: a turn it didn't foresee, a
creep the unit meets on its way, is no progress, and a jam of vehicles, which never yield to each other, is stuck,
re-routes and gives up (a repath plans the creep from where the unit stands, 6.11). Following a slower unit is
progress. Towards an object that is moving (a unit that moved this tick or the last), progress is moving forward at all:
the object may be as fast as the unit, and the path is re-aimed as it moves, so its length says nothing; towards an
object at rest it is the remaining path length, measured afresh from when it came to rest. A unit is **stuck** after
`Movement::stuck_ticks` = 1.5 s (48 ticks) without it. Then, in order:
1. **Occupied target** (`systems/controls/command_behaviors.md > MovingToLocation > Occupied target location`): the goal
   is a point, or an object (from the unit's centre to its shape, as Range is: `systems/controls/command_behaviors.md >
   MovingToObject > Blocked near the target`), within `Movement::occupied_arrival_gu` = 3 GU, and the unit in the way is
   stationary and won't move for this unit → `Arrived`, with no repath. **Yielding comes first**: a blocker that yields
   to this unit (6.6) has been asked to step aside, so the rule is for blockers that stay: units that arrived with its
   own group order, units on Hold, busy units, enemies, units that can't move, and a yielding unit that found no room.
   **Timing**: this rule alone doesn't wait for the stuck clock when the blocker has no goal of its own (it will never
   move on): the unit has arrived once it found no way forward for `Movement::jammed_ticks` = 0.75 s (24 ticks) in a
   row. Behind a
   stationary unit that has a goal (jammed for now) it applies when the unit is stuck, 0.5 s (16 ticks) before the first
   repath. A unit
   shut out farther than that from its destination re-routes and fails, a unit walled out of its magic-box spot by its
   own group included (the design). For an object goal the rule is the same, the radius measured as the gap between the
   unit's shape and the object's (and the design's blocked-near-the-target case; the same 3 GU). What `Arrived` then
   means is the behaviour's: a static target completes the order, a followed unit is waited for where the follower
   stands, until it moves. **Not on a leg that presses on** (`Mover::presses_on`; `factions/syndicate/units/agent.md >
   Gathering > Gathering rules`; its rule for waiting at the hatch: an Agent waits only once within reach of the hatch,
   until then never counts as arrived and keeps moving toward it, steering round whatever is in its way, exempt from the
   blocked-near-the-target rule, and waits as long as it takes without giving up).
   - **A property of one leg**: the behaviour sets it after `Mover::go_to` (`Mover::press_on`), and the next leg
     begins without it. Only the Gather job's leg back to a hatch sets it (`orders::gather::legs::return_leg`): an
     Agent's leg to its patch, a Drone's and a Recruit's legs, and every other order's moves don't. It is
     hashed and saved only while set.
   - **Such a unit goes on by the rules below**: it steers (6.3), looks for another route three times on the
     schedule of rule 3, and fails by rule 4, 208 ticks after its last progress. The behaviour then begins the leg
     again **in the next tick**, for the point nearest to where the Agent stands by then within reach of the hatch,
     for ever. (The wait of `tuning::gathering::Gathering::leg_retry_ticks` = 2 s (64 ticks) of standing is for a leg
     that
     reached the end of its path out of reach or found no path, a hatch walled off, where a leg in every tick would be a
     path request in every tick; and for the Drones' and the Recruits' legs back.)
   - **To the others it is a unit on its way**, not one at rest: jammed for `Movement::jammed_ticks` it counts as stationary
     (6.3), but it has a goal, so a unit behind it re-routes plainly first and avoids its tile only from the second
     attempt (rule 3), and it never yields (6.6).
   - **It doesn't end the jam at the hatch** (the trace is in
     `crates/sim/tests/agent_gathering/jam.rs`): the Agent that has unloaded is still in a pocket between the wall
     and the loaded Agents that press for its place, and pressing on isn't making way. Where that Agent's own legs
     shuffle it a few space units every second, the Agents blocked by it take over its progress clock (the rule
     above: waiting behind a unit that is getting on), are never stuck, and stand on one leg without limit.
2. **Queueing**: a unit chasing the target its attack engages, blocked by a stationary unit of its owner whose
   attack engages the same target → no path request (`movement::stuck::queues_behind`). The check is a few comparisons,
   so it runs every tick the unit is blocked, not on the stagger tick. It fails as any stuck unit does (rule 4) once it
   has
   no attempt left. **It goes round the row** (`systems/units.md > UnitCollision > Ground Collision`: moving units
   pathfind around occupied space). A unit that only waited would stand out of range
   for as long as the target lived, with open ground on both sides (the last of four Peacekeepers behind their owner's
   firing line on a building). The units of a firing line each stop in the tick their attack reaches the target, so
   they stand a fraction of a step out of line, and the unit behind them steps to and fro in the pocket between two of
   them: rule 4 (6.3) goes round one blocker and keeps no memory. A repath can't help: the row is in no grid, and an
   avoid tile is a
   tile wide where the units in the way stand a fraction of a tile from the unit, often in its own tile.
   - **The detour** (`movement/round.rs`): the *row* is the unit in the way and every unit standing for good
     (stationary, no goal of its own) that is nearer to one of the row than the moving unit is wide; its *box* is
     their bounding box grown by the unit's half extents and 2 su (`Movement::row_clearance_su`). The detour goes straight
     out of the box by a side and round it, from corner to corner, to an end of the *front*: the side that faces
     the target. Of the ways whose legs are clear of blocked tiles and of the row's own units the shortest is
     taken; a leg is clear of a round unit of the row, for a round unit going round, while it keeps their centres their
     two radii apart (`round::clearance`): two round units touching at a slant overlap as boxes, and a box sweep
     would find the way out shut wherever the unit stands against the row at a slant. Its waypoints go in front of
     what is left of the path (`Mover::go_round`), and `Mover::detour_end` keeps the staggered check (5.6) from
     skipping them: the tiles show nothing of what they lead round.
   - **Attempts**: it counts against the leg's `Movement::max_repaths` and waits like a repath, but asks for no path. It is
     due when the unit is stuck and its wait is over (rule 3's schedule), or already after `Movement::jammed_ticks` without
     a way forward behind a unit that has no goal (it stands in range, and won't move on). The second counted
     attempt takes the front's other end. An attempt after **a lost race** is free: the unit now in the way
     moved after this unit's last attempt (`Body::moved`), so it took the place the unit went for. Each lost
     race is a unit that found its place, so there are at most as many as units.
   - **No way round** (a corridor, a passage the row fills), or no attempt left: the normal **Failure** rule applies
     (`systems/controls/command_behaviors.md > AttackingObject > Blocked by its own side`). An attempt that finds no way
     round counts all the same. Once none is left the unit gives up, still stuck 1.5 s (48 ticks) after its last
     attempt (rule
     4): 168 ticks after it was blocked behind a unit with no goal (attempts after 24, 56 and 120), 208 (6.5 s) after
     its
     last progress otherwise (5.6; the grace below adds up to 16). Meanwhile it steers as any blocked unit (6.3),
     sidesteps included. The behaviour then gives the target up (`systems/controls/command_behaviors.md >
     AttackingObject > Failure`): an Attack completes, and the unit, idle, takes targets again by itself
     (`systems/controls/behaviors.md > BaseAutoTargeting > Unreachable auto-targets`). An AttackMove leaves the target
     alone for 2 s (`Orders::give_up_retry_ticks`, 64 ticks) and walks on, then takes it again
     (`orders::travel::pursue`), so in a corridor it gives up every 232 ticks and its leg never ends while the row
     stands. The failed chase counts as can't reach, and the unit walks on without turning back, which ends that
     cycle.
3. **Repath**, for a unit that doesn't queue, if `repaths_left > 0`, when its wait is over (5.6). The tile of the stationary unit in the way is added to `avoid_tiles`:
   at once if that unit has no goal; if it is on its way itself (only jammed for now), from the second repath on,
   the first being a plain retry. If the blocker stands in the unit's own tile (the start tile is never avoided),
   the neighbouring tile on the blocker's side is taken; the goal's tile is never taken. If that unit
   arrived with this unit's own group order (it won't make way, and nor will the others that did), the tiles
   of all the units that arrived with that order are added, the nearest first, up to the cap of 16
   (`stuck::avoid_group`): the new route goes round the group and comes at the unit's place from its open side,
   where a route round the one blocker led into the next.
4. Otherwise, 1.5 s (48 ticks) after the last repath → `Failed`; the behaviour stops and completes
   (`systems/controls/command_behaviors.md > Failure`).

Three refinements:
- **Waiting behind a unit that is getting on is progress.** A unit blocked by one that has a goal takes over that unit's
  `last_progress` if it is later. A queue at a choke isn't stuck while its head moves; units that block each other for
  good share a clock that stands still. Otherwise 20 units at a one-tile choke would burn their repaths waiting their
  turn
  and fail. Only the clock of a unit that has got on since its leg began is taken over (`stuck::leads`): a
  new leg sets a unit's own clock and is no progress, so a blocked unit sent again and again doesn't keep those
  behind it from looking for a way round. **What it lets through.** The first measure
  on every new path sets `best_remaining` afresh, so a unit whose legs begin again and again (a worker trying its patch,
  6.5 rule 1's pressing leg) makes half a step of "progress" on each by regaining ground it stepped back from; from its
  first such step it leads, and those blocked by it take its clock over and never look for another route (five Agents
  could stand so for five minutes). Sharing the clock only with a blocker that
  heads the same way as the unit (waiting *behind* it, not against it) doesn't pay: it leaves Agents a minute without a
  load in the hatch layouts and costs the crowds failed moves. With the contact step the hatch doesn't lock up, so the
  rule stays as it is.
- **A new path is no progress.** Its first measure only sets `best_remaining`; and nothing else restarts
  the stuck clock (5.6). Nor is walking back to where the unit had got to on its leg: the first measure on a new path
  is the lesser of where it stands and where it stood when `best_remaining` last improved on the leg (`Mover::best_at`,
  measured along the new path). A unit that stepped back (a contact step along a round blocker takes it back along its
  way) and then re-routes doesn't count its walk forward again as progress. A new leg forgets the spot.
- **Grace.** A unit due for a repath or for giving up that touches no unit in that tick (it just stepped around
  one) waits up to 0.5 s (`Movement::stuck_grace_ticks`, 16 ticks) to meet its blocker again, so that rules 1 and 3 can
  see it.

An `Arrived` or `Failed` unit is Stationary and has no goal, so it cannot oscillate; it moves again only by
a sidestep (6.6). A unit reacts to an enemy only on contact, so pathing leaks nothing about unseen units.

**6.6 Friendly yielding.** The design (`systems/units.md > UnitCollision > Ground Collision > Friendly yielding`);
the code is `movement/yielding.rs`. A lowered pop-up Laser Turret that wants to rise asks its owner's idle units over
its footprint for the same sidestep, off the footprint (`factions/syndicate/structures/laser_turret.md > Pop-up rules`;
`yielding::make_way`); a raised one is an obstacle like any structure, from the tick it starts to rise (5.7: the grids
follow). One outside its Tunnel's area, a neutral one among them, never rises, so never asks. A moving unit blocked by
an **idle** unit of its own owner asks it to make way, and the idle unit takes **one short sidestep**. Collision stays
hard: the sidestep is a real move, committed through the same predicates as every other (`World::is_free`), in the
unit's own turn of phase 5d.
- **Who yields** (`can_yield`): a unit with an owner and **no active command** (no current order, none queued; Hold
  is a command, so units on Hold never yield), without a goal, not in an attack sequence (Aiming, Firing or
  Cooldown; `AttackState::phase`), and able to move in its current mode (`Mover::can_move`: modes that only slow
  it, such as a raised Riot Shield, don't matter, and it sidesteps at that speed; **the hook** for a deployed or
  deploying Artillery Rig, which will answer `false`). Enemies and nobody's units never yield. Moving units never
  yield or swap, friendly or not: two of them head-on in a passage too narrow to pass both still end `Failed`.
- **Not within the same group order** (`yields_to`): a unit that `Arrived` under a group order doesn't yield
  to members of that order that are still arriving (`Mover::group`; a later order of either clears it). They stop
  against it by 6.5 rule 1. To every other unit of its owner it yields.
- **Requests** (`ask`, `apply`): the mover asks the first unit that blocked its way this tick (`Moved::blocker`),
  whatever it then did about it. Requests are collected while the units move, in id order, and applied when all
  have moved: the first one a unit gets wins (the lowest id that asked), and it sets `Mover::sidestep`, which is
  hashed and serialized state. The sidestep begins in the next tick. The sidestep follows the spawn rule and the
  phase order.
- **The sidestep** (`Sidestep`, `sidestep`): the unit steps at 45° to the mover's way, half across it and half
  along it, so it leaves the lane and the mover at once. Across the way it goes to the side of the mover's line it
  already stands on; within `Movement::yield_centred_su` = 4 su of that line, to the side the mover isn't going round on, so
  the two never chase each other. It goes as far as takes its box out of the mover's lane, at most
  `Movement::yield_sidestep_widths` = 1 of its own width *(placeholder, TBD in the design)* and at least 1 su, at its current
  speed, without turning (a unit of the TurnRate model turns in place; other movement models have their own). It moves
  the
  whole step if that is free, else each axis as far as tiles and units allow; a round Silhouette that runs into a
  unit instead goes up to it and on along the tangent where they touch, as far as that is free (`World::slip`): the
  part of its step along what blocks it, which between circles is no axis. Along the axes, a round unit pushed into
  the next of a row of round units along the row's line moves none of it and only passes the request down the row:
  idle units piled up in such a row in front of a doorway would hold the next unit in it for good, once the row is
  longer than the chain's depth (`tests/production/exit.rs`). Pushed dead at the middle of the unit it meets (within
  1/64 su, as the contact step's near side), where the tangent keeps nothing of the step, it stops and asks that unit
  on (below); where it can't (the chain at its depth, or a unit that doesn't yield to it), it goes on along the
  tangent to the Right of its way, by what is left of the step: the design's right first where it is dead centre
  (`systems/units.md > UnitCollision > Ground Collision`, Which side). Units pushed out of a doorway one after another,
  each the same way, line up so (a Hall's Recruits, `tests/recruitment/timing.rs`). It ends when the distance is done or
  after the time the distance takes plus `Movement::yield_wait_ticks()` = 4, and the unit **stays where it got to**: there is
  no way back. A mover still blocked then asks again.
- **Dense idle groups**: a sidestep that another idle unit of the owner blocks passes the request on to it, the same way
  and for the distance still to go, at most `Movement::yield_chain_depth` = 4 units deep (one tick per link). A unit
  that finds no room stands, counts as stationary, and is an ordinary blocker to the mover (6.5). Chaining was chosen
  over treating a blocked unit as an ordinary blocker because a unit can't walk through a tight group of its own without
  it; the depth bounds the cost.
- **Walking through a group.** A group walking through an idle group as wide as itself would shove it ahead, a few
  widths at a time, so three rules apply:
  - The movers **aim between the idle units** (lane seeking, 6.3): a group of idle units that would yield is a
    row of lanes like an oncoming group, and each mover takes the middle of a gap, or walks around the group if a
    clear lane is within 4/3 of its width (`Movement::lane_around_idle`).
  - A unit that is only **clipped** (the mover's line passes beside its box), or that stands in the way of a mover
    walking in such a lane, steps **straight across** the mover's way, with no step along it, as far as its box
    reaches into the mover's lane. The step along the way is what would do the shoving. A unit alone and squarely in
    the way still takes the 45° step.
  - The mover asks the idle units it is about to be blocked by, **within two steps**, both sides of its gap at
    once (`yielding::ask_ahead`), and not one after the other as each stops it. It is still the blocked mover
    that asks, a moment early; a request is applied like any other, the lowest id first.

  The idle block parts: with 18 movers through 18 idle Peacekeepers, its units end 43 su from their places on average
  and at most 109 su (`movement_crowds.rs`, with the bounds 60 and 140 su), and the group arrives. A unit that walks
  through an idle 5 × 5 block passes within its box without a re-route, and the farthest of the block's units ends 113
  su
  from its place, 140 su at most (`movement_yield/yielding.rs`).
- **Known limits.** A sidestep straight across the mover's way alone doesn't work: a line of movers
  facing an idle group as wide as itself has nowhere to send it (each unit steps into its neighbour's lane). With
  the movers in the gaps it works: a unit needs only a little to its side. An idle unit plugging a passage as narrow as
  itself has nowhere to step and stays an ordinary blocker.
  Swapping of two moving units is not built (rules it out).

**6.7 DragMovement.** `systems/units.md > DragMovement`, `systems/units.md > HoverVehicle`;
the code is `movement/drag.rs`. The model of the units that keep their velocity from tick to tick (`Mover::momentum`):
the Drone. It replaces only the desired-direction-to-velocity-and-facing step of 6.3.
- **The integration scheme**, fixed, once per tick and in this order:
  1. **Turn** towards the step the unit wants (below), at most TurnRate. It never stands to turn
     (`systems/combat.md > LocomotionOrientationConstraints[DragMovement]`). Three quarters of the Drone's thrust
     is forward thrust, so it faces the way it pushes: along its path in the open, along a blocker's face while
     it goes round it.
  2. **Drag**: `v ← v × keep`, `keep = (1 − 2 × DragRatio)^½` a tick (a second keeps what 16 frames of the design's
     ratio did), the ratio doubled while the tile under the unit's centre is Rugged
     (`systems/units.md > HoverVehicle > RuggedTerrain`; `systems/units.md > Which tile counts`).
  3. **Thrust**: `v ← v + a`. The thrusts a unit can make are every vector of at most
     OmniDirectionalAcceleration, plus between nothing and ForwardAcceleration along its facing; `a` is the one
     that brings `v` nearest to the velocity it wants. Steps 2 and 3 are `v ← v + a − DragRatio × v`: drag is
     taken on the velocity the tick began with, so thrust and drag balance at `(Omni + Forward) / DragRatio`, the
     design's MaxSpeed: 192 su/s (6 su a tick) for the Drone, 96 su/s on Rugged. From rest the speed is
     `6 × (1 − 0.85^(n/2))` su a tick after `n` ticks with the Drone's numbers of the design (a tick's drag keeps
     `(1 − 2 × DragRatio)^½`, DragRatio being the def's 0.075 a tick, and its thrust is scaled to balance it):
     0.47, 0.90, 1.30, …, 68 % of 6 after 14 ticks, 96 % after 40 and within 1 % after 58.
  4. **Position**: `pos ← pos + v`, as far as tiles and units allow: the whole move if it is free, else its two
     axis components one after the other (`World::shuffle`). **If the move runs into an obstacle, the blocked
     part is dropped and the velocity is set to 0** (`systems/units.md > UnitCollision > Collision Response
     (Un-sticking)`): the whole velocity, also what the unit had along the obstacle. Otherwise
     the momentum kept is the displacement made.
     - **The creep**: where 6.3's step is a slide along tiles (rule 2, `Moved::slid`), the unit thrusts towards
       the step it asked for, into the tile, and meets it, running into the wall every frame. It restarts from
       0 every tick and creeps along the wall at single-tick acceleration (0.47 su for the Drone, where it flies
       at 6) while it turns, until its way is free; then it accelerates normally.
     - **Progress**: the creep shortens the remaining path, which is what 6.5 measures, so a unit scraping free
       is never stuck and never gives up (`movement/follow/tests.rs`: 400 ticks
       along a wall, progress noted at least every 8).
     - **No obstacles**: a wall or a unit the box only touches (touching is free), a unit it passes through
       (`space::blocks`: gathering Drones, units that already overlap) and a unit it moves off (6.8).
     - A debug teleport zeroes the velocity as well.
- **What it wants**: the step that 6.3's rules give a unit without momentum, at the approach speed. The rules
  run first, as a probe (lane seeking, slide, follow, go around), and the thrust steers the velocity towards the
  step they return. If the thrust reaches it, that step is the move as it is. So the collision rules, the
  yielding requests and the stuck clock are the same for every model.
- **Braking and arrival**: the unit brakes with its omni-directional thrust against its motion, facing the way it goes.
  The **approach speed** for a remaining path length `D` is the highest speed `s` such that a step of `s` followed by
  braking in every tick (`v ← v × keep − brake`) stops within `D`; it is built from the goal backwards
  (`drag::approach_speed`), with `+ − × ÷` only. Braking therefore begins when the stopping distance reaches the
  remaining path, and within `brake / keep` of the goal the speed is the distance itself: the unit lands exactly on the
  goal at a speed one tick of braking takes away, and is at rest. The plan uses 15/16 of the thrust (`PLANNED_BRAKE`):
  the reserve absorbs the rounding of positions, which would otherwise push the unit past its goal by a rounding error.
  **Bounds for the Drone** from top speed, with its numbers of the design: it begins to brake 48 su before its goal (one
  more step, then 42 su in 20 ticks); stopped without a goal it stands within 42 su and 19 ticks, and on Rugged
  terrain within 9 su and 9 ticks (`movement/drag/tests.rs`).
- **Without a goal** (a Stop, an arrival within reach of an object, a failed move, a held base) a unit with
  momentum brakes the same way and moves meanwhile: `Locomotion::Stopping`, slower every tick. `Mover::stop` and
  `finish` leave the momentum to the movement step.
- **Braked by its behaviour** (Pursuit braking, `Mover::brake`): a chaser keeps its goal and path and steers along them
  as in any other tick, its turn waypoints included, within its model's turn law, at no more than the speed a tick's
  braking leaves it (`drag::Terms::brakes`). A FixedTurnRadiusMovement chaser can't turn as it stops: it brakes
  straight along its facing, its coast, as `engage::coast` and `engage::rests_in_arc` predict (`systems/combat.md >
  LocomotionOrientationConstraints[FixedTurnRadiusMovement]`). At rest a chaser of any model stands.
- **Reach**: an object goal, and a worker's leg, end when the unit comes within reach, at the approach speed of
  that distance; it brakes off the rest while its work has begun, and stops short of
  the object, as planned for the path's end.
- **Corners** are taken at speed: the approach speed looks at the path's whole length, not at its turns. The
  unit swings wide, or meets the wall beyond the corner and starts again from rest. Slowing for corners is
  not built.
- **Kinematic steps**: a yielding unit's sidestep (6.6), the walk out of a side doorway (the Barracks') and the
  step off an overlapped unit (6.8) are plain steps for every model, without momentum.
- **Out of a portal's energy doorway** (`factions/colonists/structures/README.md > Portals > Portal Exits (energy
  doorway)`); the code is `movement/doorway.rs::emerge`. The unit starts at the portal's centre and goes straight along
  the heading chosen at its release (`Mover::exit_heading`) until its box is clear of the footprint, by its own model: a
  Drone thrusts along the ray (`Drag::along`), its speed carried from tick to tick, and without a path brakes to land
  exactly where it comes clear; with one it keeps its speed out of the footprint and follows its path from there. It
  never leaves the ray (no lanes, no way round, no sidestep) and never comes closer to the centre; it goes up to a unit
  in its way and no farther (`World::straight`).
- **State**: `Mover::momentum`, serialized and hashed only while it isn't zero, so the states of games without
  such a unit don't change with it.

**6.8 Idle units that overlap move apart.** The design (`systems/units.md > UnitCollision > Units
that already overlap > Idle units push apart`); the code is `movement/separate.rs`. A unit that yields (6.6: no
command at all) and is at rest, whose box overlaps another unit's of its layer, moves off it in its own turn:
away from the overlapping unit with the lowest id, along the axis on which it is out soonest, 32 su/s (1 su a tick;
`Movement::separate_speed_su`, *placeholder*), no farther than to where the two boxes touch. Where the two centres
coincide on an axis the lower id goes the negative way and the higher the positive. If it can't move that way
(a tile, a unit it doesn't overlap), it tries the other axis, then the ways back through the unit. Two idle
units both move; a unit with a command (Hold Position, mining, any order) never does. The step is committed
through the same predicates as every move, so it brings no new overlap. `n` units stacked on one point come
apart within `36 × (n − 1)` ticks for Drones, 7 each for Peacekeepers (`tests/movement_separate.rs`).

**6.9 GliderMovement.** `systems/units.md > GliderMovement`, `systems/units.md > Air Collision`; the GliderMovement
exceptions of `systems/controls/command_behaviors.md > MovingToLocation`, `systems/controls/command_behaviors.md >
AttackingObject`, `systems/controls/command_behaviors.md > AttackingLocation`, `systems/controls/command_behaviors.md >
Stopping` and `systems/controls/command_behaviors.md > HoldingPosition`; `factions/cults/units/sparrow.md > Placeholder
stats` (its Flight rules). The code is `movement/glider.rs` (`Glider::fly`, one Glider's tick in place of 6.3's), and
its unit tests are `movement/glider/tests.rs`.
- **It never stops.** Its speed is the length of `Mover::momentum`, carried from tick to tick along its facing,
  between IdleSpeed and MaxSpeed, changed by at most its Acceleration or Deceleration in a tick. It wants MaxSpeed
  with a goal and IdleSpeed without one. Its Locomotion is always Moving. One that hasn't flown yet starts at
  IdleSpeed (*placeholder*: a debug spawn comes into the game flying).
- **Its turn** in a tick is at most `MaxCentripetalAcceleration / v` radians at the speed `v` of that tick, so its
  tightest circle has a radius of `v² / a`: 200 su for a Sparrow at its MaxSpeed of 160 su/s and its
  MaxCentripetalAcceleration of 128 su/s², a full loop in about 8 s. Nothing is left of the turn budget (6.3) for phase
  5e to
  aim its base by: only its flight turns it, and its turret aims.
- **Circling**: without a goal it circles its orbit (`Mover::orbit`) at IdleSpeed on a circle of 1 grid unit
  (`Air::idle_circle_gu`), clockwise (*placeholder*), its heading the circle's tangent pulled toward the circle by its
  distance off it (`Air::circle_pull`, *placeholder*). An orbit is set when a goal ends, or at the first tick without
  one: the point of the map nearest to where the Glider is. A Stop and a Hold Position circle where the Glider was when
  it got them; a Move to a point arrives within the circle's radius and circles the point from then on. The Move
  completes there, in the next tick's phase 5a (`systems/controls/command_behaviors.md > MovingToLocation`): a
  Shift-queued order after it starts there, and with none the Glider circles the point, idle. A queued Stop or Hold
  circles where the Glider is as it starts, short of the point.
- **Strafing**: an Attack gives the Glider an object goal on its target, an Attack Ground a point goal, and either a
  strafing run (`Mover::strafe`, the run's range its attack's): it flies at the target at MaxSpeed, passes over it,
  holds its course until the gap is more than the range, then turns back at MaxSpeed on its tightest turn. Its turret
  fires on each pass while the target is within its arc and range (turret). The run never arrives; it ends with its
  order. The ground units' back-off from a target inside MinRange doesn't apply (*placeholder*: no Glider has a MinRange
  yet).
- **The map's edge**: nothing keeps it on the map, as far as its turn takes it (no cap of its own). Its goals and orbits
  are on the map, so it always turns back. **Where it counts as being** is `Object::map_pos`, its position clamped onto
  the map: vision (its eye and how others see it), targeting, ranges, chases, the behaviours' snapshot and path serving
  all use it (`systems/units.md > Air Collision`): it counts as at the nearest edge tile for sight and attack. The gate
  clamps a finite point of an order onto the map, so a click past the edge sends a unit to the edge (`Reject::OffMap` is
  left for points that aren't finite).
- **State**: `Mover::orbit` and `Mover::strafe`, serialized and hashed only while set (hash tags 6 and 7 of the
  mover's), and the momentum (6.7), so the states of games without a Glider don't change with it.

**6.10 Soft separation of air units.** `systems/units.md > Air Collision`: a gentle repulsion that prevents
stacking without blocking hard (the Sparrow's SeparationRadius, 32 su). The code is `movement/air.rs`, and its unit
tests are `movement/air/tests.rs`. After every unit has moved and yielded in 5d, each pair of air units with a
SeparationRadius (`UnitDef::separation_radius`) whose centres are nearer than the larger of their two radii is pushed
apart along the line between them, each unit by half of what the pair lacks, at most `Air::separation_push_su` (32 su/s,
1 su a tick, *placeholder*: the design's limit of 2 su a frame at 16 frames a second, read as the cap on a unit's
whole push in a tick). The pairs come
from the movement's spatial grid (`space::Layer`, each air unit in the cell of its centre), taken in id order; the
pushes are summed from where the moves left the units and applied together, so no push depends on another's, and nothing
blocks them. Two units on one point part along the x axis. A Glider may be pushed past the edge; a HoverCraft is clamped
onto the map by its half extents.
 So is a HoverCraft's own move (`movement::step`), the edge stopping it as an obstacle does (the blocked part dropped,
 no momentum left); its straight path ends where its box lies on the map
(`paths::serve`), so that sent to a corner or an edge it lands there and arrives; and the gate puts it only there
(`Sim::check_unit_fits`, Blocked, as a ground unit's box off the map): all by `Map::clamp_box`. A push is no part of the
unit's own move: its velocity and momentum stay its movement's, and a unit at rest stays at rest. Units spawned in this
tick are pushed against but not pushed. A soft push leaves a pair at the radius, and each tick's flight may bring it a
hair nearer before the next. The design has
Gliders push apart slowly (a third of the HoverCraft strength; the Sparrow's SeparationRadius 48 su, above its 40 su
Silhouette, is a placeholder): each unit takes its base's share of each push and of the cap
(`UnitBaseDef::separation_strength`), a HoverCraft all of it, a Glider a third, a third of a space unit a tick at most.
Six Sparrows sent to one point are within 10 % of 48 su of each other from 11.4 s, within 1 % from 17.4 s and within
0.01 su from 26.1 s. Two Sparrows strafing one target from side by side, which meet over it at every pass, pass within
4.2 su of the target's centre, 7 hits a pass, pushed across their heading by 34 su over the first pass and 2.3 su at
most over each later one (`tests/air/separation.rs`).

**6.11 FixedTurnRadiusMovement.** `systems/units.md > FixedTurnRadiusMovement` (a unit that cannot turn in place and
turns at a fixed minimum radius whatever its speed, but can stop and reverse), `systems/units.md > WheeledVehicle`. The
code is `movement/wheeled.rs` (the model's numbers alone in `movement/wheeled/tests.rs`), the game's tests
`crates/sim/tests/vehicles/` with the Seeker (the design's Seeker numbers) and the Prayer-mobile (ForwardMaxSpeed 6).
Like 6.7 it replaces only 6.3's desired-direction-to-velocity-and-facing step; the probe, yielding requests and the
stuck clock are the shared ones.
- **A signed speed**, carried as `Mover::momentum` (the latest displacement: its length the speed, the side of the
  facing it points to the sign), forward, or backwards on a leg of the Reverse order (`Mover::reverses`). Each tick,
  in the design's order, velocity, displacement and then blocking:
  1. **Speed** towards the speed wanted, up by at most ForwardAcceleration (ReverseAcceleration backing up), down by
     Deceleration, capped by the top speed of the way the leg drives times `speed_factor`. Moving the other way, it
     brakes to rest first (`Locomotion::Stopping`) and only then sets off.
  2. **Turn** towards the step wanted by at most `|speed| / MinimumTurnRadius`, this tick's speed
     (`systems/combat.md > LocomotionOrientationConstraints[FixedTurnRadiusMovement]`); none while Stationary or
     Stopping. The aim in phase 5e has no TurnRate of its own (`movement::turn_rate` is 0): only the drive turns the
     unit, and its turn isn't noted in the budget (`movement::Turns`, as a Glider's), which would leave the aim a
     negative one to turn by. A Silhouette turns as far as it stays free (`World::turn`).
  3. **Displacement**: the speed along the heading halfway through the turn (each tick the chord of its arc: a turn
     at full lock lies on a circle of MinimumTurnRadius, 0.05 su wider at the Seeker's 9 su a tick), the whole move if
     it
     is free, else per axis (`World::shuffle`).
  4. **Blocked**: a move or turn that met a tile or a unit leaves no momentum; pressed against it the unit
     starts from rest every tick, creeping at single-tick acceleration (the Seeker 0.56 su a tick, a frame's
     acceleration at 16 frames a second) while it keeps turning. A
     turn cut where a corner meets what it is pressed against, a tile, a structure, the map's edge or a unit, is made
     all the same as far as a push clear frees it (`World::push_clear_turn`): the unit is pushed out of the contact by
     the least push that frees it, in any direction at 45° steps round its leg's travel: straight back off what it is
     pressed against by at most the depth its corners sweep, nose first against a wall pivoting about the corner that
     touches it, or another way, sideways or ahead along it, by at most twice that and at most its speed
     (`World::push_clear`), and the other unit is never moved (`systems/units.md > UnitCollision > Collision Response
     (Un-sticking)`). On a leg of the Reverse order its
     travel is backwards, and its push may go forwards (`systems/controls/commands.md > Reverse`, forward driving
     mirrored). Where no push frees the whole turn, the largest part one frees is made, within a 32nd, the rest
     dropped; a turn none frees at all, the unit boxed in, stays cut, turned as far as it fits. The push is the turn's
     correction, not travel: the unit makes its tick's move from where it leaves it, the move's blocked part dropped
     and its slide along what it met kept (invariant I3 allows the correction on top of the step), and a pushed tick
     leaves it at rest, as every blocked tick does. No vehicle drives backwards by itself: only the push moves it back
     off what it is pressed against. Nose first against a wall, ordered behind it, a Seeker creeps round, pushed back
     off the wall as it turns, and drives off (`tests/vehicles/walls.rs`). Pressed so where a leg begins, the unit has
     the creep in its plan (the planned creep, below), and following it is progress; a creep its plan didn't foresee
     is none (6.5).
- **Numbers that follow**: from rest 0.28, 0.56 … 9 su a tick, full speed (288 su/s) in the 32nd tick; a Stop at full
  speed brakes by 0.47 su a tick and is at rest in its 20th tick, 81.9 su on (counted with the tick at full speed the
  braking distance is 90.9 su, below); a 90° turn at full speed follows its 72 su circle within 2 su
  (`movement/wheeled/tests.rs`, `tests/vehicles/turning.rs`).
- **What it wants**: 6.3's step at the approach speed, as a probe; it heads along it and wants its length, and a step
  it can make exactly is its move as the rules gave it. **Where the probe's step is a slide along tiles or nothing**,
  it heads along the step it asked for, into what blocks it (as 6.7's creep), so it keeps turning towards its way as
  it scrapes instead of being turned into the wall by the slide.
- **Braking and arrival**: the approach speed is the highest from which braking by Deceleration stops within the path
  left (`drag::approach_speed` without drag): from full speed the Seeker begins to brake 90.9 su before its goal (the
  step at full
  speed, 9 su, then 81.9 su of braking, which reaches `v² / (2 × Deceleration)` = 86.4 su), and lands exactly on the
  goal at rest. It
  doesn't slow for corners: its turning circle is MinimumTurnRadius at every speed, so slowing wouldn't tighten a
  turn, and it has no speed plan (6.12).
- **The forward loop**: a goal inside the circle the unit would turn on towards it is reached by
  driving straight on until it lies outside, then turning onto it at full lock (`Wheeled::steer`); a waypoint on the
  way, not the goal, that lies inside the circle is passed (the path goes on from there). A goal within the step that
  lands on it (the approach's last, within a tick's Deceleration) is landed on instead, wherever it lies, the heading
  turned as far as that step allows (`follow`, `Wheeled::drive`). A loop the way ahead blocks presses on towards the
  waypoint. Never a three-point turn by itself.
- **Turn waypoints** (5.6, `movement::turns`): at a corner of its path the unit begins its turn on its turning circle
  `Wheeled::turn_in` before the corner (the tangent's length, a quarter turn's at most), where the circle meets both
  legs, and turns until it heads for the waypoint after the corner; waypoints along that arc replace the corner's. Where
  that arc isn't clear it tries again from where it is in each later tick, up to the corner: begun nearer a convex
  corner, the arc swings wide of what the path hugs on its inside. With no clear arc by the corner, the corner stays as
  it is. A waypoint after the corner that lies inside the circle, not the goal, which the steering would pass, the
  turn passes too (not on a way a behaviour handed it): it heads for the first waypoint beyond, and its arc's waypoints
  replace that one as well, so that a double corner closer than the circle (a bend round a cliff's foot) is one turn.
  Onto a leg handed it, the arc is the circle's from where it stands; none where the leg's waypoint lies inside
  the circle (the forward loop). At rest, such a waypoint, not the goal, which the steering passes as it sets off, is
  passed first, and the arc is onto the leg after it, the one it drives (`follow`). The waypoints lie on the circle; a
  waypoint of a turn counts as inside the circle only when inside it by more than `Movement::turn_margin_su` (0.5 su,
  `Wheeled::inside`), so that a rounding never has the unit pass one by and steer straight on.
- **The planned creep** (`movement::creep`; `systems/controls/command_behaviors.md > MovingToLocation > Failure`): a
  unit at rest whose leg begins pressed, the arc onto it not clear of the tiles (`turns::first`, `turns::arc_clear`;
  the arc itself, not only the line on from its end, which the steering meets as on any leg), out of no doorway, has
  its creep in its plan. The planner runs the creep (Blocked, above) tick by tick
  on the tiles alone, the structures' among them: at the un-sticking creep's speed (the Seeker 0.5625 su a tick),
  pressed or free, turning by that over its radius, pushed clear where its turn is cut (Blocked, above), back off
  what it is pressed against too: the creep counts on the push, and its step never drives backwards. It puts a
  waypoint each creep step of it and one where it ends, where the rest of the turn is clear of the tiles from where it
  got to, then the rest of the turn and the leg as above. None where a tick gets nowhere, or where no end comes
  within a whole turn: the leg stays as it is. Counted apart, beside the turn waypoints (`TurnWaypoints::creep`). On
  the creep the unit steers for the waypoint its turn ends on, as the planner did, no faster than the creep's step, and
  passes the creep's waypoints as it gets to them; where the rest of its turn is clear, the rest is planned again from
  where it stands (`creep::follow`). Following it is progress at the creep's step (6.5), so a unit that follows its
  plan never falls behind it: the Seeker facing 24° north of west, a corner against a building's side, and sent east,
  a forward turn of 156° that the building cuts, creeps 114° round in 255 ticks (8 s), where the rest of its turn is
  clear, and drives off, never stuck (`tests/vehicles/creep.rs`). On a leg of the Reverse order the creep backs up, by
  its law in reverse: its back turns towards its way, it steps against its heading at the creep's speed from
  ReverseAcceleration (the Seeker 0.75 su a tick), and its push may go forwards; the Seeker mirrored, facing 24° south
  of east, reversed to the same point, creeps round backwards in some 192 ticks, its step the longer.
- **The Reverse order** (`systems/controls/commands.md > Reverse`, W; `systems/controls/command_behaviors.md >
  ReversingToLocation`): `OrderKind::Reverse(point)`, a Move to a point that backs up (`Mover::reverses`, hashed only
  while set): the leg drives tail first at ReverseMaxSpeed and ReverseAcceleration, turning by `|speed| / r` too, and a
  unit going forward brakes to rest first. The gate keeps only the units that can (`UnitDef::can_reverse`: the base's
  CanReverse and a movement model with a reverse speed, `MovementAttrs::reverse_speed`: FixedTurnRadiusMovement and
  SpeedTurnRadiusMovement, 6.12) and refuses it if none can (`Reject::CannotReverse`). A group's Reverse takes the magic
  box as a Move does (6.4). Its path is planned for it backing up the whole way, by its own law in reverse, never
  turning round to drive forwards (`systems/controls/commands.md > Reverse`): the turns of its path get the waypoints
  of the circles it backs along (5.6, Turn waypoints), and a creep of its plan backs up (the planned creep, above).
  In a dead end three tiles wide, too narrow for its circle, a Seeker driven in stays facing in; reversed to a point
  behind the mouth, it backs out on its planned path, its facing swung by about 46° and never round
  (`tests/vehicles/reverse.rs`).
- **Yielding**: an idle vehicle doesn't yield, it stands as on Hold Position; own idle infantry yield as to any moving
  unit (a unit the vehicle's own move meets, where the probe's step didn't, is asked as well). **Turn and graze**
  (`ContactStep::Graze`, `movement/collide/contact.rs`): no step aside; at a blocker the step is a whole step along its
  face, the side committed for 1 s (32 ticks), and the vehicle turns along it and scrapes past.
- **Invariant W1** (`testing/invariants/momentum.rs`): a FixedTurnRadiusMovement unit turns in a tick by at most the
  speed it can have in it (the momentum it carried in and one tick's acceleration or braking) over its radius.
- **The soak with turned shapes** (`tests/oriented/soak.rs`, seeds 1 to 8): the invariants hold and every move ends; of
  the Seekers' moves more fail than arrive, and many more than of turning without limit. The failures are
  jams the design makes, where a Seeker's turn is cut and nothing makes way: it can't turn in place, backs up only on
  a Reverse, and neither an enemy nor an idle vehicle steps aside, among scattered single tiles and 72 units on
  32 × 32 tiles.

**6.12 SpeedTurnRadiusMovement.** `systems/units.md > SpeedTurnRadiusMovement` (a unit that rotates in place by spinning
its treads in opposite directions, its turn radius growing with speed, so sharp turns need real slowing or a stop),
`systems/units.md > TrackedVehicle`. The code is `movement/tracked.rs` and
`movement/tracked/corner.rs` (the model's numbers alone in `movement/tracked/tests.rs`), the game's tests
`crates/sim/tests/tracked/` with the Hand of Heaven (64 × 40 su; MaxSpeed 192 su/s, Acceleration 128 su/s², Deceleration
256 su/s², TrackWidth 30, ReverseMaxSpeed 40 su/s), and every tracked vehicle's top speeds, the Artillery Rig's and the
Prospector's turns, in `numbers.rs`. Like 6.11 it replaces only 6.3's `"desired
direction → velocity and facing"` step; the probe, yielding requests and the stuck clock are the shared ones.
- **The tread law** (`systems/units.md > SpeedTurnRadiusMovement > The turning law`): stopped it spins at
  SpinRate = k × 2 × MaxSpeed ÷ Length × (1 − (Length ÷ TrackWidth) ÷ 3) a tick, none at a length 3 times its
  TrackWidth or more (`MovementAttrs::spin_rate`: Length the Silhouette's, from the same constant in each def; k its
  SpinFactor, `DEFAULT_SPIN_FACTOR` 3 where its doc gives none). The Hand of Heaven's is 0.1625 radian, about 9.3°;
  the Artillery Rig's about 95° a second, a full circle in 3.8 s. At the speed `v` it turns at most SpinRate × (1 −
  |v| ÷ MaxSpeed), on the tightest radius `|v|` over that: the Hand of Heaven 37 su at 96 su/s, the Rig 96 su at
  80 su/s, none at MaxSpeed. Backing up, the same law with |v|.
  Turning costs no speed. `systems/combat.md > LocomotionOrientationConstraints[SpeedTurnRadiusMovement]` calls
  Stationary and Stopping + Turning "unconstrained": the law at their speed limits them, as the design's Verification
  has it (standing still, a unit turns 90° in about 10 ticks).
- **A signed speed**, as 6.11's (`Mover::momentum`, backwards on a Reverse leg): up by Acceleration either way, down by
  Deceleration, capped by MaxSpeed (ReverseMaxSpeed backing up) times `speed_factor`; moving the other way it brakes to
  rest first. It turns towards the step it heads along by the law at this tick's speed, so it begins to turn once below
  MaxSpeed though still braking, and in place at rest; it moves along its heading halfway through the turn, the whole
  move if it is free, else per axis; a move or turn that met something leaves no momentum.
- **Numbers that follow**: from rest a right angle in its 10th tick (9.7 ticks), then 0.125, 0.25 … 6 su, full speed
  in its 48th tick; a Stop at full speed brakes 5.75 + 5.5 + … + 0.25 = 69 su and is at rest in its 24th tick. Facing
  east and sent west, it spins round where it stands, 20 ticks (19.33), and drives off; at full speed sent 90° to its
  side it brakes and turns at
  once, on the law's circles, and never turns at MaxSpeed (`tests/tracked/spin.rs`, `law.rs`).
- **The corner choice** (the design's rule is to choose the fastest speed, down to a stop and spin, whose arc fits the
  free nav grid once braking time is counted; `movement/tracked/corner.rs`): analytic, from the law, without tables. For
  a turn of θ from the speed it has, each of `Movement::corner_speeds` + 1 speeds from a stop to its top speed is timed:
  changing to it, the arc at the law's rate, getting back to the top speed, less the way made meanwhile towards where
  the turn leads. It takes the soonest if its arc fits (the tightest at that speed, from where it starts until it heads
  the new way, its Silhouette tested every `Movement::arc_test_rad`, 22.5°, against the blocked tiles of its nav grid;
  units are the collision's), else the next slower one that fits, and a stop and spin if none does. It depends on the
  angle, the speed and the room only: predictable. From full speed the speed falls as the turn sharpens: the Hand of
  Heaven takes
  a gentle curve (15°) within a tenth of MaxSpeed (180 su/s), a right angle at 132 su/s and a turn about at 84 su/s
  (`movement/tracked/tests.rs`): from its top speed its Deceleration takes 24 ticks and its Acceleration 48 to get it
  back, so a turn keeps much of its speed. From rest going forward every turn is a spin first, the quickest turn from
  rest. Backing up, its top speed is ReverseMaxSpeed, 40 su/s, where the law still turns it at about four fifths of
  SpinRate.
  - **The turn at hand**: each tick, for the turn onto the step it takes. A heading that misses the steering waypoint by
    less than `Movement::tracked_miss_su` (1 su) is held: at full speed the law can't turn it.
  - **The corner ahead** (`Tracked::ahead`): the turn at its steering waypoint onto the path's next leg. Within
    braking distance it brakes to be at that corner's speed once it is within a step of the waypoint, where the
    follower passes it; within `Movement::tracked_miss_su` of that mark it counts as there (braking to a spin closes
    in by ever shorter moves, the last lost to rounding, and would never get there).
  - **The speed plan** (the design's Tracked pathfinding approach; `movement/tracked/plan.rs`, `Mover::plan`): one
    pass along the whole path, from its end backwards, so that it brakes in time for every corner, not only the
    corner ahead. Each waypoint's cap is the lowest of its own corner's speed (the corner choice from the top speed,
    as the corner ahead's; none for a turn's waypoints, on which it keeps the arc's speed, nor for the path's end,
    which its goal's approach brakes for) and the speed from which braking by Deceleration over the leg on brings it
    to the next waypoint's cap (`Tracked::brake_to`). Built with the path, from the waypoint the unit heads for on:
    emptied with each new path, detour, rejoin or repath and built again in the unit's next step, the waypoints a
    turn splices into the path taking their caps in its place (`plan::spliced`); never per tick. Each tick it goes no
    faster than braking by Deceleration brings it to the cap of the waypoint after its steering waypoint once within
    a step of that one (`Tracked::planned`), besides the corner ahead, its goal's approach and what Acceleration
    reaches; so a path with one corner is driven as the corner ahead alone drives it. The Artillery Rig, up 10 tiles
    at full speed into a turn of 4° 20 su short of one of 120°, passes the first at 4.03 su a tick and comes to the
    second at 1.85, within a tick's Deceleration of its corner speed of 1.56; braking for the corner ahead alone it
    would pass the first at its corner choice, 4.84, too fast to brake to the second's in 20 su
    (`movement/follow/tests.rs`). Backing up, the plan is built at its reverse speeds, from its corner
    choice backing up. A turn at the planned speed that can't head for the waypoint after it before it gets there (two
    corners nearer than its turning circle at that speed) no braking mends: the unit overshoots it, braking or not.
    In the hash and in files while not empty.
  - **Its goal** (`Tracked::reaching`; it may turn on the spot: `systems/combat.md >
    LocomotionOrientationConstraints[SpeedTurnRadiusMovement]`): it drives at its goal no faster than leaves the goal
    outside its turning circle, so it turns onto the goal rather than circling it. A goal `θ` off the way it drives
    lies outside a circle of radius `r` while `|to| ≥ 2r × sin θ`, and the law's radius at the speed `v` is
    `|v| ÷ rate(v)`: the bound is `r × SpinRate × MaxSpeed ÷ (MaxSpeed + r × SpinRate)` for `r = |to| ÷ (2 sin θ)`,
    the slower the nearer the goal and the farther to its side, and none for a goal dead ahead. Not the end of a way
    or of a leg driven through, which it passes (`Mover::way`, `Mover::through`). The Bastion pressed against a cliff
    at every angle and sent away from it arrives so (`tests/vehicles/scrape.rs`).
  - **Turn waypoints** (5.6, `movement::turns`): where it stops braking for a corner, within its step and
    `Movement::tracked_miss_su` of it, the unit begins the turn on the arc of the speed of that tick's step, the speed
    it has or braking towards its corner choice for the turn (`Tracked::arc`); waypoints along that arc replace the
    corner's. On them it goes no faster (`Tracked::keeps`): braking on to its choice it turns tighter, inside the arc,
    never wider, as the law's radius grows with the speed. None for a stop and spin, nor from rest, and onto a leg
    handed it the same from where it stands. From rest, its spin cut by what it is pressed against where a leg
    begins, it has 6.11's planned creep: its spin at rest pushed clear by its creep (the Hand of Heaven 0.25 su a
    tick), back off what it is pressed against too, turning as its cut spin does, by about that over its reach (its
    Silhouette's half diagonal) in a tick, up to where the rest of its spin is clear or its corner choice drives off
    on an arc.
  - **A right-angled bend of a corridor three tiles wide** is taken at about 126 su/s on its arc, not by a stop and spin
    (`tests/tracked/corners.rs`): the soonest speed's arc fits there, and it never touches a wall. A stop and
    spin is the choice only where no arc fits, or from rest. Rugged terrain is impassable to it (`NavClass::Ground`):
    its path goes
    round.
- **Tight spots** (the design's Tracked pathfinding approach; `movement/tracked/tight.rs`): as its speed plan is built,
  each corner from the one it heads for on is checked with its Silhouette, from the way its path comes to it.
  - **The spin**: where the corner choice is a stop and spin, its Silhouette turned at every 16th of π of the spin
    is clear of the grid's blocked tiles, at the corner and a step short of it, as it comes to rest anywhere between
    where it passes the corner; where it fits at the corner alone it stops there (`Mover::STOP`).
  - **The manoeuvre**: where neither fits, a best-first search over where it stands at rest and the way it faces,
    from a Silhouette's length short of the corner (or the leg's start): spins of up to 3 sixteenths of π either way,
    each part clear, then drives straight on of 8, 16 or 32 su, never backwards, to a pose from which the rest of the
    turn fits and the way to the next waypoint is clear. At most 1200 poses a search (`MANOEUVRE_NODE_BUDGET`); a
    corridor two tiles wide with three right-angled bends costs the Hand of Heaven 359, 704 and 399
    (`tight/tests.rs`). Its waypoints, where it stops and spins, replace the corner, each a stop of the plan
    (`Mover::STOP`): it brakes to rest at each within `Movement::tracked_miss_su` (`Tracked::stop_ahead`), begins no
    arc there and stands until it heads for the next (`Tracked::spins_out`), and the staggered check steers across
    none. A Hand of Heaven at an L-bend two tiles wide, where neither its arc nor its spin fits, gets round with no
    turn cut short (`tests/tracked/tight.rs`). So too a turn onto a leg from rest whose spin doesn't fit: a manoeuvre
    from where it stands.
  - **Closed**: no manoeuvre. The corner is closed to it where its path is served (5.5) and the route searched
    again: the Artillery Rig sent through a bend of a corridor two tiles wide takes the longer way round and never
    enters the corridor; with no other way it stops short, and sent into the bend itself it drives in
    (`tests/tracked/tight.rs`). `MoveCounters::tight_spots` and `blocked_turns` count the searches and the turns cut
    short.
- **At rest** (as in the design, blocked units do not stand frozen):
  - **A glance** off a unit, the rules' step along the face of one it met that doesn't move away, is taken as it is
    where the unit would spin to head along it: its facing kept and no speed carried, as its contact step is. A glance
    depends on how the Silhouette lies, and the spin would turn the Silhouette into the contact or out of it, and the
    glance with it: the unit would turn to and fro where it stood. A slide along tiles is no glance: there it heads
    along
    the step it asked for (as 6.11), which its Silhouette doesn't change.
  - **A turn cut short** is made all the same, as 6.11's, pushed clear by the least push in any direction
    (`World::push_clear`), straight back off what it is pressed against by what its corners sweep at most, another way
    by twice that at most, but by no more than the unit moves in the tick: its speed, or at rest its creep (0.25 su a
    tick). The corners' sweep alone as the bound is far more than the unit moves at the law's rates: a Hand of Heaven
    would jump several su in a tick. As 6.11's, the push is the turn's correction, not travel: the unit makes its
    tick's move from where it leaves it, and goes on from rest. A Laser Battery parked nose-flat against a wall and
    sent along it is pushed back off the wall by some 11.5 su at most as it spins, and drives off parallel to it
    (`tests/vehicles/walls.rs`). A spin that no push frees takes the rules' step, its part against its travel dropped
    (`movement::scraped`: no vehicle drives backwards by itself), as far as its Silhouette lies free where the spin
    stopped; with none it stops at contact (`tests/tracked/spin.rs`: a spin a wall blocks stops at contact, steps off
    the wall in the same tick, spins on and arrives). Boxed in, with no push freeing its spin, it turns as far as it
    fits and stays: the Artillery Rig sent round at the end of a dead end too narrow to spin in, pushed off the end
    wall and the sides, turns some 28°, till its corners touch both sides, and its move ends there; a Reverse then
    backs it out (`tests/tracked/reverse.rs`).
  - **A spin at rest on its path is a step of its plan** (6.5): the unit stands, Turning, and its heading coming round
    toward the waypoint it spins for is progress, best-so-far, by half its spin's turn in a tick (`Mover::best_turn`).
    The stuck rules see it (`stuck::after_move`), as they see a blocked unit: a spin cut and made again tick after
    tick gains nothing on its best and runs out its clock, where it would otherwise be a unit that never got on and
    never gave up.
- **The contact step** is taken as it is, sideways, its facing kept and no speed carried. A turned
  Silhouette's goes straight along the face it met (6.3): a Hand of Heaven turned 30° steps 40 su, its width, square
  to its heading (`tests/tracked/contact.rs`); where the face lies oblique to its heading the step is the shape's
  longer extent along it.
- **The Reverse order** (reversing is limited to ReverseMaxSpeed): a TrackedVehicle takes it
  (`UnitDef::can_reverse`), backing up at ReverseMaxSpeed and its one Acceleration, turning by the same law. A
  group's Reverse takes the magic box as a Move does: three abreast reversed to a point behind them back up
  keeping their row; reversed to a point inside their spread they converge (`tests/tracked/group_reverse.rs`). Its
  path is planned for it backing up, as 6.11's: the arcs of its turns, its corner choice and its speed plan at its
  reverse speeds, along the way it drives, behind it (`Tracked::arc`, `Tracked::corner_speed`, `Tracked::ahead`,
  `Tracked::plan`), and a creep of its plan spins its back towards its way. From rest, where its corner choice backs
  as it turns rather than spinning first, its turn gets the arc of that choice's speed, planned from where it stands,
  which it gathers on the arc's
  waypoints (`Mover::turn_speed`, `Tracked::keeps`), passing each within two steps at that speed and steering past
  none, the last too (`paths::checks`): a Demolisher backing from rest onto a leg square to its way drives it with no
  rejoin, where unplanned it would stray some 13 su off the leg. The Artillery Rig, whose reverse
  numbers are its forward ones, driven into a dead end three tiles wide, too narrow to spin in, stays facing in;
  reversed to a point behind the mouth, it backs out as a Rig facing out drives out forwards, the same turns planned
  and the same rejoin past the mouth, its facing swung by about 59° and never round; the surfaced Subterranean
  Transport, a DrillUnit, backs out too, as fast as it drives, at which the turning law leaves it no turn, so that it
  strays off its route and rejoins it on the way (`tests/tracked/reverse.rs`).
- **Yielding**: an idle TrackedVehicle doesn't yield (`UnitBaseDef::yields`), as a
  WheeledVehicle doesn't, nor take the idle push apart; own idle infantry still yield to it. An idle Hand of Heaven in
  a lane stands while three of its owner's Militants go round it; an idle Drone steps aside
  (`tests/tracked/standing.rs`). The DrillUnit has no above-ground mode yet; when it has, the design's rule applies.
- **The aim** (phase 5e, `movement::turn_rate`): a SpeedTurnRadiusMovement unit's budget is its SpinRate, and phase 5d
  notes what it turned plus the part of SpinRate its speed leaves no tread for (`tracked_turn_noted`): a stopped one
  whose attack is its base's aims by spinning its hull, and a moving one is left what the law leaves it, never less than
  nothing. The Hand of Heaven's attack is its launcher's, a turret's (`systems/combat.md > TurretSource`), which turns
  20° in all, so its hull aims too (`factions/cults/units/hand_of_heaven.md`): with its target outside the arc, its
  behaviour plans the soonest way to a firing position, its end heading included (`orders::approach`,
  `orders::engage::close_in`; `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4), and where that
  way turns where it stands, stops it and asks phase 5d to turn its hull to that heading (`Unit::turn_hull`,
  `Mover::turn_to`), as an Attack Ground's way does for its location (`orders::attack_ground`); 5d spins it in place at
  its SpinRate (`movement::turn_in_place`, `Tracked::spin`) until the target is inside, where the launcher takes over:
  90° in ten ticks, not a space unit moved (`tests/hand_of_heaven/hull.rs`). Its Silhouette turns only as far as it
  stays free (`World::turn`): a spin cut short is pushed clear as a spin at rest on a path is, or else creeps toward
  the
  target
  (`Mover::creep_to`, the creep of 0.25 su a tick), whatever heading it turns to, where the spin stopped (beside a
  wall it is pushed off it by at most that creep, and aims in tick 31), and an own idle unit that cut it is
  asked to make way (`yielding::ask`), whether a push freed the spin or not, as one that cuts a turn on a path is.
  The spin crushes as any spin in place does (6.13). A way that drives goes to the centre
  of a tile from which the target is in range and part of it in the arc, rather than toward the target, whose path at a
  building's corner would keep the target's centre out of the arc all the way in.
- **Invariant S1** (`testing/invariants/momentum.rs`): a SpeedTurnRadiusMovement unit turns in a tick by at most the
  law's rate at the slowest speed it can have in it (8).
- **The soak with turned shapes** (`tests/oriented/soak.rs`, seeds 1 to 8) has 24 Hands of Heaven added to its 72
  units. The invariants hold and every move ends. A Hand of Heaven jams where its spin is
  cut and no push by its creep frees it, or where its blocker never moves; slower than a
  Seeker (192 su/s to 288), fewer of its moves end before the next order replaces them.

**6.13 Crushing.** `systems/units.md > UnitCollision > Crushing` (a unit whose UnitBase can crush, the TrackedVehicle,
the Mech and a DrillUnit above ground but never underground, crushes enemy units whose UnitBase has Crushable = true,
the Light Infantry, and the crushed unit dies at once). The code is `movement/crush.rs`, the third
arm of `space::blocks` and the removal at the end of phase 5d (`sim/phase.rs`); the game's tests are
`crates/sim/tests/crushing/`, with the Hand of Heaven among Peacekeepers, Recruits and Guards.
- **Crushers** (`UnitBaseDef::crushes`): the TrackedVehicle and the Mech. The DrillUnit has no above-ground mode yet,
  and underground it never crushes; with that mode it gets the design's crushing, the spin rule included. **Crushable**
  (`UnitBaseDef::crushable`): Light Infantry; Heavy Infantry cannot be crushed. **Enemies**: units of two players who
  aren't allied (`economy::defeat::allied`: every player is their own side so far). A neutral unit is nobody's enemy.
- **Whose move crushes** (`crush::drives`): while its Locomotion is Moving, Reversing or Stopping, and turning in place
  (Moving, Reversing or Stationary + Turning, with the Silhouettes overlapping). It is decided as the unit's turn of 5d
  begins, before it moves, as every part of its move asks the filter; last tick's Locomotion would never let a crusher
  parked against an enemy start or spin. Every move a crusher makes is one of those: Moving or Reversing, Stopping
  (coasting to rest with no way to steer, after a Stop or once its move ended, or braking against its leg before it sets
  off the other way: these crush, and enemy infantry doesn't stop them at contact), or a spin in
  place. So a crusher's move always crushes, but for one at rest that its attack holds (`systems/combat.md >
  UnitBaseSource`), which makes no move; one its attack holds as it coasts crushes as it brakes. A crusher is a hard
  obstacle, as stationary crushers do not overlap, once it stands and doesn't turn. A drive that slows onto its goal, or
  for a turn, is a Moving one (6.12).
- **Collision** (6.1's third exception): while its move crushes, the crusher's crushable enemies are no obstacles to it,
  not to its probe, its lanes, its sweep, any part of its turn, the spin included, nor the rules' steps. The filter
  reads the mover's flag alone (`Body::crushes`, set on its own body for its turn), so to every other unit's move the
  crusher is an obstacle (as the design has crushable units avoid crushers), and so is a crusher that stands and
  doesn't turn (as stationary crushers do not overlap). Its own and allied crushables, Heavy Infantry and vehicles block
  it (a crusher does not crush its friends): its spin stops at contact with them (6.3), and its follower goes
  round them. Paths are planned on the nav grids, which hold no units: they run through infantry.
- **The kill** (`crush::victims`, at the crusher's commit): the crushable enemies its Silhouette overlaps where it
  ends, or swept on its way: its turn about where it started, at the parts `World::turn` tests (`Movement::turn_try_su` apart at
  its corners), and its move, as it lies at the end (`Shape::sweep`): as the collision step tries them (a cut turn's
  push clear, at most a tick's move, aside). Found through the cells' kinds (`KIND_CRUSHABLE`), they leave the grid at
  once: the units after it don't meet them, nobody crushes them twice, and those not yet moved make no move. At the
  end of 5d they leave the game through the removal path (their Unit Control and lineage with them, the grids
  synced, a Disciple's Shroud ended), each with a `SimEvent::Crushed`, its crusher named, in place of a `Died`, before
  5e. It isn't damage: no Hit, no Shields, no armour. The client shows it as any death (`viewer_events`,
  `combat_effects`: Placeholder (not in the design: no look of its own)).
- **Numbers that follow** (`tests/crushing/`): an enemy Peacekeeper against the middle of a stopped Hand of Heaven's
  side dies in the tank's first tick of turning to face it, and the tank turns on and goes; an own Recruit holding
  there stops the turn at once, and nobody dies; an enemy Peacekeeper sent through an idle Hand of Heaven goes round
  it. Driving east through 5 enemy Peacekeepers a tile apart, it crushes each in its turn, its line and facing
  unchanged; backing up through one crushes it; a Guard on its way is never crushed, and it goes round; two own
  Recruits on Hold stop it, and it goes round them. Sent onto a spot covered by nine enemy Peacekeepers, it
  crushes the nine and stands on the spot, and the one beyond its front, sent through it, goes round; given Stop at
  full speed with its front within a tick's move of an enemy Peacekeeper, it coasts some 70 su into it and crushes it,
  Stopping;
  ordered to back up there, it crushes it as it brakes. The client pings no minimap alert for a crush
  (`systems/controls/hud.md > Minimap > Alerts`; `tests/minimap_alerts.rs`).
- **The soaks**: the crushing soak (`tests/crushing/soak.rs`, seeds 1 and 2: 24 Hands of Heaven among 72
  Peacekeepers, Recruits and Guards, half of each kind player 1's, half player 2's, on the oriented soak's maps)
  crushes most of the Light Infantry, and checks each crush in its tick: an enemy Light Infantry, gone, its
  crusher a Hand of Heaven that moved or turned in it. In the oriented soak the Hands of Heaven
  crush the other player's Peacekeepers. I1 needs no exception: no overlap with a crushed unit outlives the tick of
  contact (8).

## 7. Numbers: f32, not fixed point

**Decision: keep `f32` under the current rules, and keep every discrete decision in the pathfinder in integers.**
- Rust guarantees IEEE-754 results for `+ − × ÷` and `sqrt` at every optimisation level, never contracts to FMA
  and has no fast-math, so x86-64, aarch64 and wasm32 agree bit for bit. The remaining cross-machine risks are
  transcendentals (already routed through `libm`) and NaN payload bits (state must never hold a NaN: validated
  inputs, `normalize_or_zero`, an invariant that all floats are finite in tests).
- Precision is ample: the largest coordinate is 16 384 su, where f32 resolves 0.001 su.
- This design removes the usual float hazards: no epsilons in overlap tests (strict comparisons, assigned contact
  positions), no trig in collision, integer A\* costs and keys, `total_cmp` plus id for every ordering.
- Fixed point would mean replacing `glam::Vec2` across the sim, the client and the file formats, and writing our own
  `sqrt`/`atan2`, for a guarantee we already have. The design's fractional values (accelerations such as 345.6 su/s², a
  drag ratio of 0.15)
  fit both.
- Lockstep needs the same binary-level determinism replays need, nothing more. Insurance: golden hashes committed in
  tests (section 8) and, once a second architecture is available, running that one test there. Excluded: 32-bit x86
  without SSE2 (x87).
- Add `f32::mul_add` to `clippy.toml` (keeps arithmetic uniform and avoids the slow software fallback).

## 8. Test strategy

- **Nav unit tests** (ASCII maps): A\* cost equals a brute-force Dijkstra on seeded random maps; expansions ≤ passable
  tiles (closed set); a straight open-map path smooths to two waypoints (no zigzag); same call twice gives the same
  path; an unreachable goal costs 0 expansions and returns the nearest reachable tile; LOS against hand-drawn corners.
- **Invariants**, checked after every tick by a `TestSim` switch, in every scenario test:
  I1 no two units of a layer overlap (except two Drones on a Gather job, and two units that already
  overlapped a tick earlier, until they are apart; a crusher overlaps the enemy it
  crushes only within the tick, after which the crushed unit is gone, so crushing needs no exception, 6.13); I2 no ground box overlaps a blocked tile or
  leaves the map (except a unit in an exit doorway, `Mover::exit`, on its own building's tiles: it only comes out,
  and out of a portal's energy doorway only within its open arc; never over ground under the
  footprint that it can't stand on, so that it stands on open ground when the building goes);
  I3 `|pos − prev_pos| ≤ max_speed`; I4 all floats finite; I5 a unit with no goal doesn't move;
  I6 repaths per order ≤ `Movement::max_repaths`, request age bounded; I7 an `Arrived` unit never moves again without an order.
  I5 and I7 allow the one exception of 6.6: a unit without a goal may move while it has a `Mover::sidestep`,
  and only a unit without a goal and without an order may have one.
  Amended for DragMovement and for the design:
  - **I3**: for a DragMovement unit `max_speed` is the model's maximum, `(Omni + Forward) / DragRatio` on open
    ground, without the mover's `speed_factor`: a mode that slows such a unit only weakens its thrust, and the
    speed it has decays. For every other unit it is `max_speed × speed_factor`.
  - **I3, StrideMovement**: a walker steps up to its stride's longest part in a tick, `max_speed × speed_factor` times
    the pattern's peak, give or take the stride's grain. A stride's first tick also plays the share of a cycle the last
    stride left over (`Mover::stride_carry`): time that passed at the speed of the tick that left it, so I3 allows that
    share of the cycle's distance (MaxSpeed × StrideCycle, `MovementAttrs::stride_length`) at the peak on top, whatever
    the unit's speed in the tick that plays it: a slowed stride handing over to a full-speed one, a speed buff ending.
  - **I5 and I7, braking**: a DragMovement unit without a goal may move in a tick if it had momentum a tick
    earlier, and may be other than at rest only if it is `Stopping`, its `velocity` equals its `momentum` (or the
    momentum is zero: it met an obstacle in this tick), and it is **shorter than the momentum a tick earlier**. So it brakes to a stop and nothing else: one that keeps its speed,
    gains speed or moves while claiming to stand fails, and so does a unit of any other model that has momentum
    at all (`tests/movement_drag/`, from the wrong side).
  - **I5 and I7, separating**: a unit without a goal may move, and be other than at rest, if it has no command
    and its box overlapped another unit's a tick earlier (6.8).
  - **I5 and I6, out of a building**: a unit moves only in the movement step, from where it stood a tick earlier,
    and gets repaths back only with a new leg, unless the tick put it somewhere (a debug teleport, a Transport
    bringing it to its caster). A unit that comes out of a building is new to the map, its mover reset, and is
    checked against nothing of the tick before. So is one evacuated onto its building's footprint
    (`factions/cults/economy.md > Cults Building Mechanics > Evacuation on Destruction`) in the tick it went in,
    though it stood on the map a tick earlier.
  - **I1** holds: DragMovement adds no way for two boxes to come to overlap (every position is committed through
    `World::is_free`), and a separating pair is covered by the rule for a pair that already overlapped a tick earlier.
  Amended for Gliders and the soft separation (`testing/invariants/gliders.rs`), and one more:
  - **I3**: an air unit with a SeparationRadius may move `Air::separation_push_su` more than its speed in a tick
    (its base's share of it: a Glider a third of a space unit).
  - **I5 and I7**: a Glider moves, and has momentum, without a goal and after it arrived; an air unit with a
    SeparationRadius may move without a goal by at most `Air::separation_push_su` (its base's share), if
    another such unit was near enough to have pushed it in the movement step, where it was then: also one that died
    later in the tick, or that a Transport brought to its caster in its economy phase.
  - **G1**: every Glider that was in the game a tick earlier flies (Locomotion Moving) at a speed between its
    IdleSpeed and its MaxSpeed, its velocity its momentum (its own flight; the push comes on top), and its
    `Object::map_pos` is on the map. One stopped after its flight in the tick (its Attack's target died in 5e) shows
    no move, Stationary, without a goal or a circle, and keeps its speed. A test breaks each rule on purpose.
  - **I2** holds for ground boxes, and an air unit has none. The seed sweep
    (`tests/robustness.rs`) checks beside it that a HoverCraft's box lies on the map (`systems/units.md > Air
    Collision > Map edge`).
  **W1**: a FixedTurnRadiusMovement unit turns in a tick by at most `(|momentum| + a) / MinimumTurnRadius`,
  `momentum` what it carried into the tick and `a` the largest of its accelerations and Deceleration: never in place
  (`testing/invariants/momentum.rs`; 6.11). I3's bound for it is its ForwardMaxSpeed.
  **S1**: a SpeedTurnRadiusMovement unit turns in a tick by at most SpinRate × (1 − `v` ÷ MaxSpeed), `v`
  the slowest speed it can have in it, `|momentum|` less the largest of its Acceleration and Deceleration, at least 0
  (`testing/invariants/momentum.rs`; 6.12). I3's bound for it is its MaxSpeed, forward or backing up.
  **I5 and I7, the hull aim**: a unit without a goal whose Orientation is Turning at the end of a tick
  turned in place toward its aim in it (`movement::turn_in_place`: the step stands every other unit without a goal,
  Maintaining, but in a doorway or in flight), and may have moved in it by at most one tick's Acceleration, the
  push or creep of a spin cut short (6.12, `momentum::spin_creep`). A test breaks it on purpose
  (`tests/hand_of_heaven/hull.rs`). So may a unit a defeat made neutral in the tick, whatever its
  Orientation: the defeat check comes after 5d and stops it (`economy::defeat`), Maintaining as the tick ends.
  The switch (`TestSim::check_invariants`) is on by default, so every test that uses a `TestSim` runs them;
  `sc_sim::testing::invariants` has the checker for tests that step a bare `Sim`.
- **Scenario tests** (`crates/sim/tests/movement_*.rs`, inline ASCII maps): straight move arrives exactly at `ceil(d /
  speed)` ticks; around a wall; through a one-tile gap; two Peacekeepers pass in a 64 su corridor; two Guards head-on in
  it both end `Failed` within a bound; 20 units through a choke all arrive within `2 × path / speed + c`; a group
  arrives, every unit Stationary, and stays so for 100 ticks; an idle unit in the way is passed and never moved; goal on
  a cliff; enclosed unit; an object spawned on the path forces one repath; chase a moving target; three Shift-queued
  waypoints in order; Patrol for three cycles; Hold; Stop. The magic box
  (`crates/sim/tests/group_destinations.rs`, the design's Verification): a line ordered far away arrives as the same
  line centred on the click; a click inside the box converges with nobody failing; a mixed group strings out, fast units
  first; offset destinations on a cliff or off the map are retargeted; a single unit goes to the click.
  Yielding, occupied targets and the schedule (`crates/sim/tests/movement_yield.rs`, the Verification lists of
  the design): a unit walks through its owner's idle group and around an enemy's; two own units head-on in a corridor
  both give up; Hold units, attacking units and units that can't move don't budge; a slowed unit yields at its speed;
  twelve units converge without shuffling or re-routing and then step aside for another unit; a unit three tiles behind
  a wall of Hold units re-routes and gives up, one within 2 GU arrives; a boxed-in unit repaths at 64, 96 and 160 ticks
  and gives up at 208; a unit blocked for less than 1.5 s never repaths; a save in the middle of a sidestep continues
  identically. The 18-v-18 runs (`movement_crowds.rs`) print their counts. Shift-queued group orders
  (`crates/sim/tests/queued_group_destinations.rs`, the Verification lists of the design): a line queued
  far north and back returns as the same line; a queued converge followed by a far queued click moves the blob as a
  blob; a mixed line queued north and back turns at different times and ends in its line; a unit removed on the way
  leaves the others' spots unchanged. Crowds (`crates/sim/tests/movement_crowds.rs`): two blocks of 18 meet
  head-on and at most 2 of 36 give up, with one owner and with two; dense blocks of other shapes and of Guards pass with
  at most a fifth failing; a group walks through its owner's idle block of the same width, which ends within 140 su of
  its places (60 su on average at most) with everyone standing, and an enemy's block never moves. The bounds are loose
  on
  purpose. `World::lane` has its own unit test. Nav: a group's field costs at most the component; shared smoothing gives
  the waypoints of `smooth`; `open_around` implies `box_clear` and `los`; the cells' marks never miss a heading that
  counts as oncoming. DragMovement (`crates/sim/tests/movement_drag/`, `movement/drag/tests.rs`): the speed curve from
  rest and its equilibrium; braking within the bound and an exact landing; a Stop in full flight; a Rugged strip at 96
  su/s
  and back to 192; a wall met at speed takes all its velocity, and the creep along a wall is progress for 400
  ticks; a teleport; rest within reach of a patch and a node without touching them or turning back; a save in full
  flight. Separation (`movement_separate.rs`, the design's Verification): two idle Drones drift apart, one stopped
  inside a mining Drone moves off alone, one on Hold stays, stacks of 2 to 8 on one point and in a corner come apart
  within the bound. Gliders (`crates/sim/tests/air/`, `movement/glider/tests.rs`, `movement/air/tests.rs`, the
  Sparrow's numbers): 64 su/s to 160 in 24 ticks; a 180° turn at full speed on a 200 su radius, within 1 %; a Move's
  point circled on 64 su at IdleSpeed for ever (the Move complete on arrival, the Sparrow idle; a Shift-queued Move
  flies on past the first point to the second and circles it, a queued AttackMove starts there, a queued Stop or Hold
  circles where the Sparrow reached the point); idle, Stop and Hold circle where the Sparrow was, and on Hold it shoots
  what the circle brings into range and arc, never chasing; an AttackMove strafes what it meets and ends circling its
  destination (its loop swings past the leash, which lets the target go; with its SightRange of 8 grid units the target
  is still in sight as it resumes its way, and it takes it again);
  an Attack makes pass after pass over a stationary target, each shot fired within the 45° arc and 3 grid units, flying
  on beyond the range between passes, at MaxSpeed throughout; a lone Sparrow, with no spotter, until its target dies,
  each loop some 500 su from the target, within its sight; a click past the edge circles the edge's point;
  circling by the edge takes it off the map, where it is seen and hit as at the edge's tile; six Sparrows on one point
  keep 32 su apart (drift apart while circling, to 48 su, and two Sparrows strafing one target stay on their lines: the
  design's Verification); under a Shroud cloud an anti-air attack's hits land in full. Separation: only pairs within the
  radius, a HoverCraft kept on the map, ground units never pushed, a unit of the Glider base pushed by a third of a
  HoverCraft's push, and each unit of a pair by its own base's share. The soak (`robustness.rs`) spawns
  Sparrows and gives them orders, and checks G1.
- **Oscillation**: distance travelled ≤ 1.5 × path length + c; reversals of velocity along the path ≤ a small bound.
- **Determinism**: same run twice, per-tick hashes equal; replay round trip; **save at tick k, load, continue**:
  hashes equal (catches hidden unserialized state); **golden hashes** for three scenarios as committed constants.
- **Soak**: seeded random orders, 200 units, random maps, 2 000 ticks: invariants hold, no panic. Every
  move ends within `Movement::give_up_ticks()` and the grace of its last progress, and of the moves that end at most 60 % fail
  in a seed and 35 % overall.
- **Perf**: an `#[ignore]` test printing ms per tick for 500 units on 256×256, plus CI assertions on the counters.
  `air_perf`: forty Sparrows, twenty strafing and twenty crowding one point, for 40 s.
- **Behaviours** (`crates/sim/tests/behaviours_*.rs`, the Verification lists of the design): an attacker stops when
  the gap between the edges is its Range; a chase around a corner until the target is destroyed; a target lost in the
  fog ends the order where the attacker stands; a target across a
  moat ends the order at the water's edge; a second attacker blocked behind the first in a corridor gives up by the
  Failure rule (`attack_behind_friends/ no_room.rs` has the design's
  Verification: Peacekeepers in a corridor; Sabres on a building); an idle unit chases to its leash and returns; Hold
  never moves; a follower keeps up, waits within 8 su, and waits behind a plugged corridor without re-routing; a patch
  ringed by units is reached within 2 GU; an AttackMove group engages and resumes; a Patrol cycles, engages, starts
  where the order before it ended, turns around after a failed leg and ends after two. A soak of 120 units fighting
  under random orders of every kind keeps the invariants, leaves no dangling id and asks for few paths. Its
  checks survive tuning: no unit stays idle in reach of a visible enemy, every order but Hold, Patrol and Follow ends
  once the orders stop, and refused orders, failed moves and path searches stay under stated shares. **I5–I7**:
  a leg is one `Mover::go_to`, an order's or a behaviour's, so a unit may also move, and get its repaths back, when a
  behaviour began a move in that tick.
- **QA**: `TestSim::ascii()` renders the map with units as letters for readable failures; a client path overlay
  (waypoints, destinations, status colours) behind a debug key and flag; client replay playback (`--replay <file>`), so a
  failing sim test's `Replay` can be screenshotted with `--screenshot`.
