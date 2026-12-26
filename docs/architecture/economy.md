# Economy

Read this when you touch banks, income, Supply, gathering rates, costs or recipe timing.

## Economy

The players' banks, power and army caps, the plates' mining, construction, and defeat and the end of the game
(`economy.rs`; `economy/`; `construction.rs`; `factions/gdo/overview.md >
GDOResources`; `factions/gdo/economy.md`; `factions/colonists/overview.md > ColonistResources`). Production has a
section of its own.

- **Banks** are the only resources stored: `Player::crystals` and `Player::supplies`, and the Colonists' refined banks
  `Player::alloys`, `essence` and `flux` (costs in them are *Prices* below; nothing earns them yet). All are `u32`,
  hashed, and `#[serde(default)]` so that older states load. A game starts them at the player's faction's Starting
  Conditions (`Player::starting`; `StartingConditions`; see *Sim scenarios and tests*): a GDO or Colonists player's at
  100 Space Crystals and the rest at 0, a Syndicate player's at 100 Space Crystals and 1 Supply, a Cults player's all at
  0. `DebugCommand::SetResources` sets all five (`Player::set_banks`; the refined ones `serde(default)` in command files
  too), and `Player::banks` reads them as one `Banks`. Pay with `Player::spend_crystals`, which refuses when the bank is
  short and leaves it as it was; credit with `Player::credit_crystals`, which saturates (only a debug command fills a
  bank that far, and input never panics the sim). Every refund goes through `economy::Refund` (`Full`, or `Ready`: 75 %
  rounded down). Supplies pay for an Agent's Tunnel (*Agent-built Tunnels* below: `Player::spend_supplies`,
  `credit_supplies`); nothing else costs them yet.
- **Prices** (`economy::Price`: Space Crystals, Supplies, Flux, Alloys, Essence and Recruits): a cost in several
  resources (a `Recipe`'s `cost`, `supplies`, `flux`, `alloys` and `essence`, `Recipe::price`; a technology's,
  `economy::price::tech_price`) is paid all or none (`Player::pay`), each bank deducted. The gate refuses it with the
  first bank short (`Price::shortfall` against `Player::purse`, `Reject::insufficient`: Space Crystals, Supplies, Flux,
  Alloys, Essence), group production counting what the ones before it took (`Banks::less`), and a refund gives back each
  figure (`Refund::of_price`: for `Ready`, 75 % of each rounded down). The Colonists' designed costs in Alloys, Essence
  and Flux stay in their defs; while `ColonistsRules::refined_as_crystals` is on, as the built-in rules have it
  (`factions/colonists/overview.md > ColonistResources`), every price is charged with them as Space Crystals
  (`Price::charged`, `Price::folded`) wherever it is paid, checked, refunded or shown (the client's `Conditions`), and a
  Warp In or a stage upgrade keeps what it charged (`Transform::paid`, `StageUpgrade::paid`; a `Transform`'s saved as
  one number while it is Space Crystals alone), so that its refund follows it. Tests: `economy::price`'s,
  `tests/colonist_costs.rs` (the charges on the built-in rules) and the `rules` program's `refined_costs.rs` (the
  designed costs, the switch off).
