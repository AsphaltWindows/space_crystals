# Production

Read this when you touch producers, queues, Airfields, rally points or how units and buildings are made.

## Production

Producing structures, their rally points and the exit doorways (`production.rs`, `production/`, `sim/producers.rs`, with
the gate's rules in `sim/producers/queuing.rs`, the release in `sim/producers/release.rs` and the step in
`sim/producers/step.rs`, the army caps at production start; `factions/gdo/structures/barracks.md`, `core/entities.md >
Structure Type > Exit Doorway`; the Colonists' portals: `factions/colonists/structures/robo_portal.md`,
`factions/colonists/structures/bio_portal.md`; their energy doorway, `factions/colonists/structures/README.md >
Portals > Portal Exits (energy doorway)`).

- **State**: `Object::production` (`Production`: the BuildQueue, whose head is the unit in production, so the
  limit `Production::queue_limit` (20) includes it; its entries `QueueEntry`s, a unit or a pool building's
  Release, an Altar's augmentation order, or a Temple's research, a unit's
  written as its kind alone so the
  files and hashes from before are as they were; its
  progress in `RATIO_ONE`s, a Recruitment Hall's in tiles; the rally point; a Hall's completion tick, `completed_at`,
  hashed and saved only while not 0; a pool building's `reserved` units, entry by entry, hashed and saved only while
  any). What a type produces is `StructureDef::production` (`ProductionDef`: its exit rule, `ExitRule`, the
  `Recipe`s: kind, Space Crystals, frames, and for a Hall its `RecruitmentDef`). `Sim::production_status(id)` is what
  the interface shows: the entry, the progress out of its total, `waiting` (finished, held for the doorway) and
  `blocked` (the army cap the unit
  at the front waits for at 0%). `Production::blocked`, the stored mark of that wait, is hashed and
  saved only while true (`#[serde(default, skip_serializing_if)]`, as `Mover::momentum` is while non-zero), so that the
  games without a wait, the goldens among them, keep their hashes.
- **Commands**: `Command::Production { objects, command }` with `ProductionCommand::Train(kind)`,
  `CancelProduction` and `SetRally(Target)`, a pool building's `TrainFrom { kind, from }` and `Release(from)`,
  an Altar's `Augment { kind, from, order }` and `ReleaseOf { kind, from }`, of a unit of a type
  and a kind, and a Temple's `Research(tech)`; the gate's rules are in *Commands, events
  and replays*.
- **Costs**: a unit's Space Crystals are paid when it is queued, and only they and room in the queue are checked then.
  Its army cost (Unit Control, Beacon Capacity; see *Economy*) is taken when its production starts (which replaces the
  design's reservation at queue time, for every faction): no `Reject` or `Refusal` is about the army cap. Cancelling
  refunds in full (`Refund::Full`) and takes the last entry, a unit waiting for room included. When a producer leaves
  the game, destroyed or removed, `Sim::remove_objects` refunds its whole queue the same way, a finished unit waiting
  inside included (`Sim::refund_production`); of the cap it frees only what its unit in production took.
- **Group production**: a `Train` to several producers serves them by the work they have
  queued, least first (`Production::remaining_work`: remaining production time, a placeholder reading), ties by
  id, each check counting what the ones before it took, until the crystal check fails (the army cap plays no
  part). A full queue is passed over. The others get `SimEvent::ProductionRefused`.
- **The start check** (`sim/producers/step.rs`): in the producers' step, before a unit at 0% at
  the front of its queue advances, its owner's `ArmyCap::fits(cost)` (`cost == 0 || available − used ≥ cost`: a
  unit without a cost always starts, even over the cap) must hold, with
  the caps worked out once a step for the players who need them and the units that start in the step added as they
  do. Without room the producer stays at 0%, `Production::blocked`, and checks again every tick; the tick the wait
  begins it raises `SimEvent::ProductionWaiting { producer, reason }`, once (placeholder for the design's notification,
  whose system is TBD). Producers waiting for the same room are served in id order, the step's, lowest first.
  A unit in production is never checked again: it always finishes. At a power
  ratio of 0 a unit that passes makes no progress, so it neither starts nor takes anything, and another producer may
  take the room.
- **The step** (`Sim::step_production`, see *Tick pipeline*): the start check, then the unit in production advances
  by `PowerSummary::speed`, capped at its total. Trained in tick `t` at full power, a
  Peacekeeper (80 frames) is released in tick `t + 79`; at 30/51 in tick `t + 135`; a Drone or a Sabre Legionnaire
  (160 frames, the Colonists have no Power) in tick `t + 159`. The next one starts from 0 in the tick after a
  release.
