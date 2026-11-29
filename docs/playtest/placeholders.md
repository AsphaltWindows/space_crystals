# Placeholders

Every number and rule the code marks as a placeholder, for a playtest ([the playtest notes](README.md)): what the
design doesn't give yet, so the implementation chose it. A mark says `Placeholder (` and why: "not in the design",
or the question that asks for it (Q0001 is the art direction, Q0147 the computer players). When something in a game
looks or feels arbitrary, look here first; a finding about one of these is a finding about the placeholder, and
worth reporting with its name.

From the count on, this page is generated from the code's comments: each entry is the mark's sentence (with the one
before it when the mark opens its sentence), the constant or field it documents with its value, the questions it
names, and its file. Entries are under their faction where the file's path names it or one of its types, else under
their crate and system; the computer players' are under their own heading, by layer and faction.

Nothing checks that this list is current, as the tunables move (slices M5-X1 and M5-X2 put them in a ruleset and in
data files). Regenerate it before a playtest:

    UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::placeholders

<!-- generated: placeholders, begin; regenerate it, don't edit it -->

254 marks.

## GDO (13)

- **Q0001** The GDO's mine (`factions/gdo/units/twister.md > Mines`, design change 0366, slice M6-GK): "closer to a permanently deployed unit" (design change 0426), so drawn as a unit's body, small and untagged: an octagon of its 16 su Silhouette, its label, "ME", the first and last letters of its one-word name, on its portrait only. Placeholder (Q0001): its look and its hiding ("hidden underground") are slice M6-GM's, which has a Twister lay it; it has no panel ("no commands in its panel yet"). (`crates/game/src/kinds/gdo/mine.rs`)
- `sight_range: 0.0`: Placeholder (not in the design: a mine's SightRange): 0, as a map resource's: it is hidden underground. (`crates/sim/src/defs/gdo/mine.rs`)
- `NONE`: Placeholder (not in the design: a mine's armour): none. (`crates/sim/src/defs/gdo/mine.rs`)
- `groupable: true`: Placeholder (not in the design: the Outpost's Groupable): true, as every GDO building that constructs nothing (only the constructors, the Deployment Center and the Extraction Facility, and the Radar Station aren't). (`crates/sim/src/defs/gdo/structures/outpost.rs`)
- `SingleTarget`: Placeholder (not in the design: the Dragonfly's TargetType): SingleTarget, its Damage a missile's. (`crates/sim/src/defs/gdo/units/dragonfly.rs`)
- `aim_ticks: 2`: Placeholder (not in the design: the explosion's timings): an Aim of 2 frames, the Recruit's, and its blast at the end of a 1-frame Firing. (`crates/sim/src/defs/gdo/units/drone_operator.rs`)
- **Q0181** `separation_radius: Some(32.0)`: Placeholder (Q0181): SeparationRadius 32 su, its Silhouette's side and 8 su, as the Sparrow's and the Dragonfly's 48 on their 40 (`systems/units.md > Air Collision`: "Must be larger than the unit's Silhouette"). (`crates/sim/src/defs/gdo/units/drone_operator.rs`)
- `SingleTarget`: Placeholder (not in the design: the Hornet's TargetType): SingleTarget, its Damage a missile's. (`crates/sim/src/defs/gdo/units/hornet.rs`)
- **Q0181** `separation_radius: Some(56.0)`: Placeholder (Q0181): SeparationRadius 56 su, its Silhouette's side and 8 su, as the Sparrow's and the Dragonfly's 48 on their 40 (`systems/units.md > Air Collision`: "Must be larger than the unit's Silhouette"). (`crates/sim/src/defs/gdo/units/hornet.rs`)
- `SingleTarget`: Placeholder (not in the design: the Raptor's TargetType): SingleTarget, its Damage a missile's. (`crates/sim/src/defs/gdo/units/raptor.rs`)
- `unit_control_cost: Some(2)`: Placeholder (not in the design: the Supply Chopper's UnitControlCost): 2, a vehicle's
  (the Raptor's, the Twister's, the Hornet's); `factions/gdo/overview.md > Unit Control`.
  (`crates/sim/src/defs/gdo/units/supply_chopper.rs`)
- **Q0181** `separation_radius: Some(68.0)`: Placeholder (Q0181): SeparationRadius 68 su, its Silhouette's side and 8 su, as the Sparrow's and the Dragonfly's 48 on their 40 (`systems/units.md > Air Collision`: "Must be larger than the unit's Silhouette"). (`crates/sim/src/defs/gdo/units/supply_chopper.rs`)
- `SingleTarget`: Placeholder (not in the design: the Twister's TargetType): SingleTarget, a machine gun's (the Seeker's and the Sparrow's). (`crates/sim/src/defs/gdo/units/twister.rs`)

## Syndicate (8)

- A unit of a type not in the list is never inside in a game: only a debug game puts another faction's units in the network (the sim's Enter takes any unit of the Tunnel's owner). Placeholder (not in the design): such a type has no tile. (`crates/game/src/command_ui/interface/templates/syndicate/eject_menu.rs`)
- `firing_ticks: 1`: "surge interval 16 frames (1 s)": plan decision T97's split of it, Placeholder (not in the design: the split): Firing 1, Cooldown 1 and Reload 14, the surges' cadence once slice M6-SL aims only once while engaged (until then each surge aims again, as every attack does). (`crates/sim/src/defs/syndicate/units/laser_battery.rs`)
- **Q0181** `separation_radius: Some(52.0)`: `systems/units.md > Air Collision`: "SeparationRadius — per unit type [...] Must be larger than the unit's Silhouette", and the Phantom's isn't given: Placeholder (Q0181), its Silhouette's side and 8 su, as each radius the design gives is (the Sparrow's and the Dragonfly's 48 for 40, the Specter's 64 for 56). (`crates/sim/src/defs/syndicate/units/phantom.rs`)
- **Q0181** `separation_radius: Some(48.0)`: `systems/units.md > Air Collision`: "SeparationRadius — per unit type [...] Must be larger than the unit's Silhouette", and the Prism's isn't given: Placeholder (Q0181), its Silhouette's side and 8 su, as each radius the design gives is (the Sparrow's and the Dragonfly's 48 for 40, the Specter's 64 for 56). (`crates/sim/src/defs/syndicate/units/prism.rs`)
- Its TurnRate isn't given: Placeholder (not in the design: the Specter's TurnRate), 8°/frame, as the Phantom's and the Sparrow's. (`crates/sim/src/defs/syndicate/units/specter.rs`)
- `projectile_speed: Some(SU_PER_GU / 24.0)`: its 24-frame fall, which slice M6-SA builds (`UnitDef::bomb_fall`, plan
  decision T100); until then its bomb flies as every projectile does, at a speed: Placeholder (not in the design: a
  speed for the bomb), 64 su in 24 frames, so that a drop at its full Range of 1 grid unit falls for the design's 24
  frames. (`crates/sim/src/defs/syndicate/units/specter.rs`)
- `reload_ticks: 150`: Until then: Placeholder (not in the design: a Reload for a single payload), a bomb every 160 frames, its re-arming time, Aim, Firing and Cooldown included. (`crates/sim/src/defs/syndicate/units/specter.rs`)
- `SUBTERRANEAN_TRANSPORT_BURROWED`: Its other handling underground isn't given: Placeholder (not in the design: its Acceleration, Deceleration, TrackWidth and ReverseMaxSpeed underground), its above-ground type's. (`crates/sim/src/defs/syndicate/units/subterranean_transport.rs`)

## Cults (12)

- No rally point, so no C and no right-click (`crate::command_ui::resolution::object_right_click`): Placeholder (not in the design: the Shrine's panel has no C), as the Temple's. (`crates/game/src/command_ui/interface/templates/cults/shrine.rs`)
- No rally point, so no C and no right-click (`crate::command_ui::resolution::object_right_click`): Placeholder (not in the design: the Temple's panel has no C). (`crates/game/src/command_ui/interface/templates/cults/temple.rs`)
- The Shrine itself resolves no right-click: it has no rally point (its panel has no C; Placeholder (not in the design)). (`crates/game/src/command_ui/resolution/tests/shrine.rs`)
- The Temple itself resolves no right-click: it has no rally point (its panel has no C; Placeholder (not in the design)). (`crates/game/src/command_ui/resolution/tests/temple.rs`)
- Its aircraft take off "along it toward C" (`production`). Placeholder (not in the design: where its ejected and
  released Recruits come out): the exit doorway of side C, the end its aircraft take off toward, opposite its entrance
  as every pool building's exit is (`factions/cults/structures/README.md > Choosing Recruits, Release and Eject All`).
  (`crates/sim/src/defs/cults/structures/airstrip.rs`)
- `search_radius: 6.0`: Placeholder (not in the design: the Recruit's sections name no search radius for a patch that runs out; the Drone's and the Agent's 6 grid units, themselves placeholders, design changes 0123 and 0295). (`crates/sim/src/defs/cults/units/recruit.rs`)
- Placeholder (not in the design: an augmentation finished and waiting for the doorway as its building goes), read as a
  training is (design change 0349 point 3): an Altar whose exit is walled off, so that the Recruit a first Release let
  out stands in its doorway, holds a Militant whose Enhanced Constitution is done, waiting for the doorway, still
  unaugmented (an order's Augmentations are the unit's as it comes out), and a second Militant whose Improved Metabolism
  is queued behind. (`crates/sim/tests/altar/destruction.rs`)
- Placeholder (not in the design: a default rally point off the map, or on ground a vehicle can't stand on): a Chop Shop one tile in from the map's west edge, its side C facing it, has its rally point at the map's edge, the point of the map nearest to 3 grid units out, which the gate would take; one with water there has it on the water, as a rally point set by hand may be. (`crates/sim/tests/chop_shop/rally.rs`)
- A suppressed unit's attack under way: its aim is cancelled, a Firing begun lands (`sc_sim::suppress`, Placeholder (not in the design)). (`crates/sim/tests/prayer_mobile/suppress.rs`)
- A Recruit healing under its Q keeps its buff and heals on: the buff was given at the moment of casting (`factions/cults/structures/shrine.md > Abilities`: "receive the buff for its duration"; the most literal reading, Placeholder (not in the design: the caster's destruction)). (`crates/sim/tests/shrine/doors.rs`)
- A Recruit that walks out of the circle at once heals its 30 HP all the same, and so does one that goes into the Shrine and heals there (Placeholder (not in the design): a buff works wherever its unit is). (`crates/sim/tests/shrine/health.rs`)
- A command naming several casts from one, the first in id order with the energy (Placeholder (not in the design)): of two charged Shrines, the first pays; with the first short of it, the second. (`crates/sim/tests/shrine/refusals.rs`)

## The rules (`crates/sim`)

### Aircraft (6)

- One that hasn't flown yet starts at IdleSpeed: Placeholder (not in the design: a Glider that comes into the game in the air, as a debug spawn does, is flying at IdleSpeed). (`crates/sim/src/movement/glider.rs`)
- Circling (`Aim::Circle`): without a goal it circles its orbit (`Mover::orbit`) at IdleSpeed, on the idle circle's radius of `Air::idle_circle_gu` (design change 0354: a fixed radius of 1 grid unit), clockwise: Placeholder (not in the design: which way a Glider circles). (`crates/sim/src/movement/glider.rs`)
- A point inside its turn at the speed it has, which it would circle without ever reaching, it slows down for, to IdleSpeed, until it can turn onto it: Placeholder (not in the design: how a Glider reaches a point just beside it). (`crates/sim/src/movement/glider.rs`)
- An order given meanwhile waits for the runway's end: Placeholder (not in the design: a takeoff run cut short). (`crates/sim/src/mover/flight.rs`)
- **Q0120** `separation_push_su = 2.0`: Space units per tick. Placeholder (Q0120 point 1: the design gives the radius, not the strength of the push). (`crates/sim/src/tuning/air.rs`)
- `circle_pull = 0.5`: How strongly a Glider flying onto its circle turns in toward it, per radius of distance off it (`movement::glider`: the heading it wants blends the circle's tangent with the way to the circle, by this times its distance off the circle over the radius). Placeholder (not in the design: how a Glider joins its circle). (`crates/sim/src/tuning/air.rs`)

### Augmentation (2)

- For the others, Placeholder (not in the design: no such kind can be augmented): the field that is their MaxSpeed, the forward one alone for a fixed turn radius, and for a model with momentum the thrust that balances its drag at the new top speed. (`crates/sim/src/augmentation/stats.rs`)
- The debug command can take one away, which the game never does: Placeholder (not in the design: none is lost but with
  the unit or into a vehicle), its MaxHP then going up or down by the same rule.
  (`crates/sim/src/augmentation/stats.rs`)

### Buildings that hold units (5)

- A tile whose terrain the unit can't stand on (`nav::box_on_terrain`) is passed over, so no unit lands on terrain it can't stand on, and none starts outside the footprint. Placeholder (not in the design: how the units spread over the footprint): design change 0349 has "spread over it", and "No placement order". (`crates/sim/src/sim/holding/evacuation.rs`)
- As what: as they are, the units an entry reserved too, as Recruits (the refunds of `Sim::remove_objects` come between:
  "Orders are cancelled with a full refund"); the unit a finished training was letting out as its new type
  (`Sim::evacuate`, `Sim::train`), and the one a finished augmentation order was letting out augmented (slice M5-N1b,
  `Sim::augment`): Placeholder (not in the design: an augmentation finished and waiting for the doorway as its building
  goes), read as a training is ("its training was complete"), unrefunded. (`crates/sim/src/sim/holding/evacuation.rs`)
- The units of `evacuations` come out inside their buildings' former footprints, which have left the game, building by building, all in this call (module docs): each at the first tile from the next one in the footprint's order where it stands as what it comes out as (`Sim::footprint_spot`), facing as it did, idle, a finished training's unit trained into its new type there (`Sim::train`, a `SimEvent::KindChanged`), a finished augmentation order's augmented (`Sim::augment`), each with a `SimEvent::Evacuated`. Placeholder (not in the design: a footprint none of whose tiles a unit can stand on, whose terrain was buildable but isn't passable for it): the unit leaves the game (`Sim::remove_held`), with the units it would have consumed. (`crates/sim/src/sim/holding/evacuation.rs`)
- (M5-N3) Release one: the tech buildings among them (`holding::staffed`, else `Reject::NoHolders`: a pool building releases by its queue) with a unit of the kind in their pool take it, `Reject::NoRecruit` if none has (the kind's button "is greyed if there are none"), each letting its own out: Placeholder (not in the design: A/S/D/F to several Temples), read as Eject All is ("every one of the selection"). (`crates/sim/src/sim/holding.rs`)
- `entry_standoff_su = 8.0 / 2.0`: (M5-F1) How far clear of the wall a unit's walk into a building that holds units ends (`EntryPath::stand`), space units: half of the Tunnel's entry reach (`Tunnel::entry_reach_su`, 8 su), within which it goes in all the same. Placeholder (not in the design: where a unit on its way in stops is the implementation's). (`crates/sim/src/tuning/holding.rs`)

### Combat (6)

- Placeholder (not in the design: what a missile fired at an object that left the game while it was being fired, in its Firing, keeps): it is launched at the spot alone (`AttackPhase::FiringAt`'s target is cleared then), as at the ground, a Ground blast. (`crates/sim/src/combat/area.rs`)
- (M5-N11) A unit that holds its fire, suppressed, starts no sequence, and an aim under way is cancelled; a shot, a cooldown or a reload under way runs on to its end (`crate::suppress`: Placeholder (not in the design)). (`crates/sim/src/combat/phases.rs`)
- Against a target that stands still it takes a DoublyDisjointed projectile's time (`super::flight_ticks`); a target that runs from it puts its arrival off (`Projectile::lands_at`, the tick it would land in if its target stood where it is now). Placeholder (not in the design: what it flies at, and when it has reached its target): the target's centre, where a DoublyDisjointed projectile flies to, and a step at most short of it. (`crates/sim/src/combat/projectiles/homing.rs`)
- A target that leaves the game in flight, killed by another attack or taken off the map (`super::forget`). Placeholder (not in the design, which says only "The projectile cannot miss"): the missile flies on to where its target last stood and lands there, hitting nothing, as a FullyConnected shot at a target destroyed before it lands "hits nothing" (`systems/combat.md > FullyConnected > Hit timing and overkill`: "Overkill is intentionally wasteful"). (`crates/sim/src/combat/projectiles/homing.rs`)
- **Q0126** (M5-K) A single-target projectile (no type of the game fires one since 0445; the sim's tests' dart,
  `super::testing::DART`) hits the object at the spot where it lands (`Targets::at_the_spot`), or nothing. Placeholder
  (not in the design: which object, of those at the spot, a single-target projectile hits, and whether a structure
  counts): TailDisjointed's rule (`systems/combat.md > TailDisjointed`, Q0126), whose words for the spot are
  DoublyDisjointed's. (`crates/sim/src/combat/projectiles.rs`)
- Its own weapon's sequence under way, if any, runs on to its end meanwhile, and it starts none: it engages nothing
  until it is locked. Placeholder (the design says only "aims at the target continuously"): the count is the order's
  ticks, not the ticks it faces the target (the Rocketman turns 180° a frame: it faces its target from its first tick),
  and the lock is complete only once no shot of its own weapon is being fired. (`crates/sim/src/combat/target_lock.rs`)

### Construction and placement (7)

- Along it, the point nearest the unit first, then further and further from there both ways, `tuning::construction::Construction::hug_step_su` at a time, of two as far the clockwise one first (Placeholder (not in the design: the way along the wall, and how finely it is searched): the nearest part either way, 0339 leaving it to the implementation, "shorter way first, with a fixed tie-break"). (`crates/sim/src/sim/spot_work.rs`)
- A unit claims its spot as it gets the order, not on arrival (Placeholder (not in the design: when a builder claims its part of the wall), 0339 leaving it to the implementation), so that the units of a group, those nearest the footprint first, spread along the wall as they set off, each from its own nearest part, and none walks to a part another is walking to. (`crates/sim/src/sim/spot_work.rs`)
- Each leg presses on (`Mover::press_on`): Placeholder (not in the design: a builder's walk to its spot), as design change 0315's walk to a hatch (`factions/syndicate/units/agent.md > Gathering > Gathering rules`, "Waiting at the hatch"), since a unit short of its spot builds nothing: blocked near it by units that won't move, the builders already at theirs, it doesn't count as arrived (`systems/controls/command_behaviors.md > MovingToLocation > Occupied target location`) but steers round them, looks for other routes, and ends its walk when none is left, as any stuck unit does. (`crates/sim/src/sim/spot_work.rs`)
- Where unit `id` heads for now on its way to `spot` beside the footprint `at` (design change 0339: it "wall-hugs along the footprint"), never over the footprint, since the site waits for a Recruit of the order standing on it (design change 0362, `sim/builds/shared.rs`), nor through the builders at the wall: straight to its spot while that way keeps its box off the footprint and off the rooms of the others' spots among `claims` (`placement::crosses`); else round them, along the wall a row further out than its spot's (`placement::Wall::row_of`: row 1 for a builder's spot, which nobody waits on), by that wall's corners where the way along it turns, the shorter way round (`placement::Wall::next_corner`), to its point nearest the spot, and in from there, between the builders beside the spot, whose rooms leave a box and twice the standoff clear (Placeholder (not in the design: the way round the footprint)). (`crates/sim/src/sim/spot_work.rs`)
- `build_standoff_su = 8.0 / 2.0`: Placeholder (not in the design: how far from the footprint and from each other builders stand), space units: a builder (`crate::spot_work`, slice M5-E) keeps this much room round its box, so that it stands this far clear of the footprint, on the builders' wall within `Construction::build_reach_su`, and twice this far from the builders beside it. (`crates/sim/src/tuning/construction.rs`)
- `hug_step_su = 4.0`: Placeholder (not in the design: how finely a builder looks along the wall for room), space units: design change 0339's wall-hug (`placement::Wall::hug`) tries the points of the wall this far apart, from the part of the footprint closest to the builder, so that a builder stands within this of the room the one beside it keeps (`Construction::build_standoff_su`). (`crates/sim/src/tuning/construction.rs`)
- `respot_ticks = 16`: Placeholder (not in the design: how soon a builder that couldn't get within reach looks again): in the ticks that are multiples of this, a worker working from a spot beside a footprint whose walk is over out of reach of the footprint looks again for a free spot within reach, and walks there (`crate::spot_work`, slice M5-E). (`crates/sim/src/tuning/construction.rs`)

### Movement (27)

- `stagger = 4`: `docs/movement.md > 5.6`: a unit runs its staggered checks in the ticks where `(tick + id) % stagger == 0`. Placeholder (not in the design): the movement implementation's (slice M1-D); a quarter of the units check in each tick, and each unit four times a second. (`crates/sim/src/tuning/movement.rs`)
- `jammed_ticks = 12`: `docs/movement.md > 6.3`: a unit that found no way forward for this many ticks in a row counts as stationary for the others. Placeholder (not in the design): the movement implementation's (slice M1-D), three quarters of a second. (`crates/sim/src/tuning/movement.rs`)
- `avoid_commit_ticks = 16`: `docs/movement.md > 6.3`, rule 4: a switch of `avoid_side` commits for this many ticks. Placeholder (not in the design): the movement implementation's (slice M1-D), a second, so that a unit doesn't swap sides at every contact. (`crates/sim/src/tuning/movement.rs`)
- `lean = 0.3`: `docs/movement.md > 6.3`, rule 4: from this share of its move along the blocker's face on, a unit goes around on the side it leans to; below it the contact is head-on and `Mover::avoid_side` decides. Placeholder (not in the design): the movement implementation's (slice M1-D). (`crates/sim/src/tuning/movement.rs`)
- `row_clearance_su = 2.0`: The detour round a row of its owner's firing units passes the row's box at this distance, space units, so that the leg after it clears the row's corner (`movement::round`). Placeholder (not in the design): slice M3-G2's. (`crates/sim/src/tuning/movement.rs`)
- `lane_look = 4.0`: (G) Lane seeking (`docs/movement.md > 6.3`): how far ahead a unit looks for units to pass, in its own lengths. Placeholder (not in the design): 96 su for a Peacekeeper: at 4 su per tick each way, two of them have 12 ticks to step out of each other's way. (`crates/sim/src/tuning/movement.rs`)
- `lane_reach = 3.0`: (G) Lane seeking: a unit steps towards a clear lane at most this far to either side, in its own widths, and looks no farther for units in its way; with none that near it settles for the best gap between them. Placeholder (not in the design): slice M1-G1's. (`crates/sim/src/tuning/movement.rs`)
- `lane_around_idle = 4.0 / 3.0`: (G) Lane seeking: a unit walks around a group of idle units that would make way for it only if a clear lane is this near, in its own widths; else it walks through the group, between its units, and they step aside. Placeholder (not in the design): slice M1-G1's. (`crates/sim/src/tuning/movement.rs`)
- `lane_margin_su = 2.0`: It is what spreads two dense groups that meet: a unit squeezed between two oncoming lanes takes the middle, and the units on the outside, which have room, move out until this much is free. Placeholder (not in the design): slice M1-G1's. (`crates/sim/src/tuning/movement.rs`)
- `lane_tie_su = 4.0`: (G) Lane seeking: when the clear lanes to the left and to the right are this close to equally far, the unit takes its `Mover::avoid_side`: Right at first, so head-on units pass like traffic. Placeholder (not in the design): slice M1-G1's. (`crates/sim/src/tuning/movement.rs`)
- `lane_near = 0.5`: (G) Lane seeking: of two gaps between lanes, the unit takes the farther one only if it is wider by this share of the extra way, so it doesn't hop from gap to gap as the units around it shift. Placeholder (not in the design): slice M1-G1's. (`crates/sim/src/tuning/movement.rs`)
- `lane_oncoming_cos = -0.5`: (G) Lane seeking: a unit counts as oncoming when its heading is against the mover's by more than this cosine (within 60° of straight at it). Placeholder (not in the design): slice M1-G1's. (`crates/sim/src/tuning/movement.rs`)
- `yield_centred_su = 4.0`: Friendly yielding (0022): an idle unit whose centre is within this many space units of the line a mover walks along stands "in the middle" of its way, and steps to the side the mover isn't going round on; farther out it steps to the side it is already on. Placeholder (not in the design): slice M1-Y's. (`crates/sim/src/tuning/movement.rs`)
- `yield_min_sidestep_su = 1.0`: Friendly yielding (0022): the shortest sidestep, space units. Placeholder (not in the design): one, so that a request always moves the unit a little. (`crates/sim/src/tuning/movement.rs`)
- `yield_chain_depth = 4`: Friendly yielding (0022) in a dense idle group: a sidestep blocked by another idle unit of the owner passes the request on, at most this many units deep; beyond that the first unit stays an ordinary blocker (`docs/movement.md > 6.6`). Placeholder (not in the design): slice M1-Y's. (`crates/sim/src/tuning/movement.rs`)
- `stuck_grace_ticks = 8`: `docs/movement.md > 6.5`: a stuck unit that isn't in contact with a unit this very tick waits this many ticks more to meet its blocker again before it recovers without knowing it. Placeholder (not in the design): the movement implementation's (slice M1-D), half a second. (`crates/sim/src/tuning/movement.rs`)
- `step_halvings = 5`: (M5-V1) T78: "If blocked, it is halved up to five times, the free part is kept": a blocked turn of a Silhouette that turns with its facing, or a move up to an oriented shape that the sweep's contact leaves inside it by a rounding, is bisected this many times, so the unit keeps all but at most a 32nd of the free part. Placeholder (not in the design: its "exact geometric method is a technical choice"). (`crates/sim/src/tuning/movement.rs`)
- `turn_try_su = 4.0`: A spin of the Hand of Heaven (64x40, its corners 37.7 su from its centre) at its SpinRate, 1/3 radian a tick, takes 4 tries. Placeholder (not in the design: a technical bound). (`crates/sim/src/tuning/movement.rs`)
- `corner_speeds = 32`: It takes each turn at the one that makes it soonest, of those whose arc fits. Placeholder (not in the design, which leaves the method open: "the implementation may use pre-computed values"): 32 steps, 0.16 su a tick apart for the Hand of Heaven. (`crates/sim/src/tuning/movement.rs`)
- `FRAC_PI_8`: (M5-V3) The most a SpeedTurnRadiusMovement unit's arc turns between two of the poses at which the corner choice tests it against the nav grid: 22.5°. Placeholder (not in the design: a technical bound): between two tests the corners of the Hand of Heaven's Silhouette (37.7 su from its centre) bulge out of both by less than 1 su. (`crates/sim/src/tuning/movement.rs`)
- `tracked_miss_su = 1.0`: And how near to where it passes a waypoint it counts as there, braking for the corner at it (`Tracked::ahead`). Placeholder (not in the design: a technical bound). (`crates/sim/src/tuning/movement.rs`)
- `path_budget = 32_000`: `docs/movement.md > 5.5`: node expansions per tick within which the path server starts jobs. Placeholder (not in the design): the navigation library's (slice M1-C), a bound on a tick's path work. (`crates/sim/src/tuning/paths.rs`)
- `group_field_min = 4`: `docs/movement.md > 5.5`: from this many requests of one order group on whose goals the group's anchor sees, they share one Dijkstra field. Placeholder (not in the design): the navigation library's (slice M1-C). (`crates/sim/src/tuning/paths.rs`)
- `step_cost = 10`: `docs/movement.md > 5.3`: cost of an orthogonal step. Placeholder (not in the design): with `Paths::diagonal_cost`, 1 and √2 in whole numbers. (`crates/sim/src/tuning/paths.rs`)
- `chase_replan_gu = 1.0`: `docs/movement.md > 5.6`, "Chase target moved": a path to an object is planned again once the object is farther than this from where it was when the path was planned, grid units ... Placeholder (not in the design): slice M1-E's. (`crates/sim/src/tuning/paths.rs`)
- `chase_replan_share = 0.25`: ... or than this share of the unit's distance to it, whichever is more (`docs/movement.md > 5.6`). Placeholder (not in the design): slice M1-E's. (`crates/sim/src/tuning/paths.rs`)
- `chase_replan_ticks = 8`: It doesn't count against the repath cap. Placeholder (not in the design): slice M1-E's, a multiple of `Movement::stagger`. (`crates/sim/src/tuning/paths.rs`)

### Orders (1)

- (M5-H1) A Glider can't back off: its passes carry it through and away. Placeholder (not in the design: a Glider's target inside its MinRange; the Sparrow has none). (`crates/sim/src/orders/engage.rs`)

### Production (8)

- No type has it now: Placeholder (not in the design: the order of several exit sides, for a building that will have them). (`crates/sim/src/defs/structures/production.rs`)
- It appears with its silhouette wholly over the runway, against the `from` end, centred across it: Placeholder (not in
  the design: where over the end it appears), read from the Airstrip's stats (`factions/cults/structures/airstrip.md >
  Placeholder stats`). (`crates/sim/src/production/exit/runway.rs`)
- The run (`Runway::takeoff`, `Mover::takeoff`): it flies straight along the runway, speeding up toward its MaxSpeed, until its centre is past the `toward` end; then it goes where its order sends it, as any Glider (`movement::glider`). Placeholder (not in the design: where the run ends). (`crates/sim/src/production/exit/runway.rs`)
- A building with several exit sides (`ExitRule::Sides`, slice M5-C's; no type since design change 0342 gave the Recruitment Hall one exit side, B) has a door in the middle of each, and releases each unit through the first free one in its order (`Doorway::order`: the one facing the rally point, the bottom one without a rally point, then clockwise; Placeholder (not in the design: no building has several exit sides now)). (`crates/sim/src/production/exit.rs`)
- The doors in the order a unit tries them (`Sim::release_unit`), the first free one taking it: the one facing `toward`, the direction from the building's centre to its rally point, then the next ones clockwise (slice M5-C's rule for the Hall's four sides before design change 0342; Placeholder (not in the design: no building has several exit sides now)). (`crates/sim/src/production/exit.rs`)
- Placeholder (not in the design: a spot off the map, or on ground a vehicle can't stand on): the point of the map nearest to it (`Map::clamp_point`), so that it is one the gate would take (`Sim::check_production`: a rally point off the map is refused), and kept on any ground, as a rally point set by hand may be. (`crates/sim/src/production/rally.rs`)
- (M5-N3) Never a research structure, which has no RallyPoint (`factions/cults/structures/temple.md > Placeholder stats`: its panel has no Set Rally Point), its staff walking straight out of its exit side and stopping there (`core/entities.md > Structure Type > Exit Doorway` 2): Placeholder (not in the design: where a Temple's staff go). (`crates/sim/src/sim/producers/queuing.rs`)
- Each entry reserving a unit inside, a full queue has no free unit left either, and it is the refusal given. Placeholder (not in the design: which of the two refusals); the "nominal max 20" is above the capacity, so never reached. (`crates/sim/src/sim/producers/queuing.rs`)

### Repair (9)

- At a vehicle it closes in and follows it, as a Move to a unit does (`orders::travel::approach`, Follow: it stops within proximity, `tuning::orders::Orders::proximity_su`, and sets off again once the vehicle leaves it), so that a vehicle that drives off takes its repairers along (`RepairWork::Follow`). Placeholder (not in the design: how a repairer keeps up with a vehicle): T83's "as a melee attacker does" read as the Follow's proximity, which is the reach a repairer works within; a Follow whose move fails ends the order, as a Move's. (`crates/sim/src/orders/repair.rs`)
- A kind with none of these has no terms, and isn't repaired. Placeholder (not in the design: a paid repair of a target bought with another resource): a repairer that pays pays in Space Crystals, so it doesn't repair a target whose price isn't in them (a Tunnel's is in Supplies, and only the Agent, which repairs it for free, repairs it). (`crates/sim/src/repair.rs`)
- The first entry that makes a `kind`, in the registry's order of the types whose lists have one: a producer's recipe, a constructor's `Constructs` entry, or a Beacon's Warp In entry. Placeholder (not in the design: a kind two types make at different prices): the first type's, there being none so far. (`crates/sim/src/repair.rs`)
- Those that repair it for free first, then those that pay (Placeholder (not in the design: free and paying repairers on one object), which no faction has yet: the Agent's free Tunnel is no one else's to repair). (`crates/sim/src/sim/repairs.rs`)
- The end (design change 0329, `factions/cults/units/recruit.md > Repair`): at full HP, the current Repair of every unit
  on the object ends; when its owner's bank can't pay for the next step, that of every unit that pays for it does, those
  still on their way included (Placeholder (not in the design: whether the repairers on their way stop too): the order
  ends for all who pay). (`crates/sim/src/sim/repairs.rs`)
- A Repair given while the bank is empty is taken, and ends as soon as it needs a crystal (Placeholder (not in the design: a Repair ordered with no crystals): the gate doesn't judge the bank, which may fill on the way). (`crates/sim/src/sim/repairs.rs`)
- The ten crystals pay for 30 HP, a crystal every 3 HP; at the next crystal, which the bank can't pay, the Repairs end, the far Recruit's on its way included (Placeholder (not in the design: whether the repairers on their way stop too)), the Armory at 180 HP, the top of the last step paid, and the bank at 0. (`crates/sim/tests/repair/bank.rs`)
- A Repair given with no crystals: the gate takes it (Placeholder (not in the design: a Repair ordered with no crystals): it doesn't judge the bank, which may fill on the way), the two Recruits walk to the Armory, and their Repairs end as soon as one of them is at work, at the first crystal: nothing restored, nothing paid. (`crates/sim/tests/repair/bank.rs`)
- The Laser Turret is repaired, by the Agents (design change 0360), and regenerates nothing (Placeholder (not in the design: whether a turret, built from the ExpandMenu, regenerates as the expansions do): `factions/syndicate/units/agent.md > Repair` sets it apart from them). (`crates/sim/tests/repair/regeneration.rs`)

### Ruleset (1)

- `WIDEST_RECRUITMENT_AREA = 255`: The widest Recruitment Area, tiles a side (`RecruitmentDef::area`; the design's is 10): a bound on the tiles a Hall's claims look over (`crate::recruitment`). Placeholder (not in the design: a technical bound, the side of the largest map). (`crates/sim/src/ruleset/check.rs`)

### Spells and energy (9)

- The area (`in_area`, `AbilityDef::area`): the Shrine's a circle round the point it is cast at (a unit whose centre is
  inside is affected; on its edge too: Placeholder (not in the design)); (M5-N11) Inspire's a circle round its caster
  ("within 4 grid units of the vehicle"), on its edge too, as the Shrine's; Suppress's an arc ahead of its caster's
  facing (`crate::suppress::in_arc`). (`crates/sim/src/buffs.rs`)
- Wherever the unit is: one inside a building keeps its buff, which goes on working there. Placeholder (not in the
  design: the design names no exception), as the energy's regeneration. (`crates/sim/src/buffs.rs`)
- (M5-N11) `attrs`, the weapon `o` holds as its Augmentations make it (`augmentation::augmented`), with its Inspire's faster attack ("Recruits also attack 25% faster (their attack cycle × 0.75)"): for a unit of a type the buff speeds up (`BuffEffect::Inspire`'s `faster_attacks`, the Recruit), its attack cycle (Aim + Firing + Cooldown + Reload) times the buff's `attack_cycle`, to the nearest tick (a half up), the ticks it saves taken off its FiringDuration: 12 → 9, a Firing of 8 → 5. Placeholder (not in the design: which phases are shorter): Firing is the Recruit's longest phase, its punch, the one Improved Metabolism shortens too, and the others last a tick or two. (`crates/sim/src/buffs.rs`)
- Only its own attack, its kind's (`own`, the weapon in hand before the Augmentations): a weapon borrowed inside a building fires as its lender's, as the Augmentations leave it (`combat::occupants`). Placeholder (not in the design). (`crates/sim/src/buffs.rs`)
- Wherever the unit is: a unit inside a building (a Disciple in a Garrison) regenerates too. Placeholder (not in the design: "It regenerates naturally over time" names no exception). (`crates/sim/src/energy.rs`)
- The start: "needs at least 10 energy to start": the gate refuses the order below that (`Reject::NotEnoughEnergy`), and one that starts below it, queued behind another order, completes in its first tick, before any drain. Placeholder (the design says only "needs at least 10 energy to start"): the channel's start is the order's, and the gate judges a queued one by the energy as it is given, as an order given at once. (`crates/sim/src/orders/shroud.rs`)
- When: the clouds follow the channels as phase 5a leaves them, where every channel starts and where a new order or a dry pool ends one (`Sim::step`, `Clouds::update`), so that a cloud protects from the tick its channel starts and a cancelled one releases in the tick of the cancel; and again at the end of the tick, for the channels that ended after 5a: a unit killed in 5e, or a defeated player's units, whose orders the defeat clears (`Clouds::settle`). Placeholder (the design says "released immediately"): a cloud that ends there releases in the next tick's 5e, the first damage phase after its end; the others in their tick's. (`crates/sim/src/shroud.rs`)
- **Q0118** one of those has the energy it costs (`factions/cults/structures/shrine.md > Abilities`: "spend Shrine
  energy"), else `Reject::NotEnoughEnergy`: the first such one in id order casts ("each press casts from one Shrine",
  Q0118; the client sends a press to the one Shrine of the ActiveGroup, which is Ungroupable; (M5-N11) the Prayer-mobile
  is too, Ungroupable). Placeholder (not in the design: a command naming several casters)
  (`crates/sim/src/sim/casts.rs`)
- Placeholder (not in the design: "It regenerates naturally over time" names no exception): a Disciple inside a building, a Garrison (`factions/cults/structures/garrison.md`: it takes the Cults' infantry), regenerates as on the map, and comes out with what it gained inside. (`crates/sim/tests/energy/regeneration.rs`)

### Suppress (3)

- A unit already suppressed has it restarted by a recast: Placeholder (not in the design), as Inspire's recast does.
  (`crates/sim/src/suppress.rs`)
- The arc (`in_arc`): from the vehicle's centre along its facing, as the last tick left them, 45° to each side, bounds included, out to 5 grid units from its centre, the edge included: Placeholder (not in the design: the bounds), as a turret's arc (`combat::turret`) and the Shrine's circle (`crate::buffs`). (`crates/sim/src/suppress.rs`)
- An attack under way as it is suppressed: Placeholder (not in the design: an Aiming cancelled or paused, and a Firing that has begun): an aim is cancelled, as a new command cancels one (`systems/combat.md > Aiming`), and a shot being fired, a Cooldown and a reload under way run on to their ends ("Firing" and "Cooldown" are not interruptible, `systems/combat.md > AttackPhase`; a reload keeps counting): the hit of a Firing under way lands. (`crates/sim/src/suppress.rs`)

### Tether (1)

- Falling is instant (plan decision T91, D33's placeholder): the drone leaves the game in the tick its end comes, with a `SimEvent::DroneFell` saying why and a `SimEvent::Died`, before phase 5e, so it attacks nothing then. Placeholder (not in the design: which end comes first when two come in one tick): the order above. (`crates/sim/src/tether.rs`)

## The client (`crates/game`)

### Aircraft (2)

- **Q0001** (M5-N11) An aircraft on its takeoff run (`sc_sim::mover::Takeoff`: a Sparrow out of the Airstrip) rolls into
  the air along the runway (design change 0428's Verification: "A Sparrow finishes at the Airstrip: it appears on the
  runway's B end and rolls into the air toward C"; `factions/cults/units/sparrow.md > Placeholder stats`): drawn on the
  runway where it appears, it stays on it until `LookTuning::lift_off_su` before the run's end and rises evenly from
  there to its flight's height at the end (`object_lift`), its shadow under it all the way. Placeholder (Q0001): where
  on the run it lifts off. (`crates/game/src/object_render/flight.rs`)
- **Q0001** `SHADOW_ALPHA = 0.35`: A shadow's darkness: black at this alpha. Placeholder (Q0001). (`crates/game/src/object_render/flight.rs`)

### Combat (6)

- **Q0001** `srgb(0.72, 0.45, 1.0)`: (M5-N4a) An energy bar's fill: Placeholder (not in the design: Q0001's art direction), a violet, apart from the HP bar's green, yellow and red and the shield bar's blue. (`crates/game/src/combat_effects/draw.rs`)
- **Q0001** Each lock has its own, several on one target drawn over each other. Placeholder (not in the design: who sees a lock, and its look; Q0001): only the unit's owner, whose order the lock is. (`crates/game/src/combat_effects/locks.rs`)
- `ARC = 0.25`: How high the arc of a projectile rises halfway, as a share of its path's length. Placeholder (not in the design): a lob, so that a grenade reads as thrown. (`crates/game/src/combat_effects/projectiles.rs`)
- **Q0090, Q0001** A tracer's glow and a projectile's body are in the colour of their shooter's owner, even one the
  viewer doesn't see (`core/vision.md > Attacks from outside vision`, design change 0357, answering Q0090 as built).
  Placeholder (Q0001): the look. (`crates/game/src/combat_effects.rs`)
- (M5-N4a) An object with an energy pool has its energy bar with its HP bar: Placeholder (not in the design, which says nothing of energy's display: the plan's "an energy bar under the HP bar"), so shown when the HP bar is, energy short of its maximum not counting as damage. (`crates/game/src/combat_effects.rs`)
- (M5-V4) A crush is a death, marked as any other (Placeholder (not in the design: no look of its own)). (`crates/game/src/combat_effects.rs`)

### Commands and panels (5)

- So is a Disciple's Shroud, an order (`sc_sim::OrderKind::Shroud`), which Shift queues behind the Disciple's others: Placeholder (not in the design: Shift's meaning for a spell), as for any unit order (`systems/controls/commands.md > Unit Command`). (`crates/game/src/command_ui/interface/commands/flow.rs`)
- A Shrine's cast is no order but a command of a structure, which has no order queue (plan decision T76): a Shift-click casts it like a plain click and ends the targeting, as a rally point's (Placeholder (not in the design: Shift's meaning for a cast)). (`crates/game/src/command_ui/interface/commands/flow.rs`)
- `pool: [u32; 4]`: The free units of each kind in the active pool building (`Sim::pool_counts`, by `RecruitKind as usize`): those no order reserves (slice M5-F2); (M5-N3) the staff of each kind in the ActiveGroup's Temples, which each let one out (`sc_sim::HoldCommand::ReleaseOne`; Placeholder (not in the design: several Temples' counts are their sum)); none while the ActiveGroup is neither. (`crates/game/src/command_ui/interface/conditions.rs`)
- (M5-N5) A Shrine's cast (`factions/cults/structures/shrine.md > Placeholder stats`), over a point the player sees now,
  while Q or W awaits it: Placeholder (not in the design's Types: plan §N5's "the AwaitingTarget cursor, with a 4 GU
  ring"), a look of its own (`crate::command_ui::cursor`), with the ability's circle on the ground around the point
  (`crate::command_ui::indicators::cast`). (`crates/game/src/command_ui/resolution/pointer.rs`)
- A click over a unit casts on the ground under it: Placeholder (not in the design: "a point" read as the ground under the cursor, whatever stands there). (`crates/game/src/command_ui/resolution.rs`)

### Construction and placement (7)

- their own Halls not completed yet, "under construction and placed ghosts", in their order of placement (design change 0351): the sites in the order they started, before the ghosts in the order they were placed (`sc_sim::PendingBuild::group`). Placeholder (not in the design: the sim keeps no time of placement for a site, so the sites, already started, rank before every ghost still pending). Without Shift, the click replaces the orders of the Recruits placing, whose ghosts then don't count, as in their placement check (`sc_sim::Sim::group_build_check`). (`crates/game/src/placement/recruitment_areas.rs`)
- **Q0001** The look, Placeholder (Q0001) until the art, its colours and z in one place (below), consistent with the Tunnel Area display's: the tiles tinted on the terrain's surface, by what the preview finds on them, within the area's outline; a selected Hall's claimed tiles in a selected Tunnel's violet, outlined; not on the tiles the player hasn't explored, which stay black (`core/vision.md > Unexplored`), nor off the map. (`crates/game/src/placement/recruitment_areas.rs`)
- **Q0001** `srgba(0.25, 0.95, 0.35, 0.26)`: The tints of the previewed area's tiles (Placeholder (Q0001)): those the Hall would claim green, as a valid ghost area; those an own completed Hall has in a selected Tunnel's violet (`OWN_FILL`), brighter; those an own Hall not completed yet has in the lingering ghosts' blue (`super::lingering`); those another player's Hall has red, as a Tunnel ring's blocked cells (`BLOCKED_FILL`: "shown as unclaimable"); the non-Recruitable ones dark. (`crates/game/src/placement/recruitment_areas.rs`)
- `LABEL_Z = -1.0`: The Effectiveness label (Placeholder (not in the design: where and how the Effectiveness shows)): its z over the overlays' band base (the ghost's letters', `super::ghost`), its text height in space units, its colour, and how far north of the footprint its centre stands, in tiles (or south of it, at the map's north edge: `label_ground`). (`crates/game/src/placement/recruitment_areas.rs`)
- The Effectiveness label's text. Placeholder (not in the design: it asks for "its Effectiveness in %", not the wording; the InfoPanel's, `activity::recruitment`, without the tiles). (`crates/game/src/placement/recruitment_areas.rs`)
- The Halls the player of `sight` knows of, as the preview of their Hall placed counts them, in the order they claim (module docs): their own completed ones; the other players' completed ones they see or remember; then their own sites, and their pending Builds of a Hall but those the Recruits `replaced` alone hold (`Sim::pending_without`). Placeholder (not in the design: what the player knows doesn't say when another player's Hall was completed): another player's Hall ranks as completed at the start, the tie rule then splitting its tiles with an own Hall's by distance (as two starting Halls really do); which of the two has them only shows whose they are, not how many the Hall placed would get. (`crates/game/src/placement/recruitment_areas.rs`)
- The point of the ground under the Effectiveness label of a Hall's ghost on `footprint` (space units): north of the footprint, between it and the area's edge; south of it, as far, where that point would be off the map, which the view never shows (the camera stays over the map, `crate::camera`): a Hall flush against the north edge or a tile from it, which design change 0387 lets be placed (slice M5-S4). Placeholder (not in the design: where the Effectiveness shows), as `LABEL_NORTH_GU`. (`crates/game/src/placement/recruitment_areas.rs`)

### Drawing (3)

- a portal's energy doorway (`ExitRule::Centre`): portals "don't use exit sides" (`core/entities.md > Exit Doorway`), their units leaving the centre through an open side (`factions/colonists/structures/README.md > Portal Exits (energy doorway)`): out, at the middle of each open side. Placeholder (not in the design: where a portal's arrows stand, its doorway being at the centre) (`crates/game/src/door_arrows.rs`)
- the Airstrip's runway (`ExitRule::Runway`, slice M5-N7; `factions/cults/structures/airstrip.md > Placeholder stats`):
  in at B, its entrance, out at C, the end its aircraft take off toward, which is also the doorway its Recruits leave
  by, on the ground (`exit_rule`: the holder's exit). Placeholder (not in the design: an aircraft takes off along the
  whole runway, not through a doorway; the arrow out at C reads its way off the runway, as the portals' arrows read
  their open sides) (`crates/game/src/door_arrows.rs`)
- **Q0001** Drawn alike at both ends, so that it needs only the footprint as placed: which end is B and which C, the door arrows show (`crate::door_arrows`). Placeholder (not in the design: the runway's look, until the art direction, Q0001). (`crates/game/src/object_render/runway.rs`)

### Feedback (8)

- `flash_ticks = 8`: How long the flash of a given order lasts, ticks (`crate::command_ui::indicators`). Placeholder (not in the design): half a second. (`crates/game/src/tuning/feedback.rs`)
- `feedback_ticks = 32`: How long a refused command's message shows, ticks (2 s; `crate::command_ui::feedback`). Placeholder (not in the design): the design says "short". (`crates/game/src/tuning/feedback.rs`)
- **Q0001** `tracer_ticks = 5`: How long a tracer shows, ticks (`crate::combat_effects`). Placeholder (not in the design) until the art direction (Q0001). (`crates/game/src/tuning/feedback.rs`)
- **Q0001** `death_marker_ticks = 40`: How long a death marker shows, ticks (`crate::combat_effects`). Placeholder (not in the design) until the art direction (Q0001). (`crates/game/src/tuning/feedback.rs`)
- **Q0001** `blast_ticks = 12`: How long a blast's ring shows, ticks (`crate::combat_effects::blasts`, slice M4-O). Placeholder (not in the design) until the art direction (Q0001). (`crates/game/src/tuning/feedback.rs`)
- `notice_ticks = 80`: How long a HUD notice shows, ticks (5 s; `crate::hud::notices`). Placeholder (not in the design). (`crates/game/src/tuning/feedback.rs`)
- **Q0001** `cast_ticks = 16`: (M5-N11) How long a cast shows, ticks: a second (`crate::combat_effects::casts`). Placeholder (not in the design) until the art direction (Q0001). (`crates/game/src/tuning/feedback.rs`)
- `refusal_ticks = 96`: (M5-X2) How long a data directory's refusal shows in the feedback line, ticks (6 s; `crate::data`, `crate::command_ui::feedback`). Placeholder (not in the design): long enough to read a file's path and a member's. (`crates/game/src/tuning/feedback.rs`)

### Input (7)

- `drag_threshold_px = 4.0`: A press that moves further than this from where it went down (logical pixels) is a drag, which makes `InputAction::Select` a box instead of a click (`crate::input`). Placeholder (not in the design): a few pixels, like desktop drags. (`crates/game/src/tuning/input.rs`)
- `double_click_seconds = 0.4`: Two clicks of the same action within this many seconds (from press to press) are a double-click (`systems/controls/selection.md > MapClickSelection`). Placeholder (not in the design): the design gives no time. (`crates/game/src/tuning/input.rs`)
- `double_click_distance_px = 6.0`: ... and when the second is at most this far from the first (logical pixels). Placeholder (not in the design). (`crates/game/src/tuning/input.rs`)
- `double_tap_seconds = 0.4`: Two presses of the same chord within this many seconds are a double tap (`systems/controls/selection.md > ControlGroups > Default keys`: "press the same number twice quickly"). Placeholder (not in the design): the design gives no time; a double-click's. (`crates/game/src/tuning/input.rs`)
- `pick_slop_su = 4.0`: A click this close to an object's drawn box (space units) still picks it (`crate::selection`). Placeholder (not in the design): a few pixels, so small units stay easy to click. (`crates/game/src/tuning/input.rs`)
- `marker_grab_radius_gu = 0.5`: How close (in tiles) a click must be to a camera start marker in the map editor to grab it. Placeholder (not in the design): half a tile. (`crates/game/src/tuning/input.rs`)
- `pixels_per_line = 40.0`: Wheels that report pixels instead of lines: this many pixels count as one line (`crate::input`). Placeholder (not in the design). (`crates/game/src/tuning/input.rs`)

### Look (8)

- **Q0001** `cloud_alpha = 100`: The Shroud's haze, its opacity out of 255 (`crate::shroud_view`): under half opaque, so that the units under it show. Placeholder (Q0001). (`crates/game/src/tuning/look.rs`)
- **Q0001** `cloud_flash_alpha = 170.0`: A release's flash over a cloud, its opacity out of 255 as it starts, under which the units still show (`crate::shroud_view`). Placeholder (Q0001). (`crates/game/src/tuning/look.rs`)
- **Q0001** `release_ticks = 6`: How long a release flashes, fading, ticks (`crate::shroud_view`). Placeholder (Q0001). (`crates/game/src/tuning/look.rs`)
- **Q0001** `bar_height = 4.0`: The height of a bar over a unit or a building (HP, Shields, energy), su (`crate::combat_effects`). Placeholder (Q0001). (`crates/game/src/tuning/look.rs`)
- **Q0001** `bar_gap = 9.0`: How far over the corners of a unit's silhouette (clear of a selection ring, which lies 7 su outside them: `crate::selection::markers`), or over a tile-based object's footprint, its HP bar lies, su (`crate::combat_effects`). Placeholder (Q0001). (`crates/game/src/tuning/look.rs`)
- **Q0001** `bar_min_width = 24.0`: The narrowest bar, su (`crate::combat_effects`). Placeholder (Q0001). (`crates/game/src/tuning/look.rs`)
- **Q0001** `flight_lift_levels = 3.0`: How high an air unit's body is drawn above the ground under it, in terrain levels: its shadow's offset down the screen (`crate::coords::lift`: 16 su a level, so 48 su, more than a Sparrow's own height; `crate::object_render::flight`). Placeholder (Q0001). (`crates/game/src/tuning/look.rs`)
- **Q0001** `lift_off_su = 128.0`: (M5-N11) How far before its run's end an aircraft on its takeoff run leaves the runway, su: 2 grid units, about half the Airstrip's runway (4 grid units long), so that a Sparrow rolls along its first half and rises along the rest (`crate::object_render::flight`). Placeholder (Q0001). (`crates/game/src/tuning/look.rs`)

### Spells and energy (2)

- **Q0001** Every player who sees the unit sees them, as its bars: Placeholder (not in the design: who sees a buff, and its look; Q0001). (`crates/game/src/combat_effects/buffs.rs`)
- **Q0001** A Shrine's cast at a point shows nothing of its own, as before. Placeholder (not in the design: the casts' look; Q0001). (`crates/game/src/combat_effects/casts.rs`)

### The HUD (4)

- (M5-N2) Another's occupants, the Garrison's (plan §N2: "the occupants in the InfoPanel"), each kind it takes in that is inside, in the order it lists them (`sc_sim::defs::HoldsDef::accepts`), with how many: Placeholder (not in the design: the Garrison has no InstanceState). (`crates/game/src/hud/info_panel/activity.rs`)
- (M5-N3) A tech building's staff (`holding::staffed`, the Temple's), those inside that aren't on their way out
  (`Sim::staff`), of its capacity, in place of everyone inside, and of each kind, as its A/S/D/F count them: Placeholder
  (not in the design: the Temple has no InstanceState). (`crates/game/src/hud/info_panel/activity.rs`)
- An object that has Shields (the Colonists', `systems/combat.md > Shields > Display`, slice M3-B, design change 0148)
  shows them on the line after its HP, "Shields a / b"; (slice M5-N4a) one that has an energy pool (a Disciple,
  `factions/cults/units/disciple.md > Energy`) its energy on the line after those, "Energy a / b", rounded down, so that
  a spell's threshold is met when the line says it is. Placeholder (not in the design: shown as the Shields are, to
  every player who sees the object). (`crates/game/src/hud/info_panel.rs`)
- What pings (`take_alerts`): a `SimEvent::Hit` of the frame on an object of the player the minimap shows, as that player perceives the frame's events (`crate::viewer_events`: the owner always perceives a hit on their own object). Placeholder (not in the design: it says "takes damage" alone): whoever's the attack, an ally's or the player's own included; and placeholder (likewise): a hit that only takes Shields counts too. (`crates/game/src/hud/minimap/alerts.rs`)

### The camera (5)

- **Q0002** `pan_speed_gu_per_second = 24.0`: How fast the arrow keys and the screen edge pan the view, GridUnits per second (`crate::camera`). Placeholder (not in the design) until Q0002 settles the pan inputs and speed. (`crates/game/src/tuning/camera.rs`)
- `min_zoom = 0.5`: The map editor's closest zoom: half the game's view (`crate::editor::view`). Placeholder (not in the design). (`crates/game/src/tuning/camera.rs`)
- `fit_margin = 1.04`: Room around the map when the editor's view is zoomed to fit it: 4% (`crate::editor::view`). Placeholder (not in the design). (`crates/game/src/tuning/camera.rs`)
- `max_zoom_past_fit = 1.5`: How much further out than "fit" the editor's view may zoom: half as far again (`crate::editor::view`). Placeholder (not in the design). (`crates/game/src/tuning/camera.rs`)
- `zoom_per_line = 0.85`: The editor's zoom per wheel line: one line up shows this fraction of the map shown before (`crate::editor`). Placeholder (not in the design). (`crates/game/src/tuning/camera.rs`)

### The map editor (6)

- `UNDO_LIMIT = 200`: The most undo steps kept; older ones are forgotten. Placeholder (not in the design): the design sets no limit. (`crates/game/src/editor/doc.rs`)
- `NEW_MAP_NAME = "untitled"`: The name of a new map. Placeholder (not in the design). (`crates/game/src/editor/files.rs`)
- `NEW_MAP_SIZE = (64, 48)`: Size of the map the editor starts with when it has no file: the creation dialog's default (`MapSettings::default`). Placeholder (not in the design): `core/map_editor.md > Map Creation` leaves the size to the map maker. (`crates/game/src/editor/files.rs`)
- `MAX_PRESET_NAME_CHARS = 24`: The longest preset name. Placeholder (not in the design): the design sets no limit. (`crates/game/src/editor/presets.rs`)
- `BRUSH_SIZES = [1, 3, 5, 9]`: Brush sizes: the side of the square brush, in tiles. Placeholder (not in the design): odd sides, so that the brush centres on the tile under the cursor (`terrain::brush_tiles`). (`crates/game/src/editor/tools.rs`)
- `MAX_NAME_CHARS = 40`: Longest map name a field accepts. Placeholder (not in the design): the design sets no limit. (`crates/game/src/editor/ui/fields.rs`)

### What a player sees (1)

- A shot's or a projectile's path from `from` to `to` (ground points), drawn to every viewer only over their Visible
  tiles, its shooter's owner included (`core/vision.md > Attacks from outside vision`, design change 0293). Placeholder
  (not in the design: it says nothing of hidden targets): one at an object hidden from the viewer shows over their
  Visible tiles all the same, up to where the object is (the design's "at whatever").
  (`crates/game/src/viewer_events.rs`)

## The computer players (`crates/ai`)

### Army (12)

- **Q0147** `STAGING_DISTANCE_GU = 12.0`: Placeholder (Q0147 point 2: "pulls its army home when its base is attacked"; the brief's "a staging point between its base and the map's center"): how far the army gathers from its start toward the map's centre, grid units, and at most halfway there (`STAGING_SHARE`). (`crates/ai/src/tuning.rs`)
- **Q0147** `STAGING_SHARE = 0.5`: Placeholder (Q0147 point 2): at most this share of the way from the start to the map's centre. (`crates/ai/src/tuning.rs`)
- `STAGING_RADIUS_GU = 6.0`: Placeholder (not in the design: how far a unit may stand from the staging point and still wait there), grid units. (`crates/ai/src/tuning.rs`)
- `STAGING_CLEAR_GU = 4.0`: Placeholder (not in the design: no building of the computer player's own goes this near the staging point, which its units fill), grid units. (`crates/ai/src/tuning.rs`)
- **Q0147** `FIRST_WAVE_SIZE = 8`: Placeholder (Q0147 point 2: "attacks in waves of about 8 units"): the units waiting at staging that make the first wave. (`crates/ai/src/tuning.rs`)
- **Q0147** `WAVE_SIZE = 32`: Placeholder (Q0147 point 2: "then reinforces"): the units waiting at staging that make each later wave. (`crates/ai/src/tuning.rs`)
- `WAVE_PATIENCE_TICKS = 1920`: Placeholder (not in the design: once units have waited at staging this long, they go as a wave however few they are, as once the fields run dry the wave fills slowly or never), ticks (2 minutes; two Barracks fill a wave of 32 in 80 seconds). (`crates/ai/src/tuning.rs`)
- `SEARCH_RADIUS_GU = 20.0`: Placeholder (not in the design: a wave with nothing known to attack searches the patches this near an enemy's start, where its last buildings may stand unseen), grid units. (`crates/ai/src/tuning.rs`)
- `SEARCH_STEP_GU = 8.0`: Placeholder (not in the design: once those patches are searched, a wave searches the ground around the start, on a square grid of points this far apart, within `SEARCH_RADIUS_GU` of it; slice A2a, for the buildings a Cults player spreads over its Recruitable land, and since slice A2d in every game, for a Colonists' last Beacons and a Syndicate's last Tunnels: scoped to games with a Cults player, the Colonists' standard against standard on `maps/playtest.json` ended in no defeat, the loser's last two Beacons never found), grid units. (`crates/ai/src/tuning.rs`)
- **Q0147** `DEFENSE_TICKS = 160`: Placeholder (Q0147 point 2: "pulls its army home when its base is attacked"): how long the defense lasts after the last damage to one of its buildings, ticks (10 seconds). (`crates/ai/src/tuning.rs`)
- `DEFENSE_MOVE_GU = 4.0`: Placeholder (not in the design: a defense moves to the newly attacked building when it is this far from the last one), grid units. (`crates/ai/src/tuning.rs`)
- `GATHER_RETRY_TICKS = 64`: Placeholder (not in the design: a unit at home that stands idle away from the staging point is sent back to it, at most this often), ticks (4 seconds). (`crates/ai/src/tuning.rs`)

### Build (4)

- `MARGIN = 1`: Placeholder (not in the design: a free ring around each building keeps lanes open for the units), tiles. (`crates/ai/src/tuning.rs`)
- `SPOT_CHECKS = 400`: Placeholder (not in the design: the most placement checks one search for a spot makes, so that a full base costs little). (`crates/ai/src/tuning.rs`)
- `SPOT_RETRY_TICKS = 16`: Placeholder (not in the design: after a search finds no spot, the next waits this long), ticks (1 second). (`crates/ai/src/tuning.rs`)
- `PRODUCER_SHARE = 0.5`: Placeholder (not in the design: a production building stands this share of the way from its constructor toward the staging point, so that its units leave toward it). (`crates/ai/src/tuning.rs`)

### Colonists (12)

- `FIELD_RADIUS_GU = 8.0`: Placeholder (not in the design: the field it saturates is the patches this near its Egress Node, where its Drones deliver), grid units: a Skirmish Default start's 8 patches lie within 6 of it. (`crates/ai/src/tuning.rs`)
- **Q0147** `DRONES_PER_PATCH = 3`: Placeholder (Q0147 point 2: "workers up to what its field seats";
  `factions/colonists/units/drone.md > Patch Occupancy`: 8 patches 2 grid units from the Egress Node saturate at 3
  Drones per patch): the gathering Drones it keeps for each patch of its field with crystals left.
  (`crates/ai/src/tuning.rs`)
- **Q0147** `DRONE_QUEUE = 1`: Placeholder (Q0147 point 2: "training its basic units without pause"; `factions/gdo/economy.md > Economy Targets (GDO vs Colonists)`: "one Robo Portal producing Drones nonstop"): the Drones each Robo Portal keeps queued while its field wants more or a Beacon is wanted. (`crates/ai/src/tuning.rs`)
- **Q0147** `WARP_INS`: Placeholder (Q0147 point 2: "one or two production buildings"; point 3: the scripted lines' "a Bio Portal warps in on the first Beacon", the golden game `colonists_opening`'s): the buildings it warps in, each once it has this many gathering Drones, in their order of priority for the bank. (`crates/ai/src/tuning.rs`)
- **Q0147** `TRAIN_QUEUE = 2`: Placeholder (Q0147 point 2: "training its basic units without pause"): the Sabre Legionnaires each Bio Portal keeps queued, while Beacon Capacity has room for them. (`crates/ai/src/tuning.rs`)
- **Q0147** `RIFLE_EVERY = 2`: Placeholder (Q0147 point 2: "its basic units", the Sabre Legionnaire and the Rifle Legionnaire it converts into, `factions/colonists/units/weapon_conversion.md`): one Legionnaire in this many is a Rifle. (`crates/ai/src/tuning.rs`)
- `BEACON_LEAD = 2`: Placeholder (not in the design: Beacon Capacity kept ahead of the army,
  `factions/colonists/units/drone.md > BeaconCapacityCost`): a Drone deploys once the room under Beacon Capacity, the
  Beacons on their way counted, falls short of what the queued units take plus this many of each portal's next units:
  two, a portal's next 20 seconds (slice A2d). (`crates/ai/src/tuning.rs`)
- `SITE_REACH = 16`: Placeholder (not in the design: where Beacons go): how far from the Robo Portal the Beacon sites reach, each way, tiles. (`crates/ai/src/tuning.rs`)
- `SITE_CHECKS = 24`: Placeholder (not in the design: the most deploy checks one search for a Beacon site makes, so that a full base costs little). (`crates/ai/src/tuning.rs`)
- `DEPLOY_PATIENCE_TICKS = 320`: Placeholder (not in the design: a Drone sent to deploy that hasn't begun its deployment this long after its order is stopped, its Deploy failed), ticks (20 seconds: a walk across the Beacon sites' reach takes 10). (`crates/ai/src/tuning.rs`)
- `FAILED_DEPLOY_TICKS = 960`: Placeholder (not in the design: a Drone whose Deploy failed, and that Deploy's site, are left out of the next Deploys this long), ticks (1 minute). (`crates/ai/src/tuning.rs`)
- **Q0147** `RUSH_WAVE = 6`: Placeholder (Q0147 point 2's rush: "a small early army and an early first attack"; slice A2d): the Legionnaires of the rush's first wave, Sabres its Bio Portal trains before the Robo Portal's Drones (half of them convert into Rifles, `RIFLE_EVERY`), which leave as soon as they wait at staging (`FactionAi::waves`). (`crates/ai/src/tuning.rs`)

### Cults (20)

- `FIELD_RADIUS_GU = 10.0`: Placeholder (not in the design: the field is the patches the start sees as its own): its starting field is the Space Crystals patches whose centres lie this near its start location, grid units. (`crates/ai/src/tuning.rs`)
- `SEATS_AT_CORNER = 1`: Placeholder (not in the design: a patch at a Storage's corner, a tile from it, has no face across from it): the Recruits it seats for that Storage, as `sc_sim::testing::cults::skirmish`'s seats give such a patch one. (`crates/ai/src/tuning.rs`)
- `STORAGE_SEATS = 3`: Placeholder (not in the design: a Storage worth its 100 Space Crystals): the fewest seats a new Storage must add. (`crates/ai/src/tuning.rs`)
- `FIELD_ZONE = 4`: Placeholder (not in the design: no building but a Storage goes this near the field, so that the Storages' sites and the Recruits' ways stay free), tiles from a patch of the field: a 1-tile gap and a Storage's 3 tiles. (`crates/ai/src/tuning.rs`)
- **Q0147** `HALLS = 8`: Placeholder (Q0147 point 2: "one or two production buildings", for the Cults the Recruitment
  Halls whose Recruits become the army; `factions/cults/overview.md > TheCults`): the most Halls it keeps, the starting
  one included. (`crates/ai/src/tuning.rs`)
- `HALL_EFFECTIVENESS = 90`: Placeholder (not in the design; slice M5-S4: "A Hall at the map's edge recruits less"): a new Hall goes only where it would claim at least this share of its area, percent, as far as the player knows the Halls there. (`crates/ai/src/tuning.rs`)
- `SEARCH_RADIUS_GU`: Placeholder (not in the design: a Hall's site is sought this near the start, grid units): the ground the army's waves search around an enemy's start (`super::army::SEARCH_RADIUS_GU`), so that a game against it ends. (`crates/ai/src/tuning.rs`)
- **Q0147** `GUNWORKS_AFTER_HALLS = 2`: Placeholder (Q0147 point 3: the build order; the brief: "Gunners from a Gunworks, if they fit simply"): the complete Halls it owns before it builds a Gunworks. (`crates/ai/src/tuning.rs`)
- `GUNNER_EVERY = 1`: Placeholder (not in the design): once a Gunworks stands, one in this many units the Armory trains is a Gunner, the rest Militants. 1, all Gunners: its Recruits' Unit Control bounds the Cults' army while Space Crystals pile up, and a Gunner does more with its Recruit (`factions/cults/units/gunner.md > AttackAttributes`: "Damage: 16") than a Militant (`factions/cults/units/militant.md > AttackAttributes`: "Damage: 4"). (`crates/ai/src/tuning.rs`)
- `STORAGE_BUILDERS = 2`: Placeholder (not in the design: who builds, `factions/cults/economy.md > BaseConstructionTime
  Scaling`): the Recruits that build a Storage. (`crates/ai/src/tuning.rs`)
- `ARMORY_BUILDERS = 3`: Placeholder (not in the design; `sc_sim::testing::cults`' lines build their Armory and Halls with 3): the Recruits that build the Armory and the Gunworks. (`crates/ai/src/tuning.rs`)
- `HALL_BUILDERS = 4`: Placeholder (not in the design): the Recruits that build a Recruitment Hall, a fourth of its 90 seconds each. (`crates/ai/src/tuning.rs`)
- `SITE_RETRY_TICKS = 160`: Placeholder (not in the design: after a search finds no site for a building, the next waits this long), ticks (10 seconds): a field whose Storages all stand stays so until one is lost. (`crates/ai/src/tuning.rs`)
- `BUILD_PATIENCE_TICKS = 640`: Placeholder (not in the design: a Build whose site hasn't started this long after it was ordered is given up, its builders sent back to work, so that nothing waits for good, M3-G3), ticks (40 seconds). (`crates/ai/src/tuning.rs`)
- `BANK_HIGH = 600`: Placeholder (not in the design; the A2d brief: "Stop growing the gathering crew once income outruns what the army can spend"): once the bank holds more than this, Space Crystals, the crew stops growing and Recruits leave the field for the Armory (`PULL_TICKS`), until it holds less than `BANK_LOW`. (`crates/ai/src/tuning.rs`)
- `BANK_LOW = 300`: Placeholder (not in the design): see `BANK_HIGH`, Space Crystals. (`crates/ai/src/tuning.rs`)
- `PULL_TICKS = 16`: Placeholder (not in the design: while the bank outruns the army, `BANK_HIGH`), ticks (1 second): a seated Recruit leaves the field for the Armory at most this often, which trains one every 2 seconds (`factions/cults/structures/armory.md > Training`: "TrainingTime: 32 frames"). (`crates/ai/src/tuning.rs`)
- `MIN_CREW = 8`: Placeholder (not in the design): the fewest Recruits left mining while the bank outruns the army (`BANK_HIGH`). (`crates/ai/src/tuning.rs`)
- **Q0147** `RUSH_CREW = 6`: Placeholder (Q0147 point 2's rush: "a small early army and an early first attack"; the A2d brief: "every Recruit beyond a minimal gathering crew becomes a Militant"): the Recruits that mine while a rush plays its opening, the Starting Conditions' six (`factions/cults/economy.md > Starting Conditions`). (`crates/ai/src/tuning.rs`)
- **Q0147** `RUSH_WAVE = 6`: Placeholder (Q0147 point 2's rush; slice A2d): the Militants of the rush's first wave, which its Armory trains before any other building goes up, and which leave as soon as they wait at staging (`FactionAi::waves`). (`crates/ai/src/tuning.rs`)

### GDO (6)

- **Q0147** `OPENING`: Placeholder (Q0147 point 3: "the GDO's 'Plate, Generator, Generator, Barracks'", `factions/gdo/economy.md > Starting Conditions > Opening Economy Baseline`: "Fastest clean Barracks (Plate, Generator, Generator, Barracks)"): the Deployment Center's opening, while the Extraction Facility builds its plates. (`crates/ai/src/tuning.rs`)
- **Q0147** `BARRACKS = 2`: Placeholder (Q0147 point 2: "one or two production buildings"): the Barracks it keeps. (`crates/ai/src/tuning.rs`)
- **Q0147** `SECOND_BARRACKS_PLATES = 6`: Placeholder (Q0147 point 2; the brief: "a second Barracks once its income allows"): the plates it owns before the second Barracks, or every patch of its field plated if it has fewer. (`crates/ai/src/tuning.rs`)
- **Q0147** `TRAIN_QUEUE = 2`: Placeholder (Q0147 point 2: "training its basic units without pause"): the Peacekeepers each Barracks keeps queued. (`crates/ai/src/tuning.rs`)
- **Q0147** `RUSH_OPENING`: Placeholder (Q0147 point 2's rush: "a small early army and an early first attack"; point 3: the build order; slice A2d): the rush's opening, a Barracks before the second Generator. (`crates/ai/src/tuning.rs`)
- **Q0147** `RUSH_WAVE = 6`: Placeholder (Q0147 point 2's rush: "a small early army and an early first attack"; slice A2d): the Peacekeepers of the rush's first wave, which its Barracks trains before the plates and the Generators, and which leave as soon as they wait at staging (`FactionAi::waves`). (`crates/ai/src/tuning.rs`)

### Profile (1)

- **Q0147** How a computer player plays (`core/game_rules.md > Computer players (playtest tool)`). Placeholder (Q0147
  point 2): the profiles and what each does. (`crates/ai/src/profile.rs`)

### Syndicate (17)

- Each crystal hatch, the new one's and those of the Tunnels on a field, would take in the crystals left in the patches within `FIELD_REACH_GU` that are nearer it than any other: the spots that leave the poorest hatch the most first (a hatch that takes a whole field from another adds no income), then those nearest their patch, turned any of the four ways, with the square in front of the hatch open (Traversible, and no patch nor structure on it: an Agent unloads standing there, "within 8 su of the crystal hatch"), the first the build check takes. Placeholder (not in the design: the design has no computer players' bases). (`crates/ai/src/factions/syndicate/tunnels.rs`)
- Else, for Tunnel Space (`site`): the nearest spot the build check takes (`core/entities.md > Placement Validation >
  Worker-Built Structures`) to the point `PRODUCER_SHARE` of the way from the player's first Tunnel toward the staging
  point, unturned. Placeholder (not in the design): the anchor, the order, and the search's budget, `SITE_CHECKS` build
  checks within `SITE_REACH_GU`. (`crates/ai/src/factions/syndicate/tunnels.rs`)
- **Q0147** `AGENTS_PER_HATCH = 3`: Placeholder (Q0147 point 2: "workers up to what its field seats"; design change 0294: "3 Agents saturate out to about 3 GU", the distance from a starting Tunnel's crystal hatch to its nearest patches on every Skirmish Default map): the Agents that gather Space Crystals for each Tunnel on a field (`FIELD_REACH_GU`). (`crates/ai/src/tuning.rs`)
- `FIELD_REACH_GU = 8.0`: Placeholder (not in the design: a Tunnel is on a field while a patch it knows, with crystals left, lies this near its crystal hatch, centre to centre), grid units. (`crates/ai/src/tuning.rs`)
- `RUNNERS = 1`: Placeholder (not in the design: the Agents that gather Supplies at a Supply Delivery Station and build the Tunnels, `factions/syndicate/overview.md > SyndicateResources > Supplies`: "Spent on Tunnel construction"), for each Tunnel on a field (slice A2d), so that Tunnel Space grows with the income. (`crates/ai/src/tuning.rs`)
- `TUNNELS = 6`: Placeholder (not in the design: the Tunnels it owns at most; `factions/syndicate/overview.md > TheSyndicate`: "building more Tunnels/upgrades grows" Tunnel Space, its army cap). (`crates/ai/src/tuning.rs`)
- **Q0147** `EXPANSIONS`: Placeholder (Q0147 point 3: the Syndicate's line, `testing::syndicate::skirmish`: a Hideout's
  Guards behind "an Optics Lab"): the expansions it keeps, one of each, in order
  (`factions/syndicate/structures/hideout.md > Produces`). (`crates/ai/src/tuning.rs`)
- **Q0147** `TRAIN_QUEUE = 2`: Placeholder (Q0147 point 2: "training its basic units without pause"): the units each Hideout keeps queued. (`crates/ai/src/tuning.rs`)
- **Q0147** `WAVE_SIZE = 20`: Placeholder (Q0147 point 2: "attacks in waves of about 8 units"): the Guards waiting at staging that make each of its waves, the first too (`FactionAi::waves`). (`crates/ai/src/tuning.rs`)
- `WAVE_PATIENCE_TICKS = 3840`: Placeholder (not in the design: as `crate::tuning::army::WAVE_PATIENCE_TICKS`, once Guards have waited at staging this long, they go as a wave however few they are), ticks (4 minutes; at a crystal hatch's 12.5 Space Crystals a second, design change 0294, a wave of 20 Guards takes about 3 and a half). (`crates/ai/src/tuning.rs`)
- **Q0147** `RUSH_WAVE = 6`: Placeholder (Q0147 point 2's rush: "a small early army and an early first attack"; slice A2d): the Guards of the rush's first wave, which it trains before it wants a runner or builds a second Tunnel, and which leave as soon as they wait at staging (`FactionAi::waves`). (`crates/ai/src/tuning.rs`)
- `JOB_RETRY_TICKS = 32`: Placeholder (not in the design: an Agent standing idle is given a job again at most this often), ticks (2 seconds). (`crates/ai/src/tuning.rs`)
- `SITE_REACH_GU = 16.0`: Placeholder (not in the design: a new Tunnel's site lies within this distance of where it is wanted), grid units. (`crates/ai/src/tuning.rs`)
- `INCOME_MARGIN_GU = 1.0`: Placeholder (not in the design; slice A2d: a new Tunnel adds crystal income at patches its crystal hatch is nearer than every other hatch of the player's by this much at least, centre to centre, so that the Agents mining them, standing at their edge, deliver there), grid units. (`crates/ai/src/tuning.rs`)
- `INCOME_REACH_GU = 4.5`: Placeholder (not in the design; slice A2d: the patches a new Tunnel adds income at lie within this distance of its crystal hatch, centre to centre; design change 0294: "3 Agents saturate out to about 3 GU", from the patch's edge), grid units. (`crates/ai/src/tuning.rs`)
- `SITE_CHECKS = 400`: Placeholder (not in the design: the most build checks one search for a Tunnel's site makes, so that it costs little). (`crates/ai/src/tuning.rs`)
- `SITE_RETRY_TICKS = 160`: Placeholder (not in the design: after a search for a Tunnel's site finds none, the next waits this long), ticks (10 seconds). (`crates/ai/src/tuning.rs`)

<!-- generated: placeholders, end -->