- **Power and the army caps are derived** from the objects whenever they are asked for, never stored, so they can't
  drift. `Sim::power(player)` is a `PowerSummary`: `generated` and `consumed`, the HUD's used / available.
  `Sim::army_cap(player)` is an `ArmyCap { resource, used, available }` for the player's faction (`economy/army.rs`;
  `None` only for a player not in the game): the GDO's Unit Control, out of `GdoRules::unit_control_cap`; the Colonists'
  Beacon Capacity, out of min(`ColonistsRules::beacon_capacity_cap`, `ColonistsRules::beacon_capacity_per_building` ×
  their Colonists structures, a Beacon under deployment left out until it completes, *Beacon Deployment*); and the
  Syndicate's **Tunnel Space** (`economy/army/tunnel_space.rs`; `factions/syndicate/tunnel_area_and_space.md > Tunnel
  Space`), out of min(`SyndicateRules::tunnel_space_cap` 200, ⌊the unused tunnel-region cells of the player's Tunnels /
  `SyndicateRules::cells_per_tunnel_space` 4⌋): each Tunnel's region is its Tunnel Area at its current tier less its own
  footprint (`tunnel::area::region`: 48, 84 and 128 cells), every cell counted, on the map or off it, Drillable or not;
  a cell is used when an underground structure of the player's or a neutral one stands on it, cell by cell, never
  another player's. The regions are summed Tunnel by Tunnel, as the formula reads. And the Cults' **Unit Control**
  (`economy/army/cults.rs`, `recruitment.rs`; `factions/cults/structures/recruitment_hall.md > Cults Unit Control HUD
  Display`): available is the sum of their completed Recruitment Halls' capacities, each rounded down (so two Halls of
  6.6 give 12); used is their Halls' usage, the entries of every unit's lineage that name them and each Hall's Recruit
  in production, plus their orphaned points, the entries whose Hall is gone and the points of a Cults unit's cost that
  no entry stands for (a Recruit no Hall produced, on a custom map or by debug, is an orphan from the start), the units
  held off the map counted too. **A unit costs only in its own faction's resource** (`ArmyResource::cost_of`; the
  Director's decision): another faction's unit, which only a debug or a Custom game gives a player, costs 0 in it, both
  ways (`economy/army.rs`'s `another_factions_unit_costs_nothing_in_either_direction`), so the Recruit's and the
  Peacekeeper's shared `unit_control_cost` field never mixes the GDO's and the Cults' Unit Control. Used is the
  `ArmyResource::cost_of` of the player's units plus, for a resource that `reserves`, their producers' units in
  production (for the GDO; the Colonists and the Syndicate: `Production::in_production`; the unit at the front once its
  progress has begun; a finished one waiting inside included; a unit only queued; or waiting at 0% for room; takes
  nothing). A unit whose vehicle deploy has taken its first frame costs what its type becomes
  (`vehicle_deploy::frames_started`; `factions/gdo/units/prospector.md > Deploy into Outpost (ability)`): a
  Prospector's Unit Control is released in the tick of its deploy's first frame, past its braking and its turn to the
  site's Side B, the Outpost costing none; the frame is taken in the step before phase 5a, ahead of the economy phase,
  so a production waiting for that room starts in the same tick. The deploy can't be cancelled, so nothing takes it
  back. The other pairs (the Artillery Rig, the Laser Battery, the Subterranean Transport) cost the same as either
  type. The Cults' Unit Control reserves nothing (`ArmyResource::reserves`): a Hall counts its own Recruit in
  production, and a unit trained of Recruits embodies their points (*Production > Pool buildings*). The cap is checked
  when a unit's production would start, never when it is queued (*Production*), but for the Cults', which is for display
  only and makes nothing wait (the global total is shown only). Capacity that falls below what is used leaves the units
  and the unit in production alone, and no new unit starts until there is room (and the design).
  `Sim::unit_control(player)` is the GDO's used figure alone, which the HUD reads. A building counts from its placing
  tick to its last (the leaving tick excluded), because it is among the objects in between. Each call walks the objects
  once.
- **Speed in fixed point**: `RATIO_ONE` (2^16) is 100 %. `PowerSummary::ratio()` is
  `min(RATIO_ONE, ⌈generated × 2^16 / consumed⌉)`, and `RATIO_ONE` without consumers. `PowerSummary::speed(kind)` is
  what a structure of that kind advances in a tick: the ratio for a consumer (negative Power), `RATIO_ONE` for any
  other (power producers run at full speed). A task of `n` frames at full speed is done when its
  progress reaches `n × RATIO_ONE`, and the rest carries over. Rounding the ratio up gives an exact ratio its exact
  tick count: at 30/51 the k-th 48-frame cycle ends in tick ⌈81.6 k⌉.
- **Recipe timing** (the Director's convention, for every recipe: construction, production and any to come):
  progress accrues in the tick in which the command applies, since the commands apply before the economy phase of
  their tick. A recipe of `N` frames ordered in tick `t` at full speed completes in tick
  `t + N − 1`, and what it makes can be used from tick `t + N`: a ready building placed, a produced unit acting (it
  comes into the game in tick `t + N − 1`, and the spawn-tick rule has it act from the next). So a Generator (15 s)
  ordered in tick `t` is ready at the end of tick `t + 479` and can be placed in `t + 480`, and a Peacekeeper (7 s)
  trained in tick `t` is released in tick `t + 223`. A constructor or producer that comes into the game
  in tick `t` starts on its recipes in `t + 1` (spawn-tick rule).
- **Mining** (`economy/mining.rs`, `factions/gdo/economy.md > ExtractionPlate`): a structure with a `MiningDef`
  (`StructureDef::mining`: the plate) that stands on a patch has an `Extractor { patch, cycle }`, linked in
  `Sim::insert_object` once both are in the game, whichever comes first; a plate on bare ground (a debug spawn's) or
  without an owner mines nothing. Each tick the cycle advances by the owner's ratio. When it reaches
  `cycle_ticks × RATIO_ONE` (3 s), the plate pays its owner a whole load: 10 while the patch holds 10, then what
  is left, then the residual 1 forever (`SimEvent::PatchDepleted` when the patch reaches
  0, and it stays under the plate). Spawn-tick rule: a plate placed in tick `t` pays first in tick `t + 48`.
- **Gathering** (`economy/gathering.rs`; `orders/gather.rs`; `sim/workers.rs`; `factions/colonists/units/drone.md >
  Gathering`; `factions/colonists/economy.md > Egress Node > Drop Off`): a unit type with a `WorkerDef`
  (`UnitDef::worker`: the Drone's CarryCapacity 8, MiningDuration 32, DropOffDuration 2, the two reaches of 8 su and its
  search radius) is a worker, and a structure type with `StructureDef::drop_off` (the Egress Node, the Tunnel) takes its
  loads. `Object::worker` (`Worker`) holds only what outlives an order: the load and the AssignedDropOff (the patch a
  Gather goes back to is the one its order names). The job is an order and its behaviour (see *Behaviours > Gathering*),
  and **the timed work is part of the order's state** (`GatherPhase::Mining { done, load }`, `DroppingOff { done }`), so
  an order that ends takes its unfinished work along and frees the patch at once. `gathering::step` counts the frames in
  the economy phase, by *Recipe timing*: a worker that reaches its patch in tick `t` holds its load (`min(8,
  remaining)`, taken from the patch) at the end of tick `t + 31` and the patch is free in `t + 32`; one that reaches its
  drop-off in tick `t` is paid at the end of `t + 1` (`SimEvent::ResourcesDelivered`). A patch emptied this way leaves
  the map in the same tick, unless a plate stands on it; workers never gather a plated patch. **The Drone's mining time
  is per resource** (`LoadDef::per_resource`, `LoadDef::ticks_for`; `factions/colonists/units/drone.md > Gathering`): a
  full load's time is its carry (`CarryCapacity` plus `Effect::Carry`, Compact Storage,
  `factions/colonists/structures/structural_analyzer.md > Research`, read by `TechEffects::carry`) × the time per
  resource × the research's `Effect::Work` ratio (Plasma Drills, `factions/colonists/structures/fusion_core.md >
  Research`), in integers, rounded up. A last load smaller than the carry takes that full load's time all the same
  (`systems/mechanics/gathering.md > Last load of a patch`): the time per resource sets only a full load's length. A
  load's size (the carry, or what the patch has left) and time are fixed at its first mining frame in
  `GatherPhase::Mining`'s `load: Option<MiningLoad>`: `None` is the plain full load (saved and hashed only when
  `Some`). Other workers keep the whole `MiningDuration` per load.
  `Sim::returning_drones(node)` is the Egress Node's F. **Worker types and drop-offs are data**: a `WorkerDef` has a
  `LoadDef` per resource (`crystals`, and `supplies`, the Agent's: 1 a trip, 3 s to pick up and 3 s to unload,
  reaches of 8 su to pick up and 9 to unload, `WorkerDef::load(Resource)`), `shares_patches`, `drop_off`
  (`DropOffChoice`: `Assigned`, the Drone; `EachReturn(Nearest)`, chosen as each return starts, `StraightLine` for
  the Agent, and `EdgeToEdge` for the Recruit), `search_radius` and `pass_through`; `StructureDef::drop_off` is
  `None`, `DropOff::Anywhere` (the Egress Node, the Storage) or `DropOff::Hatches { crystals, supplies }` (the
  Tunnel: Sides B and D; `DropOff::hatch`).
  `Worker::resource` (`defs::Resource`, Crystals by default) is what the load is, kept in saves and hashed only while it
  is Supplies; a delivery credits the bank of its resource, and `SimEvent::ResourcesDelivered` says which.
  `economy/stations.rs` is the station's side of a pick-up: the Supply taken as the pick-up ends, and the notification
  of an empty station (see *Behaviours > Gathering*). `economy/drop_off.rs` turns that into a `DropPoint` for a resource
  (`drop_point_of(object, resource)`: shape, centre, side) and has **the hatch square** (`hatch_offset`, `hatch_tile`,
  `hatch_square(tunnel, Resource)`, also `tunnel::hatch_square`): the middle tile of the side, of two middle tiles the
  one farther from Side A, read off `sides()` so that it turns and flips with the structure; the client draws the
  hatches there. The Agent: 50 a load, 4 s of mining, 4 s of unloading, reaches of 8 su to mine and 9 to unload;
  alone it delivers every 256, 264, 284, 304, 328, 348 and 368 ticks at 0 to 6 GU from hatch to patch, edge to edge
  (the design's table: 8.0 to 12.0 s over those distances; all within 15%). **Measured with DragMovement**
  (`tests/gathering/`, `tests/gathering_soak.rs`; nothing is tuned to the design's table): one Drone with its patch 2
  GU from the node, edge to edge, delivers every 132 ticks, 1.94 Space Crystals per second (`tests/gathering/trip.rs`).
  On the reference field (8 patches in a row, the node 2 GU south of the middle), with gathering Drones passing through
  each other, nothing jams: 4, 8, 12, 16, 20 and 24 Drones dealt out over the patches give 7.7, 14.3, 21.7, 28.7, 29.3
  and 32.0 per second, and sent by one right-click 7.7, 14.4, 21.2, 26.1, 29.3 and 30.9 (`saturation_curve`). Three
  findings for the economy oracle: 24 Drones dealt out saturate 8 patches; a Drone sent on from an occupied patch to
  the nearest free one often finds that taken too when it gets there (the longest one of 24 went between two
  deliveries is 281 ticks dealt out and 642 sent by one right-click, within 960 ticks, 30 s: it
  swings with any change to the movement); and the waiting Drones' re-check costs income: with it switched off, sent by
  one right-click the curve is 0.4 to 2.5 per second higher from 14 Drones on and the worst gap up to 290 ticks shorter,
  dealt out 0.7 to 0.8 higher with 18 to 22 Drones (the patch a waiting Drone leaves for is usually one whose own Drone
  is on its way back to it).
- **Removal** (`Sim::remove_objects`): a plate takes its patch along if that is depleted, in the same tick, which
  opens the tile (the caller's grid sync covers it); a patch with crystals left stays, uncovered.
  A plate whose patch is removed (only a debug command does that) loses its extractor. `testing::referenced_ids`
  lists the extractor's patch, so `dangling_references` checks it.
- **Construction** (`construction.rs`; `sim/construction.rs`; `factions/gdo/structures/deployment_center.md`;
  `factions/gdo/economy.md > ExtractionFacility`): a structure type with a `Constructs` list
  (`StructureDef::constructs`: each `Recipe` a building, its cost and its frames) is a constructor, and its object has a
  `Constructor`: `Idle`, `Constructing { kind, progress }` or `Ready { kind }`, one building at a time and one ready at
  most. `Command::Construction` drives it (see *Commands, events and replays*): Construct pays the cost as it applies,
  the cancels refund through `Refund` (`Full` while constructing, `Ready` once ready), and so does a constructor that
  leaves the game (in `Sim::remove_objects`, for a destruction and a debug removal alike), each refund with a
  `SimEvent::ConstructionCancelled` (the constructor, the building and the refund) for the interface's feedback. Each
  tick `construction::step` advances a construction by its constructor's `PowerSummary::speed`: the Deployment Center, a
  producer, at full speed whatever the power, the Extraction Facility at the ratio; at `frames × RATIO_ONE` it is ready
  (`SimEvent::ConstructionCompleted`), by *Recipe timing*: a Generator ordered in tick `t` is ready at the end of tick
  `t + 239`, a plate at 30/51 at the end of `t + 679`, and a Place can apply from the next tick on. Place inserts the
  ready building where `Sim::placement_check` allows it as the command applies: it counts for power and the build area
  at once, the true grids take it in phase 5b of its tick and its owner's planning grids at the end of it, and it works
  from the next tick on. `construction::recipes(kind)`, `Constructor::{current, ready, frames_done}` and `Sim::validate`
  are what a client needs for its menus. A Construct checks the building's prerequisites as it starts (*Tech
  prerequisites*). Not built: ConstructionHP. The Defense System constructs its Missile Turrets as the Extraction
  Facility its plate (`StructureDef::constructs`; `factions/gdo/structures/defense_system.md`): one at a time, 100 Space
  Crystals and 15 s each, at the ratio as a consumer, placed in the GDO build area. Tests:
  `crates/sim/tests/defense_system/` (`building.rs`, `flow.rs`, `turret.rs`).
- **Warp In** (`transform.rs`; `sim/transform.rs`; `factions/colonists/economy.md > Warp In`): a Beacon transforms in
  place into a building of its Constructs List (`StructureDef::warp_in`, `transform::warp_in_recipe`).
  `ConstructionCommand::WarpIn { kind, orientation }` names one Beacon, which pays the cost at once and becomes the
  building through `Sim::change_kind`, on the footprint `transform::warp_in_footprint` derives (see *Placement and the
  build area > Methods*). The object is the building from its first frame, its whole footprint solid, and
  `Object::transform` (`Transform`: what it was and where, its progress of `total` frames, what it paid) runs until it
  is complete. `Sim::step_transforms` advances it by `RATIO_ONE` a tick (the Colonists have no power), by *Recipe
  timing*: ordered in tick `t`, a WarpInTime of `N` frames completes at the end of `t + N − 1`
  (`SimEvent::TransformCompleted`) and the building works from `t + N`. Its maxima interpolate (`Object::max_hp`,
  `Object::max_shields`: from the Beacon's maximum towards the building's as progress rises), and its HP and Shields
  rise by what their maxima rise (`transform::follow_max`: damage stays taken, whenever it was taken; the Shields, which
  regenerate up to the maximum now). Until it is complete it holds its functions back (no production, drop-off or
  abilities; the gate refuses a Train and a drop-off at it; a portal takes a rally point meanwhile over the design's it
  has no rally point: *Production > Rally points*), but it counts for defeat and keeps providing its 5 Beacon Capacity.
  `ConstructionCommand::CancelTransform` turns every transforming object named back into what it was, on its old tiles,
  with the fraction of its HP it had and at least 1, and the fraction of its Shields with no minimum
  (`transform::keep_fraction`), and refunds `Refund::Ready` of what it paid (`SimEvent::TransformCancelled`); a
  destroyed one refunds nothing.
- **Beacon Deployment** (`deploy.rs`; `orders/build.rs`; `sim/deploy.rs`; `sim/builds.rs`;
  `factions/colonists/economy.md > Beacon Deployment`): a Drone walks to a site and transforms in place into a Beacon,
  by the Warp In's machinery. `OrderKind::Deploy { origin }` (the Beacon's 2 × 2 footprint, `deploy::site`, never
  turned; Shift queues it) goes to one Drone; the gate checks its site on what the player knows (see *Placement and the
  build area > Methods*). In phase 5a the Drone heads for the footprint's centre (`orders::build`, the walk a Build
  shares); its walk is over once its move ended, or when it found no way forward for `Movement::jammed_ticks` while
  overlapping the footprint. Then `Sim::step_deployments` (see *Tick pipeline*) checks the site on the truth: if the
  Drone overlaps the footprint (`deploy::on_site`) and it passes, the Drone becomes the Beacon on the footprint,
  wherever it stood, the same object (its footprint claimed in 5b of that tick), transforming `from` the Drone without
  `from_placement` (`deploy::BEACON_DEPLOYMENT`: 3 s, no cost), its first frame that tick; else the order fails,
  the Drone idles and its next queued order starts (`SimEvent::DeployFailed`, its problems empty if the Drone stopped
  short). Its HP interpolate from 20 to 120, and its Shields, kept from the Drone, follow their maximum (10 to 10), as a
  Warp In's do; only Cancel Deployment (`CancelTransform`) applies, and turns it back into the Drone at the footprint's
  centre, with no order and the fractions of its HP and Shields. It frees the Drone's 1 Beacon Capacity as it starts and
  provides the Beacon's 5 only at completion (`Object::is_deploying`; `economy::army`; a cancel takes the 1 back even
  over the cap). It counts for defeat. The Drone's load stays in `Transform::load`, is lost at completion and returns
  with a cancel.
- **Agent-built Tunnels** (`orders/build.rs`; `sim/builds.rs`; `sim/sites.rs`; `construction/site.rs`;
  `factions/syndicate/units/agent.md > Building`): `OrderKind::Build { kind, origin, orientation }` is the kind-generic
  worker build. It goes to the one unit named that builds `kind` (`UnitDef::builds`, `construction::site::builds`),
  which walks to its site as a Drone does, and on arrival starts a site there (*Object model > Sites*) or fails. **The
  price** (`factions/syndicate/tunnels.md > Cost Scaling > Construction Cost`; `SiteDef::price`,
  `SitePrice::SuppliesPerOwned`) is `Sim::build_price(player, kind)`: a Supply for each structure of the kind the player
  has, sites included, and for each Build of the kind among their units' orders (the lingering ghosts). It is paid as
  the order is given (`Sim::give_order`, `pay_build`); the gate refuses what the bank can't pay
  (`Reject::InsufficientSupplies`), counting what the orders it replaces give back. **Refunds** are the price once the
  order has gone, the current top price, not counting the order itself: for an order replaced (`Sim::drop_orders`), gone
  with its worker off the map (`take_off_map`) or out of the game (`remove_objects`), or failed on arrival
  (`SimEvent::BuildRefunded`), and for a site cancelled (`Sim::cancel_site`, `SimEvent::SiteCancelled`); a destroyed
  site gives nothing back, nor do a defeated player's orders. So **the books** hold: the Supplies spent less those
  refunded equal the formula's total for what the player has, whatever the order of starts and cancels. A site completes
  after `SiteDef::frames` (480), its worker going where `SiteDef::builder_goes` says (into the network); cancelled or
  destroyed, it lets its worker out at the footprint's centre, idle, with its load (`Sim::release_builders`, on the
  removal path).
- **No Agent-built Laser Turrets**: an Agent builds Tunnels alone (its `UnitDef::builds`), and the gate refuses its
  Build of anything else (`Reject::NoWorkers`). The turret an Agent once built (its price in Space Crystals at the
  order, its Agent out beside it, no operation slot, its visible site) went with it; a turret is the Tunnel's
  ExpandMenu's alone (*Object model > The pop-up form*). What it brought stays where another builder uses it: the price
  in the def's resource (`construction::site::BuildPrice { resource, amount }`, `SitePrice::Crystals`), a Cults
  building's, refunded whole by an order that goes and 75% of it rounded down by a cancelled site
  (`BuildPrice::cancelled`, `Refund::Expansion`), the gate's `Reject::InsufficientCrystals`, and a worker's Build
  checked for its TechPrerequisite at the order (*Object model > Tech prerequisites*).
- **Cults construction** (`sim/builds/shared.rs`; `crate::spot_work`; `sim/spot_work.rs`; `orders/assist.rs`;
  `sim/sites.rs`; `placement/wall.rs`; `factions/cults/economy.md > Cults Building Mechanics`): Recruits build together,
  from outside. The Recruit's `UnitDef::builds` (Hall, Storage, Armory, and the Gunworks, the Grease Pit and the
  Scrap Hangar, `tests/cults_construction/tech.rs`) and each structure's `SiteDef` (price, frames,
  `BuilderGoes::Outside`) are data, so a further Cults building is a def alone: every Cults structure has its site, and
  its slice adds it to `builds`; `UnitDef::shares_builds` is what makes a worker's Builds shared.
  - **The ticket** (`Ticket`): a Build given to several such workers is one order they each hold, current or queued, by
    its owner, kind, origin and orientation, derived from the orders: one ghost, one structure for the price, paid once
    as it is given (`Sim::give_shared_build`), refunded once if its last holder lets it go before the site starts
    (re-ordered; killed; failed together), never after. The gate (`Sim::check_shared_build`) takes the whole group, no
    `Reject::SeveralConstructors` (it stays for Drones and Agents), and checks the site with the group left out
    (`Sim::group_build_check`).
  - **The site** starts at the first holder whose walk ends within `Construction::build_reach_su` of the footprint
    (`Sim::arrive_together`, in the arrivals' step), on the truth check (`Sim::arrival_check_without`), checked twice:
    with nobody left out it starts; else with the ticket's holders left out, any other unit on it, of any player, or its
    ground fails the whole ticket, refunded once, and nothing retries; else only its own Recruits stand on it, current
    or queued holders, and it waits, checked again each tick, as they walk off to their spots (a walk ended on the
    footprint looks again, `Sim::step_spots`, so none stands still there). It starts at 10% HP; every holder's Build
    becomes `OrderKind::Assist(site)`, queued ones too. It gains a frame a tick for each unit on an Assist of it within
    reach with its walk over (`spot_work::counts`; the design's Recruit-frames: those walking or waiting add nothing),
    so n Recruits build n times as fast and none stall it, its progress and HP kept; complete, `SimEvent::SiteBuilt`,
    its builders' Assists end and they go on to their queued orders or idle. X refunds 75% (`Sim::cancel_site`).
  - **The spots** (`crate::spot_work`): each worker claims its own spot as it gets the order, in its
    order's state: the part of the builders' wall nearest it (`placement::Wall`, its box `Construction::build_standoff_su` off the
    footprint), or else the nearest free part along the wall either way, clockwise first, a room (its box and the
    standoff) from the others' (`Claim::keeps`); with the wall full, it waits on a row from the third out (row 1 kept
    free, the way round) and doesn't count. It walks round the footprint and the others' rooms: along the row outside
    its spot's, by that row's corners, and in from there (`Sim::leg`); walks press on (`Mover::press_on`). The count
    of those at work and the claim are written over an order and its target, and Repair reuses both
    (*Repair* below).
  - **Assist** (`OrderKind::Assist(site)`, `orders/assist.rs`): of an own site built from outside, by its builders
    (`Reject::NotASite`, `Reject::NoWorkers`); the right-click on such a site (`orders::resolution`).
- **Repair** (`crate::hp_restoration::repair`; `orders/repair.rs`; `sim/repairs.rs`; `tuning/repair.rs`;
  `factions/cults/units/recruit.md > Repair`; `factions/syndicate/units/agent.md > Repair`): one mechanism for every
  repairer, its rules in `crate::hp_restoration::repair`'s docs.
  - **Who repairs what** is data, `UnitDef::repairs` (`RepairDef`, `None` for a type that repairs nothing; a unit's,
    not a worker's: the Field Engineer repairs but gathers nothing): the Recruit and the Field
    Engineer `RepairTargets::OwnBuildingsAndVehicles`, paid; the Agent `RepairTargets::Kinds`, the Tunnel free and
    the Laser Turret paid (`RepairPayment`); the Drone and every other type nothing. A vehicle
    (`repair::is_vehicle`) is a unit of neither infantry base that isn't a glider, by its movement; a building is a
    structure but for the underground expansions, which no one repairs (they regenerate, below).
    `repair::payment(repairer, target)` is the one rule, `repair::repairs` its answer.
  - **The terms** (`repair::terms`): from what built the kind, its site (`SiteDef`: a Cults building's; the Tunnel's 30
    s at every tier), its expansion's build (`ExpansionDef`: the Laser Turret's) or else the first
    `Recipe` that makes it in the registry's order (a vehicle's Space Crystals only), shared out by
    `Repair::repair_time_share` and `Repair::repair_cost_share` (half and half, placeholders): MaxHP / frames a tick per repairer. A
    repairer that pays pays Space Crystals, so a price in another resource (the Tunnel's Supplies) is repaired for free
    or not at all (placeholder).
  - **The target** (`repair::can_repair`, `Sim::can_repair`): another object of the repairer's owner's, complete (no
    site, nothing transforming) and below its MaxHP (`repair::damage`, repair's one read of a MaxHP: the one with its
    Augmentations, `Object::max_hp_with`), of a kind its type repairs. The gate (`Sim::check_repair`)
    keeps the units that can, else `Reject::CantRepair(target)`; `Sim::aimed` gives the kind as `Aimed::repair` for
    the right-click (*Commands, events and replays > Default orders*).
  - **The order** (`OrderKind::Repair(target)`, `RepairWork`): at a building the repairer works from its own spot beside
    the footprint (`RepairWork::Spot`: the spots' step, as an Assist's, *Cults construction*), a Tunnel and a lowered
    Laser Turret alike, which nothing of a repair raises; at a vehicle it follows it (`RepairWork::Follow`,
    `travel::approach` within `Orders::proximity_su`, inside `Construction::build_reach_su`).
  - **The step** (`Sim::step_repairs`, *Tick pipeline*): each unit whose current Repair's target it can still repair,
    within reach of its edge with its walk over (`spot_work::at_work`: a footprint, or a vehicle's Silhouette), restores
    its share, so that n repairers give n times the rate; the free ones first, then those that pay, in whole crystals as
    the HP enters each step of the price (`repair::step_of`, ceil(HP × price / MaxHP), and `top_of_step`), with no state
    of its own, a bank short of one stopping the HP at the top of the last step paid. The tick's sum is pure
    (`repair::restore`, given a `repair::Crew`): each repairer adds its speed at its owner's research (1.0 without any:
    its repair time's `Effect::Work` ratio inverted, `crate::tech_effects`), and the paying ones pay the price per HP ×
    the dearest of their `Effect::RepairPrice` ratios (placeholder), so that a repair in two thirds of the time at two
    thirds of the price per HP spends as fast as the base and costs two thirds of it
    (`factions/gdo/structures/career_campus.md > Mechanical Expertise`; `systems/mechanics/hp_restoration.md`; test
    `a_faster_cheaper_repair_spends_as_fast_as_the_base`). The Repairs end (`Sim::end_work`,
    the queued orders going on): all of a target's at full HP, all its paid ones when the bank runs out (those on their
    way too, placeholder), any whose target no longer suits it (not its owner's: a neutral turret; at full HP; no longer
    complete), and on the removal path any whose target left the game.
  - **Measured** (`tests/repairs_perf.rs`, ignored, release): 40 Recruits repairing 10 Armories from 1 HP, 12 rounds,
    a mean of 0.025 ms and a p99 of 0.09 ms a whole tick, the economy phase's 0.003 ms (load average 1.4 to 4.4).
    `structures_perf` (no repair in it) pays the repairs' and the regeneration's walks of every object: 3 µs more in
    the economy phase, 0.355 to 0.360 ms a whole tick (+1.3%, 8 interleaved rounds against build).
- **Expansions' regeneration** (`Sim::regenerate_expansions` in `sim/expansions.rs`; `crate::hp_restoration::regeneration`;
  `tuning::tunnel::Tunnel::expansion_regen_per_second`; `factions/syndicate/structures/README.md > Tunnel Expansions`):
  no one repairs an expansion, which heals itself instead. Each complete underground expansion of its owner's with a
  parent Tunnel (`tunnel::area::parent`: one of its owner's in operation whose area contains it) regains 1% of its MaxHP
  a second (placeholder), always on, under fire too; a neutral one decays instead (*Object model > Losing Tunnels*); the
  Laser Turret, which isn't underground, regenerates nothing (Agents repair it, placeholder). `regeneration::regenerate`
  is the one rule of HP regained as a share of MaxHP a second, the network's held units' too
  (`network::Held::regenerate`), up to the MaxHP with a unit's Augmentations (`Object::max_hp_with`).
- **Adding to the economy**: put the new step into `economy::step` at its numbered place, advance
  progress by `PowerSummary::speed` from the tick the command applies (*Recipe timing*), take costs with
  `spend_crystals` when the command applies, and give refunds through `Refund`; `construction.rs` is the pattern.
- **Defeat and the end of the game** (`economy/defeat.rs`; `core/game_rules.md >
  Defeat Condition`; `core/game_rules.md > On Defeat`; `core/game_rules.md > End of Game`):
  - **Defeat**: a player is defeated in the tick their count of owned structures drops to 0 (every structure
    counts, plates included): `defeat::step` compares the owners of structures as the tick started with those as it
    ends, so a player who never owned a structure (a sandbox's) is never defeated, and nobody is once the game is
    over. `Player::defeated_at` (hashed, `#[serde(default)]`), `SimEvent::PlayerDefeated`.
  - **The Arena's rule** (`core/arena.md > After a fight`): with `SimConfig::defeat_when_nothing_left` a player is
    defeated when they own no unit and no structure, counting those on the map and those held (`Sim::held`:
    in a Bunker, an Armory or a Tunnel Network); Mirage illusions, launched drones and mines don't count. The owners at
    tick start and `defeat::step` count this way; the outcome and events are unchanged.
  - **Power-free** (`core/arena.md > Setup`): with `SimConfig::power_free`, `economy::power::summary` and `summaries`
    count every consumer as 0 and every ratio is full, so structures, turrets (`combat/power.rs`), production and
    `Sim::power` work with no Generator; a Syndicate structure that needs a parent Tunnel is active without one
    (`popup::is_active`, `active_in`), the Laser Turret being the only defensive one. Off by default.
  - **Leaving** (`core/game_rules.md > End of Game`, leaving a game is a defeat): `Command::Leave`, which the gate
    accepts from a player in the game, not defeated, while it isn't over. The commands phase hands its leavers to
    `defeat::step`, which defeats them with the players whose structures are gone, in the same tick, structures or not:
    the same `defeated_at`, event, On Defeat and end of game. The leave adds no state (it lives within its tick), so no
    hash or golden moves. A leaver's buildings become neutral right after (`Sim::abandon_buildings`, `sim/abandon.rs`,
    Placeholder (not in the design)): each left as a destroyed Tunnel leaves its expansions
    (`Sim::abandon_building`: queue
    refunded with its cancels, rally cleared, a pop-up turret lowered, attacks dropped), a Syndicate expansion
    decaying too.
  - **On defeat**: the player's remaining objects, units only since they own no structure, become neutral (`owner:
    None`): orders cleared, attack disengaged, mover stopped, and `Mover::repath` (see *Navigation > Path knowledge > No
    owner*). Neutral, they give no vision, never auto-target and are never auto-targeted, never yield, and any player
    may destroy them with an explicit Attack. A raised Riot Shield stays raised, and an attack already Firing or in
    Cooldown runs its course. No producer is ever handed over: a defeated player owns none, but for a leaver, whose
    buildings are abandoned first (*Leaving*). The gate refuses every
    command of a defeated player (`Reject::Defeated`), and a debug spawn of an object for them, so a defeated player
    owns nothing for good. Their units in a Tunnel Network are destroyed instead (`Sim::clear_defeated_networks`). A
    Syndicate player's expansions that a lost Tunnel left neutral no longer count, so losing the last Tunnel defeats a
    player with no other structure (*Object model > Losing Tunnels*; whose stranded-unit rule takes the network units
    first; in the removal).
  - **Sides**: the sim has no team or alliance data yet (fixed teams are deferred, `core/map_editor.md > Map Types >
    Custom`), so every player is their own side (`defeat::allied`) and `Sim::allies` is empty. Teams go there.
  - **The end**: the defeat that leaves at most one side standing ends the game in its tick: `Sim::outcome()` is
    `Outcome { tick, winners }` (hashed, serialized, `#[serde(default)]`), after the tick's `PlayerDefeated`s comes
    `SimEvent::GameOver { winners }`. The winners are the side left standing, its defeated members included.
    When the last sides fall in the same tick nobody wins: the game is a **draw** (`Outcome::is_draw`; the
    outcome without winners; derived; so the state and its files are as they were), and every player sees Draw,
    those defeated before it too. From then on the gate refuses every command (`Reject::GameOver`). The sim would
    step on if asked; the client stops it (see *Client architecture > Sim driver*).
  - **Leaving for the results screen** is the client's (`hud/results.rs`, see *Client architecture > HUD*):
    the sim runs on as before, and a player whose side fell while the game goes on is simply no longer shown it.