- **The Recruitment Halls** (`recruitment.rs`; `sim/recruitment.rs`; `factions/cults/structures/recruitment_hall.md`): a
  Hall's production is the producers', in an automatic mode that its `ProductionDef::recruitment` (`RecruitmentDef {
  area: 10, capacity: 20 }`) switches on. **The claims** (`recruitment::Claims`, derived each time, never stored): each
  Recruitable tile (`TilePreset::recruitable`: every default preset but Water) of a Hall's 10 × 10 area centred on its
  footprint goes to the first completed Hall whose area has it, by `Production::completed_at`, and of Halls completed in
  the same tick the one whose centre is nearer the tile, then the lower id, whoever owns it; buildings never matter; the
  area may reach past the map's edge (in place of the design point 1's whole area on the map, which the placement check
  no longer asks): its tiles off the map count among its 100 and are never Recruitable (`recruitment::recruitable`), so
  a Hall flush against an edge has 70% at most, one in a corner 49%; a Hall under construction claims nothing
  (`Object::is_operational`). **One rule of claiming** (`recruitment::winners`): each competitor (`Contender`) ranked,
  every Recruitable tile of the areas to the least by (rank, distance² from its centre in half tiles, id); the game's
  claims rank the completed Halls by `completed_at` (`Claims::of`, `claimed_tiles` for a selected Hall:
  `Sim::claimed_tiles`), and **the placement preview** (`recruitment::preview`,
  `factions/cults/structures/recruitment_hall.md > Recruitment Area display`) ranks an explicit list of `Claimant`s, a
  pure function: `Rank::Completed(tick)` first, then `Rank::Pending(n)` (own sites and ghosts in their order of
  placement), then the Hall placed; `Preview::of` gives each tile of the placed area `Claimable`, `Taken { claimer:
  Own | OwnPending | Other, by }` or `NotRecruitable` (known non-Recruitable ground, off the map; ground the player
  never explored passes, as in `Mode::Known`), and `effectiveness_percent`, rounded down
  (`recruitment::effectiveness_percent`, shared with `HallState`). Who the claimants are is the caller's: the client
  gathers what its player knows (`placement::recruitment_areas::known_claimants`). `PendingBuild::group`, its order's
  `OrderGroup`, gives the order the ghosts were placed in; `Sim::pending_without` is public for the display.
  `completed_at` is the tick `capabilities::fresh` gives the producer, so a spawn's insertion tick, 0 for a map's, and
  the tick `Sim::start_functions` completes a site. **The start** (`Sim::start_recruits`, first in the producers' step):
  a completed Hall with an owner and an empty queue queues its recipe's Recruit, free, while its usage
  (`recruitment::Lineages`, its Recruit in production counted) is below its capacity, BaseUnitControlCapacity × claimed
  / 100 rounded down (`recruitment::Capacity`: 33 tiles stop at 6), whatever the global Unit Control; a Hall that
  releases its Recruit queues the next at once (`Sim::recruit_next`), so it shows 0% rather than nothing between them,
  and one at capacity starts again from 0% in the tick a unit of its lineage is lost. **The progress** gains the claimed
  tiles each tick, whatever the power, to a total of 192 × 100 (`production::total_of`): 192 ticks a Recruit at 100
  tiles, 384 at 50, the k-th of a full Hall in tick 192 k (6 → 20 in 2688 ticks). **The release**, out of its one exit
  side, B, sets the Recruit's lineage to the Hall. **No X** (a Recruit cannot be cancelled): a `CancelProduction` finds
  nothing to cancel at a Hall (`Reject::NothingQueued`), and its panel has no X. A `Train` to a Hall is `CannotProduce`.
  `Sim::claims` and `Sim::hall_state` (`HallState`: claimed and area tiles, effectiveness, usage, capacity) are the
  interface's.
- **Pool buildings** (`sim/producers/pool.rs`; `production/queue.rs`; `factions/cults/structures/armory.md > Training`;
  `factions/cults/structures/README.md > Choosing Recruits; Release and Eject All`): a producer that also holds units
  (`holding::trains`: a `StructureDef` with both `holds` and `production`), the Armory first, makes its units of the
  units inside, one path for every such type, so that the Cathedral, the Junkyard and the Airstrip are data. **An
  entry**, `QueueEntry::Unit` or `QueueEntry::Release` (`frames`: a recipe's, a Release's `Production::release_frames`,
  4, a placeholder; `cost`: a recipe's Space Crystals, a Release none), **reserves its units when it is queued**,
  `Production::reserved` beside the queue, entry by entry (`QueueEntry::units_reserved`: the unit's Unit Control cost,
  at least 1; 1 for a Release): the free units of its kind (`Sim::free_units`, `RecruitKind`, those that entered first),
  else `Refusal::NoRecruit`. They stay inside, out of the pool (`Sim::pool`), and the capacity counts them, so the
  capacity alone bounds the queue: no `Production::queue_limit` for a pool building. **The front** advances a frame a
  tick, the Cults having no power, and finished, its first unit is ready to leave (`Sim::ready_to_leave`,
  `Held::leaving`), the entry waiting at 100% while the units ready before it go out first (*Object model > Buildings
  that hold units*). **Out** (`Sim::let_out`), a training's unit is the Recruit changed in kind (`Sim::train`: its id,
  its lineage): infantry keep its damage (`transform::follow_max`) and its Augmentations; vehicles and aircraft are new,
  at full HP (`factions/cults/augmentation.md > Persistence`), and a load goes; the other units it reserved leave the
  game into it, held, with no `Died` and their lineages appended, so the Halls' usage stays as it was. The entry then
  leaves the queue, and the next starts in the next tick. A Release's unit comes out unchanged. **X** takes the last
  entry back, refunding its Space Crystals and freeing its units into the pool (`Sim::unreserve`); a pool building that
  leaves the game refunds every entry but a finished one, whose unit comes out as the trained unit, its other units
  evacuated as they are (*Object model > Buildings that hold units*). **Invariant R1**
  (`testing/invariants/reservations.rs`): only a pool building reserves, an entry each, each of its units held in its
  building and reserved once, and only the front's first may be leaving. The Gunner's recipe requires a Gunworks,
  checked as it is queued and never again (`tests/armory/gunner.rs`: losing the last Gunworks keeps the Gunners queued
  and in training).
- **The Altar** (`factions/cults/augmentation.md > Altar`; `augmentation/orders.rs`; `sim/producers/pool.rs`;
  `sim/producers/queuing.rs`): a pool building as data (`defs/cults/structures/altar.rs`: the four Cults infantry types
  in at B, 10 of them, out at C), no recipe, its entries the orders of `ProductionDef::augment` (`AugmentRecipe { order,
  cost, frames }`: 25 Space Crystals and 48 frames each for Enhanced Constitution and Improved Metabolism, 50 and 96 for
  Both, placeholders) and Releases. **An order**, `QueueEntry::Augment { order }` (`AugmentOrder`: `fits(kind)`, whether
  the unit lacks what the order gives, and `onto(before)`), is paid and reserves its unit when queued, as a training
  does: the free unit of the type and the kind that went in first (`Sim::free_units_of`), the queue bounded by the
  capacity, the reserved units counted. The gate (`Sim::plan_augment`) refuses `AlreadyAugmented(kind)` for an order the
  kind doesn't fit, `CannotAugment(order)` where no producer has the recipe, and else serves the Altars as a training:
  `QueueFull`, `NoRecruit(from)`, `InsufficientCrystals`. **Out**, the unit gains the Augmentations through
  `augmentation::set` (`Sim::augment`, from `Sim::complete`), its HP following its MaxHP; no level is stamped on it (its
  owner's levels are read whenever its stats are). `ReleaseOf { kind, from }` is the Armory's Release of a unit of a
  type (in every state, a fully augmented unit's only way out but Eject All). X and a destroyed Altar refund as at the
  Armory: the unit under way comes out unaugmented, and one finished and waiting for the doorway as the building goes
  comes out augmented, unrefunded (**Placeholder**, read as the design point 3's training).
  `Sim::pool_counts_of(building, unit)` counts its free units of a type by kind, its panel's counts. Tests:
  `crates/sim/tests/altar/` (`orders.rs`: one order of each, timings and stats, a hurt unit's damage, first in first
  augmented; `refusals.rs`; `release.rs`: the design's Release and a fully augmented unit; `cancel.rs`;
  `destruction.rs`; `entering.rs`: the four types and the right-click; `training.rs`: an augmented Recruit trained;
  `saves.rs`), each tick under the invariants.
- **The Cathedral** (`factions/cults/structures/cathedral.md > Training`, which trains as the Armory does): the pool
  path as data, with no code of its own (`defs/cults/structures/cathedral.rs`: Recruits in at B, 10 of them counting the
  reserved, out at C; its one recipe, the Disciple, of 1 Recruit, 75 Space Crystals and 80 frames): its training,
  Release, Eject All, X's refund and destruction are the pool building's above. Recruits build it while their player
  owns a Temple (`StructureDef::requires`, `Reject::Requires(Temple)` as the Build is given); losing the Temple later
  cancels nothing. Its Disciple keeps the Recruit's damage and its Augmentations (infantry) and comes out with its
  type's starting energy (*Combat > Energy*). Tests: `crates/sim/tests/cathedral/` (`training.rs`: Q's price and frames,
  the energy to 200 in 300 s, first in first trained, X's refund, the gate's refusals, Q to three Cathedrals; `pool.rs`:
  a Release, Eject All, the capacity, a destroyed Cathedral, the right-click's Enter; `disciple.rs`: the Recruit's
  damage and Augmentations, no weapon, an Attack refused beside a Militant's; `temple.rs`; `saves.rs`) and
  `crates/sim/tests/energy/` (the regeneration exact to the tick, held units', the hash and the saves), each tick under
  the invariants.
- **The Junkyard** (`factions/cults/structures/junkyard.md`; `factions/cults/units/seeker.md`): the pool path as data
  (`defs/cults/structures/junkyard.rs`: Recruits in at B, 10 of them counting the reserved, out of side C,
  `ExitRule::Side(C)`; its one recipe, the Seeker, 60 Space Crystals and 160 frames). An entry reserves the Seeker's
  Unit Control cost, 2 Recruits of the kind (`QueueEntry::units_reserved`), so 10 Recruits allow 5 entries and one free
  Recruit is `NoRecruit`. **Out**, the first is the Seeker (`Sim::train`), at full HP with no Augmentation, and the
  second leaves the game into it, its lineage appended: a point of the Seeker's Unit Control at each Recruit's Hall,
  half of it orphaned once one Hall goes. **A vehicle in a side doorway** turns its box with the door: the half of its
  silhouette facing out (`producers::exit_half`) is what `Sim::held_spot`, `Sim::release_unit` and the evacuation's
  `footprint_spot` place, so a Seeker out of a north or south side is 44 su deep along its way out, not 30. It comes out
  half inside, facing out, and the movement's doorway walk drives it straight out (`movement/doorway.rs`), to its rally
  point or, with none, to a stop just clear of the doorway; an idle vehicle doesn't yield, so the next Seeker stands in
  the doorway behind it and the queue waits until the player moves the first (**the implementer's reading**, a jam for
  the playtest notes). **It starts with a rally point** 3 grid units out of side C (*Production > Rally points*), so
  that stall comes only with the rally point cleared, which leaves it to the player; left alone, three Seekers parked
  between the point and the door (the first on it, the others 62 and 126 su behind), and a fourth stopped in the doorway
  behind them, until the design: the vehicles it trains park round the point (*Production > Parking round a taken rally
  point*), and five leave without the doorway stalling. Recruits build it while their player owns an Armory, and it is
  the Grease Pit's and the Airstrip's TechPrerequisite. Tests: `crates/sim/tests/junkyard/` (`training.rs`: the
  design's NoRecruit, the price, the frames and the rally point, the queue of 5, X, Release and Eject All, the
  right-click; `exit.rs`: the four orientations, no rally point (cleared first: the design's Verification), the doorway
  behind a stopped Seeker; `rally.rs`: the default rally point in the 16 orientations, a site's from its placement
  through its completion, three Seekers to it with the doorway never stalling, a moved one, the map's edge and water, a
  save with none; `parking.rs`: the design's Verification, five Seekers, five Hands of Heaven and five Seekers rallied
  farther away, each time clustered round the point; `seeker.rs`: full HP and no Augmentation, the Unit Control;
  `combat.rs`: a Militant killed on the move, the DirectionalArmor's three sides, Rugged terrain; `destruction.rs`;
  `normal_game.rs`: an Armory, a Junkyard and a Seeker from the Cults' start, the Grease Pit and the Airstrip no
  longer greyed; `saves.rs`) and `tests/repair/vehicles.rs` (the Seeker repaired by the real recipe), each tick under
  the invariants. **Its second recipe**, the Prayer-mobile (125 Space Crystals, 400 frames, `requires: &[Temple]`),
  trains the same way, 2 Recruits of the kind, refused `Reject::Requires(Temple)` without a Temple; it comes out with
  its type's 50 energy (`crates/sim/tests/prayer_mobile/ production.rs`). The client puts it in the KindMenus' E
  (`PanelTemplate::trains`), W left to the Hand of Heaven.
- **The Factory** (`factions/gdo/structures/factory.md`; `factions/gdo/units/raptor.md`;
  `factions/gdo/units/twister.md`): produced as at the Barracks (its queue of 20, the refunds, the rally), out of side B
  (`ExitRule::Side(B)`, the Barracks' exits), with the default rally point of a vehicle building (`default_rally:
  Some(3)`, *Production > A vehicle building's default rally point*). Its recipes, in its `Produces` order, are the
  Raptor (175 Space Crystals, 480 frames) and the Twister (125 and 1 Supply, 320 frames: GD's second cost,
  `Recipe::supplies`), Unit Control 2 each, reserved as production starts; the Prospector and the Artillery Rig stay
  held (`defs::PLANNED_RECIPES`) until the client's E and R greyed meanwhile. The Deployment Center constructs it behind
  a Barracks, Advanced Mechanics behind it and the Industrial Powerplant (Power +60) behind Advanced Mechanics, each its
  def module's `RECIPE` in the Deployment Center's `constructs`, in the design's order, its TechPrerequisite its own
  `StructureDef::requires`. A vehicle comes out half inside the middle of side B, its box turned out of the door
  (`producers::exit_half`), and drives to the rally point, where it parks round it if it is taken (below). The Raptor (a
  WheeledVehicle on FixedTurnRadiusMovement, an 80 su minimum turn radius, 10 su a frame forward) fires a homing missile
  from a 60° turret, so it takes the rule for a narrow turret (`orders::engage`'s `rests_in_arc`, *Combat*) and the
  repositioning from a target inside its turning circle (`orders::aim`, *Behaviours*); the Twister's 360° machine gun
  hits air only, and an Attack on a ground unit by Twisters alone is refused (`Reject::CannotHit`, *Commands*). Tests:
  `crates/sim/tests/factory/` (below) and the golden `gdo_vehicles`.
- **The Airfield** (`factions/gdo/structures/airfield.md`; `factions/gdo/units/hornet.md`): its recipes are the
  Hornet, 150 Space Crystals and 2 Supplies (`Recipe::supplies`), 320 frames, and the Dragonfly, 175 Space Crystals and
  4 Supplies, 320 frames, behind Propulsion Labs (its Unit Prerequisite, `Recipe::requires`: `Reject::Requires`), which
  the Deployment Center constructs (200 Space Crystals, 400 frames, behind an Airfield); the Deployment Center
  constructs the Airfield (250 Space Crystals, 480 frames, behind Advanced Mechanics). **Aircraft** (`aircraft.rs`,
  `Object::aircraft`): a unit whose type has ammo (`UnitDef::ammo`, an `AmmoDef`: its max and its RearmTimePerAmmo, the
  rearm's) comes into the game full (`aircraft::fresh`) and unassigned. **Assignment**: the Airfield that trains it is
  its base (`AircraftState::base`). An Airfield (`StructureDef::airfield`, an `AirfieldDef`: capacity 4) holds at most
  4, the aircraft in its queue counting, counted from the game and never stored (`aircraft::taken`, `aircraft::room`):
  the production gate refuses one more (`Reject::AirfieldFull`, `Refusal::AirfieldFull` for a passed-over producer).
  `OrderKind::Rebase(airfield)`, an aircraft's right-click on another own Airfield, reassigns it as it is given
  (`Sim::rebase`, from `Sim::give_order`) if that Airfield has room, and flies it there (`orders/air_base.rs`);
  `OrderKind::ReturnToBase`, its F or a right-click on its own Airfield, flies it home. Either ends in a landing on one
  of its slots and a rearm (below). There is no manual unassigning: the removal path unassigns an Airfield's aircraft as
  it goes (`Sim::remove_objects`), and nothing reassigns them. **Ammo**: each missile spends a round as it is launched
  (`combat::phases`). With none left the unit can't attack (`aircraft::armed`): it acquires no target, is no threat in
  the others' scans (`combat::threat`), its right-click attacks nothing (`orders::resolution::Abilities`), and the gate
  refuses it an Attack or an Attack Ground (`Reject::OutOfAmmo`). **The automatic return**: phase 5e hands back those
  whose last round went (`combat::step`'s `emptied`), and each that still has a base gets a Return to Base in place of
  its orders (`Sim::send_home`, *Tick pipeline*; **placeholder**: the orders queued behind are dropped, as the
  Specter's), which any order interrupts, the ammo staying at 0; an order Shift-queued behind it starts as it lands, as
  behind an F (below). **The Hornet** (a HoverCraft, braking by drag alone: *Movement and collision > Movement models*)
  fires 5 DoublyDisjointed missiles, one every 30 frames (an Aim of 2), each landing where its target stood and bursting
  there, 45 over 32 su on the ground only (`TargetType::AoE`, `BlastDomain::Attack`: each object in the circle hit by
  its share, *Combat > Area damage*; it was 30 on the one object covering the spot), and turns in place to aim (no
  turret). It comes out landed on a free slot (`ExitRule::Pad`, below). Tests: `crates/sim/tests/airfield/` (below).
  **The Dragonfly** (`factions/gdo/units/dragonfly.md`) is a Glider with one HeadDisjointed missile, 90 on air only
  (SingleTarget), and RearmTimePerAmmo 64: with no turret it fires along its heading (*Movement and collision > Movement
  models*, GliderMovement), its SeparationRadius 48, pushed at a Glider's third. It lands and takes off vertically
  (below). Tests: `crates/sim/tests/dragonfly/` (below).
- **The landing capability** (`landing.rs`, `sim/landing.rs`, `movement/approach.rs`;
  `systems/mechanics/aircraft_landing.md > Landed aircraft (every archetype)`, `systems/mechanics/aircraft_landing.md >
  Vertical`, `systems/mechanics/aircraft_landing.md > Field landing`): one
  state, one def part, one step and one take-off for every aircraft that lands. A unit lands if it rearms at an Airfield
  (`AircraftState`) or has landing times of its own (`UnitDef::landing`, a `LandingDef`; `landing::def_of`). Its
  landing is `Object::landing`, a `landing::Landing` on a `landing::Spot`: `Structure(id)`, a spot on a structure, or
  `Field(point)`, a point on open ground; its descent's frames done, it is down. **The spots** come from the structure's
  def (`landing::pads`): an Airfield's slots (`AirfieldDef`), a Supply Tower's or a station's one spot
  (`supply_run::spot`), each with its own sharing (`landing::Queue`: the Airfield's by id, the first free slot, waiting
  over its centre; the one spot by nearness, waiting over it), derived each tick, never stored (`landing::claim`).
  **The step** (`Sim::step_landings`, right after phase 5a, the supply loop's attachments just before it): each landing
  under way takes a frame; each unit whose order flies it to a structure to land (`landing::flies_to`) flies to the spot
  it takes, a Glider by its landing approach (`Mover::approach_to`, the approach for any spot), and lands once at rest
  over it (`Air::landing_reach_su`), in its own landing time or else the structure's (`AirfieldDef::landing_ticks`); the
  supply loop adds its rules on its spots (`Sim::spot_rules`). **Field landing**: an order asks for it in each tick
  until its unit has landed (`Mover::land_at`, taken by the step in the same tick, never saved nor hashed); the unit
  flies to the free spot nearest the point (`Sim::field_spot`, a bounded search, `landing::field_points`: on the map,
  over Traversible tiles, clear of blocking footprints, ground units, units landed on open ground or taking off, and
  the spots taken before it in the tick) and lands there in its own landing time; its order learns it has landed by its
  landing (`landing::down`). **The take-off** (`landing::take_off`, as an order starts; `landing::lift_off`): any order
  that doesn't land it on the structure it is on lifts it off, rising in its take-off time (`Mover::rise`). **Landed**,
  any unit holds fire (`aircraft::may_fire`), is a ground target once down (`combat::object_domain`), is out of the air
  separation (`movement::air`), and one on a structure dies with it (`Sim::landed_on`). **The hash**: the landing is
  written inside Object tag 14 (sub-tag 1) for an Airfield's aircraft, inside tag 27 for a chopper, and under tag 36 for
  any other unit; a structure's spot as the structure's id, a point on open ground under its own sub-tag 1. L1 checks
  every landing (*Movement and collision > Invariants*). Tests: `sim/landing/tests.rs`, and those of its users below.
- **Landing and rearming** (`landing.rs`, `sim/landing.rs`, `orders/air_base.rs`,
  `factions/gdo/structures/airfield.md > Aircraft Support`, `systems/mechanics/aircraft_landing.md > Landed aircraft
  (every archetype)`, `systems/mechanics/aircraft_landing.md > Vertical`, `systems/mechanics/aircraft_landing.md >
  Assigned base`), the Airfield's use of *the landing capability* (above), whose step,
  claims, landing and take-off these are:
  an Airfield has 4 **slots**, the centres of its footprint's quarters (`AirfieldDef::slot_offset_su`; the layout the
  designer's placeholder), and who is on which is derived every tick, never stored (`landing::claims`): those
  on it, landing or down, and those rising over it keep the free slot nearest them, in id order; then those flying
  home to it, in id order, take the lowest free one. A Return to Base or a Rebase flies the aircraft to its slot,
  where, come to rest (`Air::landing_reach_su`), it **lands** in 1 s (`AirfieldDef::landing_ticks`), holding
  still, out of the air units' separation (*Movement and collision*); its landing (`Object::landing`, a `landing::Landing` on a `landing::Spot`, for any aircraft) is its state from
  that frame to its
  take-off. Its **domain** is Ground only while it is down (`combat::object_domain`, every reader of a domain asking
  it: the scans, ValidTarget, the blasts, the gate's `CannotHit`, the right-click, the client's too); landing and
  taking off, Air. Down, it **rearms** in the economy phase, a round every RearmTimePerAmmo at its owner's Power's
  speed (`landing::rearm`), each round shortened by its owner's research (`Job::Rearm`, read each frame, a round under
  way speeding up at once; `factions/gdo/structures/propulsion_labs.md > Research > Automated Rearming`), whatever its
  order: its flight home ends once it is down (`orders::air_base::run`), so
  that an order Shift-queued behind it starts then and lifts it off with the ammo rearmed so far; with none it **stays
  landed**, idle, and rearms. **Any other order lifts it off** as it starts (`landing::take_off`, every aircraft's one take-off, from
  `orders::world::Unit::take_off`): its landing ends, with the ammo rearmed so far (the round under way lost), and it
  rises for as many frames as it landed in (`Mover::rise`), an air target; an order given while it
  lands rises from as low as it came (`landing::rise_from`, a placeholder). On a slot it holds fire
  (`aircraft::may_fire`). **A destroyed Airfield** takes the aircraft on it, landing or down, along
  (`Sim::landed_on`, on the removal path, each with a `Died`); one taking off escapes, unassigned as the others. L1
  checks it (*Movement and collision > Invariants*). **A Glider**, which can't come to rest, flies its
  **landing approach** to its slot instead (`sim/landing.rs`'s `glide_home`, `Mover::approach_to`;
  *Movement and collision > Movement models*, GliderMovement; the approach the designer's placeholder:
  `systems/mechanics/aircraft_landing.md > Vertical`): it lands once it is over the slot (`Mover::is_over`) and
  within reach, held still from then on; with no slot free it flies to the Airfield's centre and circles there until
  one is. Tests: `crates/sim/tests/landing/` (below),
  `crates/sim/tests/dragonfly/`, and the goldens `gdo_air` and `gdo_dragonflies`. The client draws an Airfield's pads
  (`Look::Pads`, `object_render/pads.rs`), a landing aircraft sinking to the ground and one down on it without its
  shadow (`object_render/flight.rs`).
- **The Supply Tower** (`supply_run.rs`; `sim/supply_run.rs`; `orders/supply_run.rs`; `economy/supply_run.rs`;
  `sim/gate/supply_run.rs`; `defs/supply_run.rs`; `factions/gdo/economy.md > SupplyTower`;
  `factions/gdo/units/supply_chopper.md`): the Deployment Center constructs it behind a Radar Station (150 Space
  Crystals, 320 frames). Placed, it comes with one Supply Chopper (`SupplyTowerDef::chopper`), down on it and attached,
  at no cost (`Sim::spawn_attached_chopper`); one a map or a debug spawn places comes alone (a placeholder). It trains
  more (100 Space Crystals, 160 frames), out over its centre in the air, and has a rally point. **A spot** to land on: a
  Tower's at `SupplyTowerDef::spot_offset_su` from its centre, a station's its centre (`supply_run::spot_of`, a
  placeholder), one chopper on it at a time, by *the landing capability* (above), whose step flies and lands the
  choppers. The chopper's three orders (`orders/supply_run.rs`) fly it there and land it in 1 s (the chopper's own
  `UnitDef::landing`, a `LandingDef`; GH2's `Landing`, its `at` the Tower or the station): **Pick Up Supplies** takes,
  as it touches down, all the station holds that no pick-up has claimed (claims: Agents and choppers share a station),
  and lifts off (a placeholder); **Drop Off Supplies** pays its load in at an own Tower (`SimEvent::ResourcesDelivered`)
  and lifts off unless the Tower is its own; **Attach to Tower** attaches it as the order starts, evicting any other
  chopper landing or down there, and lands it for good. Any command breaks the attachment (`Sim::detach`); no other
  chopper lands on a Tower that has one attached (`Reject::TowerTaken`). The right-click (`orders::resolution`,
  `Rule::SupplyRun`): a station gives Pick Up, an own Tower another chopper isn't attached to Drop Off while carrying
  and Attach otherwise. **Schedule Deliveries** (`Command::Schedule`, the Tower's S) sets `Object::schedule`: the
  chopper attached and down departs once the station's next delivery is due within 2L − 1 + F + M + F/16 ticks, F the
  flight's estimate by the drag model along the straight line (`movement::flight_ticks`), L the landing's ticks (1 s) and M the margin's (0.25 s, `SCHEDULE_MARGIN_TICKS`): it touches
  down in the delivery's first tick, after a short hover over the station; if the delivery is due already it departs as
  soon as it is home. One chopper flies to a station at a time, the closest Tower's first. Down on its own Tower a
  damaged chopper is **repaired free**, at the repairers' rate (full in 80 frames), slowed by its owner's Power
  (`PowerSummary::speed`: a reading). It is an air target but down (`landing::of`). The GDO starts with 1 Supply. L1
  checks the spots (*Movement and collision > Invariants*). Tests: `crates/sim/tests/supply_tower/` (below) and the
  golden `gdo_supplies`.
- **Research** (amend them; `core/tech_and_research.md > Research`; `factions/cults/structures/temple.md`;
  `factions/gdo/structures/arsenal.md > Research`; `defs/research.rs`; `defs/cults/research.rs`; `defs/gdo/research.rs`;
  `defs/structures/research.rs`; `sim/producers/research.rs`): the technologies are data, **one list for every faction**
  (`Tech`, append-only, hashed by its place) and one table (`Ruleset::techs`, each faction's numbers in its own module):
  a `TechDef` holds its name, its line (`None` for a one-off technology, which changes no Augmentation's amounts), its
  level (its place in its line, 0 for a one-off), Space Crystals, **Supplies** (0 for the Cults' four), frames, the
  previous level it `requires`, the structures it `requires_structures`, and its **effects** (`TechDef::effects`, none
  on the Cults' four): `Effect::Work` puts a ratio on the time of a `Job` (Build, Repair, Purchase) of the kinds it
  names, `Effect::RepairPrice` one on their price per HP, each a `Ratio` (`factions/gdo/structures/career_campus.md >
  Mechanical Expertise`), `Effect::Sight` adds grid units to the SightRange of the kinds it names and `Effect::Leash` to
  their leash (`factions/gdo/structures/career_campus.md > Improved Communications`; *Vision* and *Object model*;
  `Ruleset::check` refuses a count below 0, NaN or infinite, a Sight on a kind that doesn't see and a Leash on one
  without a tether), `Effect::Range` adds grid units to the Range of the weapons of the forms it names and
  `Effect::Armor` armour to the types it names (`factions/gdo/structures/advanced_mechanics.md > Reinforced Barrels`,
  `factions/gdo/structures/advanced_mechanics.md > Advanced Minelaying`; *Combat*'s weapon and armour upgrades;
  `Ruleset::check` refuses a Range on an unarmed kind and an Armor on an indestructible one), a `Work` on `Job::LayMine`
  shortens the Lay Mine order's stop (`orders::lay_mine`, `factions/gdo/units/twister.md > Mines`) and one on
  `Job::Rearm` an aircraft's rounds on its Airfield (`landing::rearm`, read each frame, so that a round under way goes
  on at the new step), and `Effect::Places` adds places to the hold of the carriers it names (`TechEffects::places`,
  `Sim::extra_places`, *Object model*'s carrying; `Ruleset::check` refuses it on a kind that carries nothing), and
  `Effect::MaxHp` adds MaxHP to the kinds it names (`Object::max_hp_with`, so that every reader of a unit's MaxHP takes
  it; `Sim::give_tech` gives the units already made as much HP as MaxHP, `Sim::new_object` makes new ones full at the
  raised MaxHP; `factions/cults/structures/scrap_hangar.md > Reliable Frames`, `factions/cults/augmentation.md >
  Increments`; `Ruleset::check` refuses it on an indestructible kind), a `Work` on `Job::Charge` or `Job::Repair` of a
  Hangar carrier speeds its service aboard (`Sim::step_service_aboard`: the charge's step, so that one under way keeps
  its progress, and the repair's rate; `factions/colonists/structures/navigation_spire.md > Research`), and
  `Effect::Acceleration` multiplies the ForwardAcceleration and OmniDirectionalAcceleration of the drag kinds it names,
  and with them their top speeds (`tech_effects::accelerated`, in `Object::movement_ref`;
  `factions/colonists/structures/relay_array.md > Research > Low-Latency Control`; `Ruleset::check` refuses a zero term
  and a kind that doesn't move by drag); all read through `crate::tech_effects`, from the
  players' completed technologies each tick, so that work under way, an eye and a drone in flight follow them at once
  (*Economy > Repair* and *Tick pipeline*); the `ResearchLine`s list their levels in order (`ResearchLine::techs`), each
  an Augmentation's two, and the GDO's three lines of three levels (Missile Weapons, Barrel Weapons, Field Armor,
  `defs/gdo/research.rs`; `factions/gdo/structures/arsenal.md > Research > Costs`: Supplies from level 2) raise no
  Augmentation: a weapon follows a line through `AttackAttrs::upgrade` (`combat/upgrades.rs`; the Rocketman, Raptor,
  Hornet, Dragonfly and Missile Turret follow Missile Weapons, the Peacekeeper, the Twister's machine gun and the
  Artillery Rig Barrel Weapons; mines and drones none), and the GDO's infantry follow Field Armor through
  `ObjectDef::armor_upgrade` (the Peacekeeper in both forms, the Rocketman, the Drone Operator and the Field Engineer;
  `factions/gdo/structures/arsenal.md > Research > Field Armor`). A structure type researches by
  `StructureDef::research` (`ResearchDef { techs, queue }`: the Temple's six, queue 5, its two one-offs Fervor
  (`Effect::Capacity` of 50 energy on the Disciple, the Prayer-mobile and the Shrine) and Empowerment (behind a finished
  Shrine, `requires_structures`; it unlocks the Shrine's Empowerment cast, *Combat > Buffs*):
  `factions/cults/structures/temple.md > Research (one-offs)`; the Gunworks' four, Gun Tuning's three levels and Long
  Barrels, queue 5, staffed as the Temple's (`factions/cults/structures/gunworks.md > Research`); the Grease Pit's six,
  Welded Armor's three levels and Aircraft Plating's (Levels 2 and 3 behind a Scrap Hangar), queue 5, staffed likewise
  (`factions/cults/structures/grease_pit.md > Research`); the Scrap Hangar's two one-offs, Second Chance and Reliable
  Frames, queue 5, staffed likewise (`factions/cults/structures/scrap_hangar.md > Research`); the Arsenal's nine, queue
  5, on a production queue that makes no unit, under its Power as any GDO producer; the Career Campus's three one-offs,
  queue 5, the same way: Shield Training, the Riot Shield's gate (*Tech gates*), Mechanical Expertise's `Work` and
  `RepairPrice`, Improved Communications' `Sight` and `Leash`, `defs/gdo/campus_research.rs`;
  `factions/gdo/structures/career_campus.md > Research`; Advanced Mechanics' two lines of three levels, queue 5, the
  same way: Vehicle Plating on the GDO's vehicles (`VEHICLE_PLATING`, +1 PointArmor a level) and Reinforced Structures on its
  buildings (`reinforced()`: +1 PointArmor a level, FullArmor following from it, `systems/units.md > FullArmor`), both through `ObjectDef::armor_upgrade`, levels 2 and 3 needing a Supply Tower and an Industrial
  Powerplant, and its two one-offs, Reinforced Barrels (`Range`) and Advanced Minelaying (`Armor` on the mine, `Work` on
  the Twister's laying), `defs/gdo/mechanics_research.rs`; `factions/gdo/structures/advanced_mechanics.md > Research`;
  the Propulsion Labs' line and two one-offs, queue 5, the same way: Reinforced Airframes on the Hornet, the Dragonfly
  and the Supply Chopper (`airframes(point, full)`, each type its own amounts a level, the drones left out), levels 2
  and 3 behind the same two buildings, Automated Rearming (`Work` on `Job::Rearm`) and Expanded Cargo Bay (`Places` on
  the Supply Chopper), `defs/gdo/labs_research.rs`; `factions/gdo/structures/propulsion_labs.md > Research`; the
  Colonists' six research buildings, queue 5 (the Structural Analyzer, the Fusion Core, the Exophysics Engine, the
  Navigation Spire, the Relay Array and the Psionic Amplifier: six lines of three levels and eleven one-offs,
  `defs/colonists/research.rs`; `factions/colonists/structures/README.md > Upgrade Layout` and each building's
  `Research` section), whose levels need only the one before them (`core/tech_and_research.md > Research`); the Adaptive
  Suits and Plating lines act through `ObjectDef::armor_upgrade` and Energy Weapons and Antimatter Generators through
  `AttackAttrs::upgrade` (`factions/colonists/units/demolisher.md > Upgrades per level` and
  `factions/colonists/units/warden.md > Upgrades per level`), the others still without an effect; the Syndicate's five
  research buildings, queue 5, the same way and unstaffed (the Optics Lab, the Chemical Plant, the Forge, the Null
  Chamber and the Orbital Command: five lines of three levels and nine one-offs, `defs/syndicate/research.rs`;
  `factions/syndicate/overview.md > Research`, each building's `factions/syndicate/structures/optics_lab.md > Research`
  and its siblings), whose levels 2 and 3 need a finished Tier 2 and Tier 3 Tunnel (`TechDef::requires_tunnel_tier`,
  `Sim::owns_tunnel_tier`: a Tunnel counts at the tier it has finished, so one upgrading counts at its old tier;
  `Reject::RequiresTunnelTier`, checked at queue time only, so losing the Tunnel later cancels nothing;
  `core/tech_and_research.md > Tech Prerequisites > Research Prerequisites`, `core/tech_and_research.md > Counting
  Rule`), the one-offs their buildings (`Reject::Requires`) and Premonition a Tier 3 Tunnel, none with an effect yet; a
  defeated player's unit that its owner's levels or technologies change keeps that research, frozen at the defeat, as it
  turns neutral: `economy::defeat::keeps`, stored as `Object::kept_research`, whose research it is, hashed only while
  set; `core/game_rules.md > On Defeat`) **on its production queue**, as the design has it, not a second one:
  `QueueEntry::Research { tech }` (serde `{"tech":...}`), paid when queued, X's full refund of the last entry, a
  destroyed Temple's refund of every entry and the evacuation of its staff, all the queue engine's, Supplies included
  (`QueueEntry::supplies`: Shared Rules 2, 6 and 7). **Progress** is one `RATIO_ONE` a frame for each unit staffing the
  building (`Sim::staff`: held and not on its way out; the progress grows with the staff, stops when it is empty and
  does not decay), exact in integers: Level 1's 960 frames take 320 with three Recruits; a type that holds no one would
  research at one a frame. **The gate** (`Sim::plan_research`), in the design's order: `CannotResearch` where none of
  the producers offers it, `Researched`, `ResearchUnderWay` (queued or in progress at any of the player's structures,
  `Sim::research_site`), `RequiresTech(previous)` until the previous level has **completed**, `Requires(Cathedral)` for
  Level 2, checked as it is queued and never again, then the Temple with room in its queue and the least work (order,
  ties by id), `QueueFull`, `InsufficientCrystals`, `InsufficientSupplies`. **The checks** of a tuned table
  (`Ruleset::check`, `tech_bounds`; `core/tech_and_research.md > Research Prerequisites`): a tech's `line` is the line
  that lists it, its `level` its place there, its `requires` the previous level, and a structure type offers it; its
  frames at most `LONGEST_RECIPE`; an effect's `Ratio` has nonzero terms and its kinds do its job (`Job::done_by`: a
  repair price, a repairer). A Temple has no rally point: `SetRally` leaves research structures out (`NoProducers` for a
  Temple alone), and its staff step out of C and stop (**Placeholder**). **Completion**, in the producers' step
  (`Sim::complete_research`): the technology joins `Player::techs` (a `BTreeSet<Tech>`, hashed under a tag and saved
  only while non-empty), and every unit of the owner's with the line's Augmentation, on the map or held anywhere,
  follows its MaxHP before and after (`augmentation::follow_max`: the existing Recruit's MaxHP rises with the new level,
  and its HP by the same amount); speed and weapon follow by themselves, read through the accessors. It comes before
  `Sim::step_holding`, where an Altar's unit is augmented, so a unit augmented in the tick a level completes gets it
  (that order; with fixed amounts either order gives the same). Losing the Temple or the Cathedral revokes nothing.
  `SimEvent::ResearchQueued`, `ResearchCancelled { refund }` and `ResearchCompleted` say so. Tests:
  `crates/sim/tests/research/` (`staffing.rs`: 960, 480, 320 and 160 frames with 1, 2, 3 and 6 Recruits, the pause
  without staff; `queue.rs`: the price, X, a destroyed Temple, the refusals; `levels.rs`: Level 2 after Level 1 and with
  a Cathedral, one Temple of a group; `retroactive.rs`: the design's Verification, held units, units augmented later,
  the same tick as an Altar's order, walking units; `doors.rs`: in at B, out of C one at a time, A/S/D/F; `saves.rs`;
  `neutral.rs`: the design's Verification), each tick under the invariants, whose negative tests are in
  `tests/invariants_state.rs`; a tech's Supplies on tuned rules in `tests/rules.rs` (the refusal, the charge, X's and a
  destroyed Temple's refund), the checks in `ruleset/check/tests.rs`.
- **Tech gates** (`core/tech_and_research.md > Tech Gates`): a mode toggle may name a technology, `ModeToggleDef::gate`:
  the Peacekeeper's Riot Shield names Shield Training (`factions/gdo/units/peacekeeper.md > Riot Shield`; the Shielded
  form's def inherits it). Its owner must have it for a press toward the toggle's second form (`toggle::gate`: a raise
  of the Riot Shield, a Convert from the first form); the press back is never gated, so a unit holding the gated form
  without the technology can always leave it. The command gate checks it at each press (`Sim::check_ability`,
  `check_tech_gate`): it drops the units whose owner lacks it, `RequiresTech(tech)` if none is left. It holds no state,
  so a technology completed later lets the next press of every unit through, units made before it included. The panel
  greys the key through the gate's probe, as any refusal, its reason "Requires" and the technology's name
  (`feedback::requires_tech_text`), and a press shows it. A targeted unit cast has the same gate, `OnUnitDef::gate` (the
  Shield Battery's Stasis Shield, Stasis Shield research, `factions/colonists/structures/fusion_core.md > Research`),
  judged in `Sim::may_cast_on` at the press, queued and at the step's turn, and probed by `cast_on_refusal` for the
  panel. A tuned gate is free to change (`ruleset/structure.rs`' `FREE`: read at each press), and `Ruleset::check`
  refuses one naming a technology no structure type offers (`gate_bounds`). Tests and goldens that raise a shield grant
  Shield Training first (`TestSim::grant_at`, or a `DebugCommand::CompleteResearch` in their script). Tests:
  `tests/riot_shield/shield_training.rs` (the built-in gate: refused in a new game, every Peacekeeper after the
  research, the press back free), `tests/rules/tech_gate.rs` (tuned rules on and off the Riot Shield), `toggle::tests`
  (which press each toggle gates), the client's panel in `command_ui/interface/tests.rs`.
- **Upgrades in place** (`stage_upgrade.rs`, `sim/stage_upgrades.rs`; `factions/colonists/structures/README.md > Portal
  Upgrade Line > Upgrading a portal`): a structure type with `StructureDef::upgrade` (a `Recipe`: the kind it becomes,
  its Space Crystals and Supplies, its frames and its required types; the Bio Portal's, to the Heavy Portal, is the first) takes
  `Command::Upgrade { objects, command }`, `UpgradeCommand::Start` (V) or `Cancel` (X). **The gate**
  (`Sim::check_stage_upgrade`): the player's objects with an upgrade (`NoUpgrade` for none); a Start goes in id order
  to each finished (`NotFinished`), not upgrading (`Upgrading`), with an empty build queue (`QueueNotEmpty`) and its
  required types owned (`Requires`), while the bank pays, each counting the ones before it (`InsufficientCrystals`,
  `InsufficientSupplies`, given when none starts and one could have with more), as group production; a Cancel to each
  that upgrades (`NotUpgrading`). Paid when ordered, the upgrade is `Object::stage_upgrade` (`StageUpgrade`: the
  target, its `Progress` and what was paid; saved and hashed under tag 40 only while set; `Sim::stage_upgrade` for the
  progress bar). **During it** the building stays its kind; `check_production` leaves it out of every production
  command but `SetRally` (`Upgrading` when all the producers upgrade), so its queue stays empty. Its frames run one a
  tick in `Sim::step_upgrades`, the Tunnels' pass. **Completion** (`Sim::complete_stage_upgrade`): `Sim::change_kind`
  on the same placement, the HP and Shields moved with their maxima (`transform::follow_max`), the rally point kept.
  X refunds what was paid; a building destroyed mid-upgrade takes it with it, unrefunded. `SimEvent::StageUpgradeStarted`,
  `StageUpgradeCompleted` (after its `KindChanged`) and `StageUpgradeCancelled` say so. **The panel** is generic, driven by
  the def: `PanelCommand::Upgrade(kind)` in V (slot 11) for a producer whose def has an upgrade, greyed by the gate's
  probe, and `PanelCommand::CancelUpgrade`, which takes X's place (`Conditions::upgrading`) while the building
  upgrades; the InfoPanel shows `upgrade_line`. Tests:
  `sim/stage_upgrades/tests.rs`, with stand-in defs.
- **The exit doorways** (`production::ExitDoor`, the one geometry for the release, the movement step and the
  invariants; `ExitDoor::of` reads the building's `ProductionDef::exits`, an `ExitRule`, against its sides as
  placed, `sides`). Two kinds:
  - **A side doorway** (`production::Doorway`, `ExitRule::Side(B)`: the Barracks' one side B): a door (`Door`) in the
    middle of that side, wherever it faces. A finished unit comes into the game in it **half inside the building**: its
    centre on the exit side, facing out, with `Mover::exit` set (see *Movement and collision* for the collision
    exception). When another unit or a blocked tile is right in front of the door it stands as far out as there is room,
    fully inside against the exit side at most (`Sim::doorway_spot`; `Door::room_before` counts only what is in front,
    not what stands behind the door or beyond the building): the design's "half inside" would overlap what stands there,
    and its verification wants the unit to appear all the same. The tiles it checks are those of the grid its type walks
    on, by its Silhouette (`paths::unit_grid`, `paths::key_of`), not by its box as turned out of the door, which may be
    a hair longer (a 64 su one 64.000008 su out of a side facing west) and would name the next size class's grid, one no
    unit walks on: the 64 × 48 Artillery Rig's case, `sim/producers/tests.rs`. **Several exit sides**
    (`ExitRule::Sides(A)`: the Recruitment Hall's four, until the design gave it one, B, so that no type has them now;
    `core/entities.md > Structure Type > Exit Doorway`): an occupied doorway blocks its side, and the building pauses
    only when all its eligible doorways are blocked: a door on each, tried in `Doorway::order`, the side facing the
    rally point (the greatest cosine with the direction from the centre; of two alike, a diagonal, the clockwise one),
    the bottom one without a rally point, then clockwise (Placeholder (not in the design: no building has several exit
    sides now)); the unit takes the first door free of a released unit that has a spot for it. A unit in the doorway is
    in the door whose side it is least inside of (`Doorway::door_at`), which the movement step, the paths and the
    invariants ask.
  - **A portal's energy doorway** (`production::EnergyDoorway`,
    `production/exit/energy.rs`; `ExitRule::Centre(&[A])`: the Robo Portal's and the Bio Portal's A sides
    point 5): a finished unit **materializes at the footprint's centre**, facing its heading
    (`Mover::exit_heading`, set and cleared with `exit`, hashed and saved only while set), and walks straight out
    along it (see *Movement and collision > The exit doorway*). **The open directions come from the sides**,
    never from a building's name: a direction is open when the ray from the centre leaves the footprint's box
    through an open side (`EnergyDoorway::margin`: how far out the ray reaches the farthest open side's line less
    the farthest closed side's, at least 0; `is_open`). The arc's two ends, exactly the diagonals of a square
    footprint, are open (**the Director's reading**). The Robo Portal (AAAA) is open all round; the Bio Portal
    (AABB) from its top-left corner's direction clockwise round to its bottom-right one unturned, turning and
    flipping with it. The Heavy and Star Portals' arcs will come from their sides the same way.
  - **A runway** (`production::Runway`; `production/exit/runway.rs`; `ExitRule::Runway { from: B; toward: C }`; the
    Airstrip's; `factions/cults/structures/airstrip.md > Placeholder stats`): only for a building that holds units
    (`defs_are_consistent`: `from` and `toward` opposite sides, the holder's exit a side doorway on `toward`). Its
    trained aircraft takes off the moment its training is finished, in the holding step (`Sim::step_holding`,
    `sim/holding/takeoff.rs`: `Sim::takes_off`, `Sim::take_off`), never waiting for the doorway (`core/entities.md >
    Structure Type > Exit Doorway`: its rule does not cover aircraft): it appears wholly over the runway against the
    `from` end, facing along it, at its IdleSpeed, on its takeoff run, with its rally's order, or with none circling 2
    grid units past the `toward` end (`Mover::orbit`, `tuning::air::Air::runway_circle_past_gu`). `exit_rule` gives such
    a building its holder's exit, so its ejected and released units, and the door arrows, use the side doorway as any
    pool building's.
  - **No doorway: into the Tunnel Network** (`ExitRule::Network`; the Hideout's; the Vehicle Assembly's and the
    Aerospace Assembly's; whose aircraft come out by the air exit door; `factions/syndicate/structures/README.md > Rally
    Point Behavior`; `Sim::release_into_network`): the finished unit comes into the game held in its owner's network
    (`SimEvent::UnitProduced` without a `Spawned`), with no transit delay, and nothing ever holds the release up. With
    no rally point, or one on a Tunnel of its owner's, it stays inside. Any other rally is on the surface: the unit
    joins the end of its **parent Tunnel's** eject queue (`tunnel::area::parent`, derived) with its default command on
    the rally target, resolved at production (`Sim::rally_order_of`); a rally on an own underground structure is a Move
    to the point above it, not an object target. Without a parent Tunnel, or one whose tier lets the unit out, it stays
    inside. An entry's order whose target leaves the game meanwhile is dropped (`forget`), and the unit then walks
    straight out and idles.
  - **Onto a slot** (`ExitRule::Pad`, the Airfield's `Sim::release_onto_slot`, `sim/landing.rs`; a new aircraft starts
    landed on a free slot and takes off only for a rally point): the finished aircraft comes into the game down and full
    on the first slot no aircraft takes (*Production > Landing and rearming*), assigned to the Airfield, facing its
    rally point (east without one), with its rally's order, which lifts it off in its first tick. It uses no doorway
    (the doorway rule does not cover aircraft), nor parks (`Sim::park` is the doorways' only); while no slot is free
    (one rebased elsewhere still on it, or rising from it) it waits inside, finished. It replaced GH1's release over the
    Airfield's centre (a placeholder).
  - **Occupied** while a unit the building released is in its doorway (`Mover::exit` is the building's id). While it is,
    the next finished unit is held (progress at its total, `waiting`), the queue behind it doesn't advance, and it is
    released in the first tick the doorway is free (for the portals, the design's point 5: a unit waits inside until the
    doorway is clear). So at most one unit is in a doorway, or in each door of a building with several exit sides, which
    waits only while every door is occupied.
- **The heading** (`EnergyDoorway::heading`; `release`; `Sim::release_unit`): **towards the rally
  point** (`Rally::point`, where the owner last saw an object) if that direction is open and its way out is free;
  else **the nearest open direction whose way out is free**: of the arc's ends and the open ones of 32 fixed
  headings (`exit::HEADINGS`, every 11.25° from east, exact under the square's eight symmetries), the one at the
  smallest angle from the rally point's direction, ties clockwise first (**the Director's reading**); with every
  way blocked, the nearest open one all the same (the unit stops half out, point 4). With **no rally point**: a
  random one of the open headings whose way out is free, uniformly (all the open ones if none is free). **A way
  out is free** (`EnergyDoorway::way_out_free`) when the unit's box, swept from the centre to one unit-length
  beyond where it comes clear (`outside`), enters no blocked tile of the grid of the unit's own class and size (the
  true grid; the footprint's own tiles don't count, the map's edge does) and no unit of its layer
  (`nav::segment_enters_box`). The release waits while the unit's box at the centre isn't clear, of tiles or of
  units (nearly never: only a unit in the doorway, which occupies it, can be there).
- **The sim's Rng in production** (its first use): the random heading is `Rng::below(n)` among the `n` candidates,
  drawn in `Sim::release_unit` (economy phase, producers in id order) **only when `n` is 2 or more**, and only by a
  portal without a rally point, in the tick it releases. A Barracks never draws, nor does a portal with a rally
  point, so the GDO goldens don't move. The Rng is hashed and saved, so replays and saves draw the same headings.
- **Rally points** (`production/rally.rs`): `Rally::Point` or `Rally::Object { id, at }`. A released unit takes its
  **default right-click command** on the rally target (`systems/controls/interface.md > What a rally point makes a new
  unit do`), at its release, from where it appears (out of a portal, the centre: its path starts there), through
  `Sim::give_order` like a player's: `Sim::rally_order` is `Sim::default_order` (`orders/resolution.rs`, the one rule of
  *Commands > Default orders*) on the target as the owner knows it, so a Drone rallied on a patch gathers there, on an
  enemy unit follows it and on an enemy structure moves to it (it is unarmed), a Peacekeeper attacks an enemy, and a
  rally on the ground is a Move there. Without a rally point it walks out of the doorway and stops (out of a portal;
  along its random heading; where it comes clear). The producer itself as the target clears the rally. A rally on an
  object that is removed and that the owner doesn't remember resets to None (`Production::forget`). At the end of each
  tick `rally::follow` (`Sim::follow_targets`) notes where the owner sees the object: an **enemy unit** leaving its
  sight turns the rally into a ground rally at its last-seen position, so an enemy dying in the fog changes nothing; a
  **structure** or a resource stays the rally out of sight, at its last-known position, until the owner sees its place
  without it, and a rally may be set on one the owner only remembers. **A Tunnel** takes one too, for the units it
  ejects (`factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState`, Rally point), set by the same
  `SetRally`; it produces nothing, so it holds it on its `TunnelState::rally`, hashed and saved only while set
  (`Object::rally` and `rally_mut` give a building's wherever it is held, for `rally::follow`, the removal's forget and
  the indicator). A unit a player's Eject brings out takes its default command on it as it comes out
  (`Sim::exit_order`, on either lane), with none a Move 1 grid unit straight out; a unit an expansion produces keeps its
  expansion's (`factions/syndicate/structures/README.md > Rally Point Behavior`), and walks out and idles once that
  target left the game (`Eject::order_dropped`). Tests: `tests/tunnel_network/rally.rs`.
- **On an unfinished building** (the rally point can be set on a building under construction or transformation, for
  every faction): a type takes one if it has one finished (`production::takes_rally`: a `ProductionDef` and no
  `ResearchDef`, so the Barracks, the portals, the Hideout, the Recruitment Hall, the Armory, the Altar, the Cathedral,
  the Airstrip and the Junkyard; not the Temple, the Garrison, whose panel has none, nor the Shrine), a site, an
  expansion's included, or under Warp In. Its functions held back (`Object::production` is `None`), it holds a
  `Production` with the rally alone while one is set, and `None` again once it is cleared, so a game that sets none
  keeps its hashes (the goldens'), but for a vehicle building's site, which holds its default one from its placement
  (below). The gate's `SetRally` takes the player's buildings of such a type, finished or not, but a Tunnel only in
  operation, as its other commands (`factions/syndicate/units/agent.md > While the Tunnel is under construction`): a
  Tunnel site is dropped, and `NotATunnel` if all are (`production::takes_rally_unfinished`, the panel's rule); its
  other production commands only producers at work (`Object::is_operational`), so a Train to the site is `NoProducers`.
  `Sim::start_functions` keeps the rally as the functions start (the rally point is kept when the building completes); a
  cancelled Warp In takes it away with the portal. Tests: `tests/cults_construction/rally.rs` (Verification in the sim,
  a Storage's and a Garrison's sites), `tests/warp_in/rally.rs` (a portal kept through completion and lost with a
  cancel, an Egress Node) and `tests/expansions/building.rs` (a Hideout's site).
- **A vehicle building's default rally point** (`core/entities.md > Entrance and exit > Exit Doorway` point 7): idle
  wheeled and tracked vehicles stand their ground, so a building that releases them through an exit side starts with a
  rally point straight out from the middle of that side, at a placeholder distance of 3 grid units. A def field,
  `ProductionDef::default_rally` (grid units, `None` for every other producer; `defs_are_consistent`: only with
  `ExitRule::Side`, for a type that makes a wheeled or tracked vehicle), which the Junkyard sets to 3, so that M6's
  Factory only sets it too. `production::default_rally` places it (`Door::spot` of the type's one exit side, as the
  placement turns and flips it), and `Sim::new_object` sets it as the building's object comes into the game, whichever
  way (a scenario's spawn, a site, a GDO placement), so a site has it from its placement: `transform::hold_back` keeps a
  rally the object has, in a `Production` that holds it alone, and `Sim::start_functions` keeps it at completion. It is
  an ordinary rally point, hashed and saved as any (a Junkyard's game moves from its first tick: `cults_vehicles`
  re-blessed), which the rally commands move or clear (on the building itself). **Placeholder (not in the design: a spot
  off the map, or on ground a vehicle can't stand on)**: the point of the map nearest to it (`Map::clamp_point`), one
  the gate would take, and kept on any ground, as one set by hand may be. A saved game's building placed before it
  existed has none, and loads with none: loading builds no object anew. Tests: `tests/junkyard/rally.rs` and `exit.rs`;
  in the client, `crates/game/tests/commands/junkyard.rs` (and the design's Verifications: the marker 3 grid units out
  of side C, a right-click on the Junkyard clearing it, one turned a quarter) and `crates/game/tests/commands/
  factory.rs` (the Factory's, 3 grid units out of side B).
- **Parking round a taken rally point** (`sim/producers/park.rs`; `core/entities.md > Entrance and exit
  > Exit Doorway` point 7): a vehicle released to a rally point where vehicles are already parked takes the nearest free spot round it. It is the end of one move
  only: the rally Move to a point of a wheeled or tracked vehicle just made and let out of an exit side's doorway, the
  Factory's (`Sim::release_unit`) and the Junkyard's trained ones (`Sim::let_out`, `Sim::park_out_of`); not
  infantry, an ejected or released unit, a portal's, a Tunnel Network's or an aircraft. `Sim::park` gives that Move
  the spot as the unit's own destination (`orders::Order::slot`, the magic box's field), so it travels and arrives as
  any Move, and a player's Move keeps its own arrival. **Taken**: within the vehicle's reach of the point (the half
  diagonal of its Silhouette) stands a unit that doesn't yield (a wheeled or tracked vehicle:
  `UnitBaseDef::yields`) or lies the destination of another of its owner's vehicles' Moves (its claim, as a
  builder's on its spot: **placeholder**). **Free**: nothing takes it, the vehicle fits there in four facings
  (`Sim::check_unit_fits_facing`), it is off the lane out of the doorway (**placeholder**), and the straight way
  there from the door, the vehicle's width and `Production::parking_lane_margin_su` more each side, meets no taker
  and no claim (**placeholder**: a spot behind the cluster would leave it stopped short in front of it, by
  MovingToLocation's occupied-target rule, in the line toward the door the rule does away with); for a vehicle that
  can't turn in place (FixedTurnRadiusMovement), it lies outside both of its turning circles at its pose once out of
  the doorway, in the lane's box facing out (**placeholder**: a point inside one is reached only by a loop in front of
  the door). **The search**:
  rings `Production::parking_step_su` (8) apart out as far as it takes, to the map's corner farthest from the
  point, each from the point straight beyond the point round both ways, the first free point the spot; none on the
  map, and it drives to the point (**placeholder**). Nothing new is stored: the slot is the order's, hashed and saved
  with it. Tests: `tests/factory/parking.rs` (five Raptors and five Twisters round the Factory's default point; with it
  cleared; the stall stays the player's), `tests/junkyard/parking.rs` (Verification 1 to 3) and the goldens
  `gdo_vehicles` and `cults_vehicles` (re-blessed: its second Seeker parks at the free spot nearest the first).
- **Tests**: `src/production.rs` and `production/exit/tests.rs` (the queue, the Barracks' door in all 8 orientations and
  its rule, the room before a door, the Hall's four doors and their order), `recruitment/tests.rs` (the area, the exact
  capacity, the claims and their order, the lineages' points), `recruitment/preview/tests.rs` (the preview's claimants
  in their order, completed before pending, the design's placement order, the design's tie rule as the game's claims
  split it, the Effectiveness rounded down, off-map tiles, known Water and unexplored ground, a Hall flush against the
  edge at 70%; in the client, `placement/recruitment_areas/tests.rs`, the pending Halls' order, the mesh and the label's
  place, and `crates/game/tests/commands/recruitment_areas.rs`, with the fog on: its Verifications, a Hall never seen,
  the label, a selected Hall's claims and an enemy's none, and one at the edge and in the corner), `tests/recruitment/`
  (a full Hall's 6 → 20 in 2688 ticks then none, 50 tiles' 10 at 384 ticks, buildings in the area, Halls sharing tiles
  and one lost in a tick, a destroyed Hall's Recruits and capacity, a lost Recruit restarting a full Hall, orphans, X, a
  `Train`, the rally on the ground and on a patch, a game replayed and saved, and the sides a Recruit leaves by, up to
  every door occupied), `production/exit/energy/tests.rs` (the 32 headings' symmetry, the Robo Portal open all round and
  the Bio Portal's arc in all 8 orientations, a wide doorway's arc from corner to corner, the walk out, the choice of
  heading and its ties and draws, a way out blocked by a cliff, by units and by the map's edge), and
  `tests/production/`: `queue.rs` (times, the power ratio, train and cancel, the limit of 20, Unit Control, the gate,
  group production, refunds, a game replayed and saved), `capacity.rs` (the army caps at production start, the design's
  and the design's Verifications with a real deployment, the waits and their notification, id order, the refunds of a
  waiting and of a producing producer, a cancelled wait, a producer without power, waits saved and replayed, and a
  portal over capacity), `rally.rs` (each kind of target, clearing, an enemy leaving sight, a remembered structure),
  `exit.rs` (the verification of the exit doorway, all 8 orientations, a crowd of idle units, a half-blocked exit, a
  path from inside the footprint, no way back in), `stalls.rs` (walled in by a building and by units and freed again,
  the waiting unit's refund, saves in the middle of an exit, and a random game of 3 000 ticks around four doorways),
  `portals.rs` (Verifications: a Drone's and a Sabre's times and their walk straight out of the centre, the heading for
  a rally point in every direction and on an object, the Bio Portal rallied behind it and its arc in all 8 orientations
  against 9 rallies, random headings by seed, a way walled off, rallies on an enemy, a destroyed portal's refund, a
  replay and a save in the middle of a walk), `portal_stalls.rs` (a portal ringed by units, its unit half out and the
  next held at 100% until the first is out, that unit's refund, and negative tests of I1 and I2 around the energy
  doorway) and `half_out.rs` (a Sabre stuck half out is a normal unit; which auto-targets an enemy in reach; carries out
  an Attack and is attacked; a click picks it: the client's `Selectables::at`).
