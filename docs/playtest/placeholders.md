# Placeholders

Every number and rule the code marks as a placeholder, for a playtest ([the playtest notes](README.md)): what the
design doesn't give yet, so the implementation chose it. A mark says `Placeholder (` and why: `not in the design`,
or the question that asks for it. When something in a game
looks or feels arbitrary, look here first; a finding about one of these is a finding about the placeholder, and
worth reporting with its name.

From the count on, this page is generated from the code's comments: each entry is the mark's sentence (with the one
before it when the mark opens its sentence), the constant or field it documents with its value, the questions it
names, and its file. Entries are under their faction where the file's path names it or one of its types, else under
their crate and system; the computer players' are under their own heading, by layer and faction.

Nothing checks that this list is current, as the tunables move (they are in a ruleset and in
data files). Regenerate it before a playtest:

    UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::placeholders

<!-- generated: placeholders, begin; regenerate it, don't edit it -->

408 marks.

## GDO (6)

- Q's Build and X's Cancels go to every one of them, as a Groupable type's commands do (`systems/controls/selection.md > SelectionGroup > No smart-casting`), each that can taking it; Q's Place places the first one's turret, the one the panel shows (Placeholder (not in the design: a group of Defense Systems' placement goes to the first one, as a group of Drones' Deploy to one Drone, `systems/controls/selection.md > Groupable workers used up by a build`)). (`crates/game/src/command_ui/interface/templates/gdo/defense_system.rs`)
- Two Defense Systems selected are one SelectionGroup ("Groupable true"): Q builds a turret at both, each paying, and once they are ready Q places the first one's, the one whose construction the panel shows (Placeholder (not in the design: a group's placement goes to its first Defense System)); the second still holds its turret ready. (`crates/game/tests/commands/construction/defense_system.rs`)
- `AIRFIELD_SUPPORT`: Its support of its aircraft (`AirfieldDef`; `factions/gdo/structures/airfield.md > Aircraft Support`, `systems/mechanics/aircraft_landing.md > Assigned base`): the capacity, the landing slots, and the landing and take-off time, the slots 48 su from its centre along both axes (Placeholder (the design's own)). (`crates/sim/src/defs/gdo/structures/airfield.rs`)
- `factions/gdo/economy.md > Produces`: the Supply Chopper. Placeholder (not in the design: where a new chopper appears): in the air over the tower's centre (`ExitRule::Pad` with no Airfield's slots, `Sim::release_onto_slot`), its spot being its attached chopper's. (`crates/sim/src/defs/gdo/structures/supply_tower.rs`)
- `aim_ticks: secs(0.125)`: Placeholder (not in the design: the explosion's timings): an Aim of 2 frames, the Recruit's, and its blast at the end of a 1-frame Firing. (`crates/sim/src/defs/gdo/units/drone_operator.rs`)
- Landed, it doesn't move (`movement::approach`); it never stops in the air, and lands from any heading. Placeholder (the design's own): it flies the last 4 grid units at IdleSpeed (`Air::approach_gu`), and its arrival faces the way it came in. (`crates/sim/tests/dragonfly/approach.rs`)

## Syndicate (8)

- A unit of a type not in the list is never inside in a game: only a debug game puts another faction's units in the network (the sim's Enter takes any unit of the Tunnel's owner). Placeholder (not in the design): such a type has no tile. (`crates/game/src/command_ui/interface/templates/syndicate/eject_menu.rs`)
- `BATTERY`: `factions/syndicate/units/laser_battery.md > Battery`, its battery charge, is its energy pool (`crate::energy`), which charges every tick, attacking or not, in both modes, through the change of kind between them and inside the Tunnel Network (`factions/syndicate/units/laser_battery.md > Placeholder stats`). Placeholder (not in the design: its start, full, as a unit's Shields). (`crates/sim/src/defs/syndicate/units/laser_battery.rs`)
- `aim_ticks: LASER.aim_ticks`: The Battery's attack cycle, its surge interval of 1 s, phase by phase (`factions/syndicate/units/laser_battery.md > Placeholder stats`): Placeholder (not in the design: an armed Prism's aim, "roughly" the Batteries' frequency). (`crates/sim/src/defs/syndicate/units/prism.rs`)
- `wide_path_width_su = 96.0`: How wide each of Side A's two paths is at Tier 2 and Tier 3, space units (as `Tunnel::path_width_su`). Placeholder (the design's: the Tier 2 width is to be decided). (`crates/sim/src/tuning/tunnel.rs`)
- `entry_reach_su = 8.0`: Placeholder (not in the design): the reach within which a unit enters the Tunnel. (`crates/sim/src/tuning/tunnel.rs`)
- `air_door_offset_su = 52.0`: Only a Tier 3 Tunnel has them (`factions/syndicate/tunnels.md > Tunnel > Look by tier`). Placeholder (not in the design: the points). (`crates/sim/src/tuning/tunnel.rs`)
- `air_door_radius_su = 24.0`: The radius of an air door, space units: an aircraft is over a door while its centre is within it, and the client draws it so: a 48 su disc, for the Phantom's 44 su. Placeholder (not in the design: the doors' size). (`crates/sim/src/tuning/tunnel.rs`)
- A Thrust at a point the Prism stands on, inside its Silhouette (40 su square), is refused, queued or not (`Reject::ThrustAtSelf`), and neither spends nor claims a charge. Placeholder (not in the design: a queued thrust at the point the unit stands on as it starts): one queued at the point where the thrust before it leaves the Prism ends at once as it starts, its charge unspent, and the Move behind it starts in that tick. (`crates/sim/tests/prism/thrust.rs`)

## Cults (13)

- No rally point, so no C and no right-click (`crate::command_ui::resolution::object_right_click`): Placeholder (not in the design: the Shrine's panel has no C), as the Temple's. (`crates/game/src/command_ui/interface/templates/cults/shrine.rs`)
- No rally point, so no C and no right-click (`crate::command_ui::resolution::object_right_click`): Placeholder (not in the design: the Temple's panel has no C). (`crates/game/src/command_ui/interface/templates/cults/temple.rs`)
- The Shrine itself resolves no right-click: it has no rally point (its panel has no C; Placeholder (not in the design)). (`crates/game/src/command_ui/resolution/tests/shrine.rs`)
- The Temple itself resolves no right-click: it has no rally point (its panel has no C; Placeholder (not in the design)). (`crates/game/src/command_ui/resolution/tests/temple.rs`)
- Its panel is the BasicCombatUnit template without attack commands and without Patrol, with F: Eject All (`factions/cults/units/bastion.md > Placeholder stats > Panel`). Placeholder (not in the design: its look): its Silhouette's rectangle on treads (`UnitShape::Tracked`) with its initials, "BA", as the other vehicles have. (`crates/game/src/kinds/cults/bastion.rs`)
- Its aircraft take off along the runway toward C (`production`). Placeholder (not in the design: where its ejected and released Recruits come out): the exit doorway of side C, the end its aircraft take off toward, opposite its entrance as every pool building's exit is (`factions/cults/structures/README.md > Choosing Recruits, Release and Eject All`). (`crates/sim/src/defs/cults/structures/airstrip.rs`)
- `cast_arc: PI / 2.0`: Placeholder (`factions/cults/units/prayer_mobile.md > Placeholder stats`). (`crates/sim/src/defs/cults/units/prayer_mobile.rs`)
- `search_radius: 6.0`: Placeholder (not in the design: the Recruit's sections name no search radius for a patch that runs out; the Drone's and the Agent's are 6 grid units, themselves placeholders). (`crates/sim/src/defs/cults/units/recruit.rs`)
- Placeholder (not in the design: a default rally point off the map, or on ground a vehicle can't stand on): a Junkyard one tile in from the map's west edge, its side C facing it, has its rally point at the map's edge, the point of the map nearest to 3 grid units out, which the gate would take; one with water there has it on the water, as a rally point set by hand may be. (`crates/sim/tests/junkyard/rally.rs`)
- A suppressed unit's attack under way: its aim is cancelled, a Firing begun lands (`sc_sim::suppress`, Placeholder (not in the design)). (`crates/sim/tests/prayer_mobile/suppress.rs`)
- A Recruit healing under its Q keeps its buff and heals on: the buff was given at the moment of casting (`factions/cults/structures/shrine.md > Abilities`: units receive the buff for its duration; the most literal reading, Placeholder (not in the design: the caster's destruction)). (`crates/sim/tests/shrine/doors.rs`)
- A Recruit that walks out of the circle at once heals its 30 HP all the same, and so does one that goes into the Shrine and heals there (Placeholder (not in the design): a buff works wherever its unit is). (`crates/sim/tests/shrine/health.rs`)
- A command naming several casts from one, the first in id order with the energy (Placeholder (not in the design)): of two charged Shrines, the first pays; with the first short of it, the second. (`crates/sim/tests/shrine/refusals.rs`)

## Colonists (3)

- Its passengers show as pips over its bars, to its owner, each with its Talon's health and Charged mark (`crate::combat_effects::HpBar::aboard`). Placeholder (not in the design: the art direction). (`crates/game/src/kinds/colonists/carrier.rs`)
- The Slinger (Missile) (`factions/colonists/units/slinger_missile.md`): the BasicCombatUnit template (its panel shows no D, since a HeadDisjointed attack can't target the ground), plus a Convert to Slinger (Rifle) in R (`crate::command_ui::interface::templates::grid`). Placeholder (not in the design): the Legionnaire's square. (`crates/game/src/kinds/colonists/slinger_missile.rs`)
- The Slinger (Rifle) (`factions/colonists/units/slinger_rifle.md`): the BasicCombatUnit template, plus a Convert to Slinger (Missile) in R (`crate::command_ui::interface::templates::grid`). Placeholder (not in the design): the Legionnaire's square. (`crates/game/src/kinds/colonists/slinger_rifle.rs`)

## The rules (`crates/sim`)

### Air doors (3)

- The air units' soft separation keeps the second off the door while the first descends, so it waits, flying back to the door (Placeholder (not in the design: an aircraft waiting its turn at the entry door)). (`crates/sim/tests/air_doors/entering.rs`)
- Placeholder (not in the design: an order during the descent): a new order ends the Enter, its descent with it. (`crates/sim/tests/air_doors/entering.rs`)
- Neither has an order: each stays near the door once risen, pushed apart by the air units' separation (Placeholder (not in the design: an aircraft out of the air doors with no rally point)). (`crates/sim/tests/air_doors/out.rs`)

### Aircraft (9)

- One that hasn't flown yet starts at IdleSpeed: Placeholder (not in the design: a Glider that comes into the game in the air, as a debug spawn does, is flying at IdleSpeed). (`crates/sim/src/movement/glider.rs`)
- Circling (`Aim::Circle`): without a goal it circles its orbit (`Mover::orbit`) at IdleSpeed, on the idle circle (its own radius if the definition gives one, else `Air::idle_circle_gu`), clockwise: Placeholder (not in the design: which way a Glider circles). (`crates/sim/src/movement/glider.rs`)
- A point inside its turn at the speed it has, which it would circle without ever reaching, it slows down for, to IdleSpeed, until it can turn onto it: Placeholder (not in the design: how a Glider reaches a point just beside it). (`crates/sim/src/movement/glider.rs`)
- A goal inside its turn that it can't slow down for (a strafing run's, at MaxSpeed; a point still inside its turn at IdleSpeed) and that it outruns on the ground (a point, or an object on the ground, `combat::object_domain`, whose last move was shorter than half the Glider's speed; one in the air, or a faster one, it turns in on, as for any goal): it flies straight on, at the speed it has, until the goal lies outside the tightest circle it can turn at that speed, then turns in, and so reaches it rather than circling it for ever: Placeholder (not in the design: how a Glider lines up on a goal inside its turn, that only a goal on the ground counts, and the half of its speed below which it outruns one; predictable rather than optimal, `systems/controls/behaviors.md`). (`crates/sim/src/movement/glider.rs`)
- An order given meanwhile waits for the runway's end: Placeholder (not in the design: a takeoff run cut short). (`crates/sim/src/mover/flight.rs`)
- `separation_push_su = per_sec(32.0)`: Space units per tick. Placeholder (not in the design: the design gives the radius, not the strength of the push). (`crates/sim/src/tuning/air.rs`)
- `circle_pull = 0.5`: How strongly a Glider flying onto its circle turns in toward it, per radius of distance off it (`movement::glider`: the heading it wants blends the circle's tangent with the way to the circle, by this times its distance off the circle over the radius). Placeholder (not in the design: how a Glider joins its circle). (`crates/sim/src/tuning/air.rs`)
- `landing_reach_su = 8.0`: How near its landing slot an aircraft flying home must have come to rest to land on it, centre to slot, space units. Placeholder (not in the design: how near over its slot an aircraft lands): a HoverCraft's flight ends on its goal (`movement::drag`), and this leaves room for the air units' separation to have nudged it since it came to rest (`movement::air`, at most `separation_push_su` a tick, until it lands); farther off, it flies back over the slot first. (`crates/sim/src/tuning/air.rs`)
- `approach_gu = 4.0`: How far from the point of its landing approach a Glider slows to its IdleSpeed, for the last of the way, grid units. Placeholder (the design's own): the Dragonfly, braking 0.6 su/frame² from its MaxSpeed of 14, is at its IdleSpeed of 6 some 133 su on, so that it flies the last 120 su or so, about 20 frames, straight at its slot at IdleSpeed. (`crates/sim/src/tuning/air.rs`)

### Arena (1)

- A Tunnel's occupants go into its owner's Network instead, where any of the owner's Tunnels lets them through (`network::admits`, by its tier's Transit), with no room to count, free to leave at once as a unit produced inside is (`Held::entered`: Placeholder (not in the design: whether a unit placed in the Network waits out the transit delay)). (`crates/sim/src/sim/arena.rs`)

### Augmentation (2)

- For the others, Placeholder (not in the design: no such kind can be augmented): the field that is their MaxSpeed, the forward one alone for a fixed turn radius, and for a model with momentum the thrust that balances its drag at the new top speed. (`crates/sim/src/augmentation/stats.rs`)
- The debug command can take one away, which the game never does: Placeholder (not in the design, and none is lost but with the unit or into a vehicle), its MaxHP then going up or down by the same rule. (`crates/sim/src/augmentation/stats.rs`)

### Blight (1)

- `pulse: PoisonPulse`: What it takes while it runs: its last pickup's patch's. Placeholder (not in the design: a pulse for each patch; only the Blight Payload lays one). (`crates/sim/src/blight.rs`)

### Buildings that hold units (8)

- A tile whose terrain the unit can't stand on (`nav::box_on_terrain`) is passed over, so no unit lands on terrain it can't stand on, and none starts outside the footprint. Placeholder (not in the design: how the units spread over the footprint): the design has them spread over it, with no placement order. (`crates/sim/src/sim/holding/evacuation.rs`)
- A cell whose terrain the unit can't stand on gives way to the vehicle's centre, and a unit that can stand on neither is removed. Placeholder (not in the design: how the units spread over the area it occupied). (`crates/sim/src/sim/holding/evacuation.rs`)
- As what: as they are, the units an entry reserved too, as Recruits (the refunds of `Sim::remove_objects` come between); the unit a finished training was letting out as its new type (`Sim::evacuate`, `Sim::train`), and the one a finished augmentation order was letting out augmented (`Sim::augment`): Placeholder (not in the design: an augmentation finished and waiting for the doorway as its building goes), read as a training is (its training was complete), unrefunded. (`crates/sim/src/sim/holding/evacuation.rs`)
- The units of `evacuations` come out inside their buildings' former footprints, which have left the game, building by building, all in this call (module docs): each at the first tile from the next one in the footprint's order where it stands as what it comes out as (`Sim::footprint_spot`), facing as it did, idle, a finished training's unit trained into its new type there (`Sim::train`, a `SimEvent::KindChanged`), a finished augmentation order's augmented (`Sim::augment`), each with a `SimEvent::Evacuated`. Placeholder (not in the design: a footprint none of whose tiles a unit can stand on, whose terrain was buildable but isn't passable for it): the unit leaves the game (`Sim::remove_held`), with the units it would have consumed. (`crates/sim/src/sim/holding/evacuation.rs`)
- Release one: the tech buildings among them (`holding::staffed`, else `Reject::NoHolders`: a pool building releases by its queue) with a unit of the kind in their pool take it, `Reject::NoRecruit` if none has (the kind's button is greyed if there are none), each letting its own out: Placeholder (not in the design: A/S/D/F to several Temples), read as Eject All is (every one of the selection). (`crates/sim/src/sim/holding.rs`)
- `entry_standoff_su = 8.0 / 2.0`: How far clear of the wall a unit's walk into a building that holds units ends (`EntryPath::stand`), space units: half of the Tunnel's entry reach (`Tunnel::entry_reach_su`, 8 su), within which it goes in all the same. Placeholder (not in the design: where a unit on its way in stops is the implementation's). (`crates/sim/src/tuning/holding.rs`)
- `unload_gap_su = 8.0 / 2.0`: How far clear of its carrier's shape, and of each other, the passengers an Unload All puts on the map come out (`carry::ring_spots`), space units: the gap between a ring of spots round the carrier and its shape, between one ring and the next, and between two spots of a ring, at the least. Placeholder (not in the design: `factions/syndicate/units/subterranean_transport.md > Placeholder stats` says only that they come out around it): half the Proximity (`Orders::proximity_su`, 8 su), within which a unit boards. (`crates/sim/src/tuning/holding.rs`)
- `unload_rings = 3`: How many rings of spots round its carrier a passenger an Unload All puts on the map is tried at, the nearest first (`carry::ring_spots`): one for whom none has a free spot stays aboard (`systems/mechanics/carrying.md > Unloading`). Placeholder (not in the design: how far round the carrier a free spot is sought). (`crates/sim/src/tuning/holding.rs`)

### Carry (1)

- Only the owner's units board: there are no allies yet. Placeholder (not in the design: from which side a unit boards, and how near it must be): any side, within Proximity. (`crates/sim/src/carry.rs`)

### Cast on (1)

- A unit cast's order closes in to its range and doesn't turn: every caster of one has a full CastArc. Placeholder (not in the design: no such caster with a narrower arc). (`crates/sim/src/sim/cast_on.rs`)

### Cast source (2)

- With neither it holds its facing, as a weapon's turret with nothing to aim at does. Placeholder (not in the design: the cabin's idle facing). (`crates/sim/src/cast_source.rs`)
- The caster drives on meanwhile, and it goes off once the source faces the target; it is dropped, with a `SimEvent::OrderDropped`, the refusal feedback, once it may not be made (its target gone, untouchable or out of its owner's sight) or its target is out of range. Placeholder (not in the design: a pending cast whose target leaves the cast range is dropped, as a weapon's Aiming is cancelled). (`crates/sim/src/cast_source.rs`)

### Combat (12)

- Placeholder (not in the design: what a missile fired at an object that left the game while it was being fired, in its Firing, keeps): it is launched at the spot alone (`AttackPhase::FiringAt`'s target is cleared then), as at the ground, a Ground blast. (`crates/sim/src/combat/area.rs`)
- `percent` faster (slower for a negative one): +15 is 115/100. Placeholder (not in the design: a factor of 0 or less): never below 1/100. (`crates/sim/src/combat/attack_speed.rs`)
- An attack cycle `percent` percent of its own: 150 is 100/150, two thirds as fast. Placeholder (not in the design: a cycle of 0 or less): never below 1%. (`crates/sim/src/combat/attack_speed.rs`)
- A phase that `attrs` doesn't have (0 frames) stays without one: Placeholder (not in the design: no weapon that takes the factor has one). (`crates/sim/src/combat/attack_speed.rs`)
- A unit that holds its fire, suppressed, starts no sequence, and an aim under way is cancelled; a shot, a cooldown or a reload under way runs on to its end (`crate::suppress`: Placeholder (not in the design)). (`crates/sim/src/combat/phases.rs`)
- A whole cycle: the share banked carries from phase to phase of a sequence, and is dropped when the sequence ends or is cancelled, so a sequence starts with none: the Missile Turret's 48 ticks of Aim, Firing, Cooldown and Reload take `⌈48 × 65536 / speed⌉` ticks, 82 at about 59% Power (30 generated, 51 consumed: 38551). Placeholder (not in the design: how a share of a tick rounds): production's rule, a tick's progress at the ratio (`crate::progress`). (`crates/sim/src/combat/power.rs`)
- Against a target that stands still it takes a DoublyDisjointed projectile's time (`super::flight_ticks`); a target that runs from it puts its arrival off (`Projectile::lands_at`, the tick it would land in if its target stood where it is now). Placeholder (not in the design: what it flies at, and when it has reached its target): the target's centre, where a DoublyDisjointed projectile flies to, and a step at most short of it. (`crates/sim/src/combat/projectiles/homing.rs`)
- A target that leaves the game in flight, killed by another attack or taken off the map (`super::forget`). Placeholder (not in the design): the missile flies on to where its target last stood and lands there, hitting nothing, as a FullyConnected shot at a target destroyed before it lands hits nothing (`systems/combat.md > FullyConnected > Hit timing and overkill`). (`crates/sim/src/combat/projectiles/homing.rs`)
- A single-target projectile (no type of the game fires one; the sim's tests' dart, `super::testing::DART`) hits the object at the spot where it lands (`Targets::at_the_spot`), or nothing. Placeholder (not in the design: which object, of those at the spot, a single-target projectile hits, and whether a structure counts): TailDisjointed's rule, whose words for the spot are DoublyDisjointed's. (`crates/sim/src/combat/projectiles.rs`)
- `systems/mechanics/damage_ramp.md`: the tests give attacks a ramp with a cap, `CAPPED` (Placeholder (not in the design: no type of the design has a cap, which the ramp supports): Damage 6, one hit every 8 ticks, 1.2 more a hit up to 18), and the Lancer and the Demolisher their own. (`crates/sim/src/combat/ramp/tests.rs`)
- The Demolisher (`ME`) facing east, at Energy Weapons `level`, ordered to attack a Peacekeeper (`FOE`) 4 grid units east of it, whose PointArmor is 0 and HP 2000 (Placeholder (not in the design: a target that outlives 30 hits)). (`crates/sim/src/combat/ramp/tests.rs`)
- Its own weapon's sequence under way, if any, runs on to its end meanwhile, and it starts none: it engages nothing until it is locked. Placeholder (not in the design): the count is the order's ticks, not the ticks it faces the target (the Rocketman turns 180° a frame: it faces its target from its first tick), and the lock is complete only once no shot of its own weapon is being fired. (`crates/sim/src/combat/target_lock.rs`)

### Construction and placement (8)

- An underground expansion (`Method::Expansion`) is blocked by no ground unit, so not by the reserved spot either: Placeholder (not in the design: whether a surfacing unit's reserved spot keeps an expansion from being built under it). (`crates/sim/src/placement/site.rs`)
- Along it, the point nearest the unit first, then further and further from there both ways, `tuning::construction::Construction::hug_step_su` at a time, of two as far the clockwise one first (Placeholder (not in the design: the way along the wall, and how finely it is searched): the nearest part either way, shorter way first, with a fixed tie-break). (`crates/sim/src/sim/spot_work.rs`)
- A unit claims its spot as it gets the order, not on arrival (Placeholder (not in the design: when a builder claims its part of the wall)), so that the units of a group, those nearest the footprint first, spread along the wall as they set off, each from its own nearest part, and none walks to a part another is walking to, with no fixed order of spots for them. (`crates/sim/src/sim/spot_work.rs`)
- Each leg presses on (`Mover::press_on`): Placeholder (not in the design: a builder's walk to its spot), as an Agent's walk to a hatch (`factions/syndicate/units/agent.md > Gathering > Gathering rules`, waiting at the hatch), since a unit short of its spot builds nothing: blocked near it by units that won't move, the builders already at theirs, it doesn't count as arrived (`systems/controls/command_behaviors.md > MovingToLocation > Occupied target location`) but steers round them, looks for other routes, and ends its walk when none is left, as any stuck unit does. (`crates/sim/src/sim/spot_work.rs`)
- Where unit `id` heads for now on its way to `spot` beside the footprint `at` (it hugs the wall along the footprint), never over the footprint, since the site waits for a Recruit of the order standing on it (`sim/builds/shared.rs`), nor through the builders at the wall: straight to its spot while that way keeps its box off the footprint and off the rooms of the others' spots among `claims` (`placement::crosses`); else round them, along the wall a row further out than its spot's (`placement::Wall::row_of`: row 1 for a builder's spot, which nobody waits on), by that wall's corners where the way along it turns, the shorter way round (`placement::Wall::next_corner`), to its point nearest the spot, and in from there, between the builders beside the spot, whose rooms leave a box and twice the standoff clear (Placeholder (not in the design: the way round the footprint)). (`crates/sim/src/sim/spot_work.rs`)
- `build_standoff_su = 8.0 / 2.0`: Placeholder (not in the design: how far from the footprint and from each other builders stand), space units: a builder (`crate::spot_work`) keeps this much room round its box, so that it stands this far clear of the footprint, on the builders' wall within `Construction::build_reach_su`, and twice this far from the builders beside it. (`crates/sim/src/tuning/construction.rs`)
- `hug_step_su = 4.0`: Placeholder (not in the design: how finely a builder looks along the wall for room), space units: the wall-hug (`placement::Wall::hug`) tries the points of the wall this far apart, from the part of the footprint closest to the builder, so that a builder stands within this of the room the one beside it keeps (`Construction::build_standoff_su`): a little over a Recruit's longest step, 205/64 su (`systems/units.md > StrideMovement`). (`crates/sim/src/tuning/construction.rs`)
- `respot_ticks = secs(1.0)`: Placeholder (not in the design: how soon a builder that couldn't get within reach looks again): in the ticks that are multiples of this, a worker working from a spot beside a footprint whose walk is over out of reach of the footprint looks again for a free spot within reach, and walks there (`crate::spot_work`). (`crates/sim/src/tuning/construction.rs`)

### Definitions (6)

- This much for each point of the target's BeaconCapacityCost (`UnitDef::beacon_capacity_cost`): a unit without one isn't a target. Placeholder (not in the design: a unit without a BeaconCapacityCost). (`crates/sim/src/defs/spells.rs`)
- Placeholder (not in the design: no user's effect yet): the cast's event (`SimEvent::CastOn`) is all it does. (`crates/sim/src/defs/spells.rs`)
- `slot_offset_su: f32`: Placeholder (the design's own) (`factions/gdo/structures/airfield.md > Aircraft Support`): the slots are the centres of the footprint's quarters, each this far from its centre along both axes, space units (`crate::landing::slots`). 48 su on the 3×3 footprint: a Hornet's 48 × 48 Silhouette inside it on each, 48 su apart from the next. (`crates/sim/src/defs/structures.rs`)
- `spot_offset_su: [f32; 2]`: Its one landing spot, from its centre, space units (`factions/gdo/economy.md > SupplyTower > SupplyTowerInstanceState`): Placeholder (not in the design: where on the tower a chopper lands), its centre. (`crates/sim/src/defs/supply_run.rs`)
- `MAX_STRIDE_PARTS = 8`: The most equal parts a stride cycle has (`systems/units.md > StrideMovement > StridePattern`: any number). Placeholder (not in the design: a technical bound, which keeps the defs `Copy`). (`crates/sim/src/defs/units/movement_attrs.rs`)
- `DEFAULT_STRIDE_CYCLE = 0.5`: The stride every infantry type walks by, StrideCycle in seconds and StridePattern. Placeholder (`systems/units.md > StrideMovement`: the default stride, which every infantry type shares for now). (`crates/sim/src/defs/units/movement_attrs.rs`)

### Economy (2)

- The first entry that makes a `kind`, in the registry's order of the types whose lists have one: a producer's recipe, a constructor's `Constructs` entry, or a Beacon's Warp In entry. Placeholder (not in the design: a kind two types make at different prices): the first type's, there being none so far. (`crates/sim/src/economy/price.rs`)
- Its order ends, and it lifts off: Placeholder (not in the design: whether a chopper stays down on a station after its pick-up), the station's one spot free for the next. (`crates/sim/src/economy/supply_run.rs`)

### Game end (1)

- Their units and buildings become neutral (the buildings: Placeholder (not in the design), `sim/abandon.rs`). (`crates/sim/tests/game_end/leaving.rs`)

### Landing (6)

- The slots (`slots`): an Airfield has 4 landing slots, one per possible assignment, as many as its capacity (`AirfieldDef::capacity`), at the centres of its footprint's quarters (`AirfieldDef::slot_offset_su`; Placeholder (the design's own): `factions/gdo/structures/airfield.md > Aircraft Support`). (`crates/sim/src/landing.rs`)
- So does an order queued behind its flight home, which starts in the tick after it is down (`systems/mechanics/aircraft_landing.md > Assigned base`). Placeholder (not in the design: an order given while an aircraft lands): it rises again from as low as it has come (`rise_from`). (`crates/sim/src/landing.rs`)
- `FIELD_STEP_SU = 16.0`: How far apart the points a Field landing tries are (`field_points`), space units, and how many rings of them it tries round the point asked for. Placeholder (not in the design: how finely and how far the nearest free spot is searched): a quarter of a tile, out to two tiles. (`crates/sim/src/landing.rs`)
- Lining up: it flies to the runway's line, `Air::approach_gu` before its threshold (the middle of the end its aircraft appear over, `production::Runway::threshold`), then by its landing approach (`Mover::approach_to`) onto the threshold, where it faces along the runway and its landing begins. Placeholder (not in the design: where and how it lines up). (`crates/sim/src/sim/landing/runway.rs`)
- The free spot nearest `point` for unit `o` to land on, if one is within the search's reach (`landing::field_points`; `systems/mechanics/aircraft_landing.md > Field landing`): its Silhouette there, facing as it does now, on the map, over tiles infantry walk on (Traversible: `NavClass::GroundRugged`, the grid of the infantry bases), clear of every blocking footprint, of every ground unit, of every unit landed on open ground or taking off, and of `taken`. Placeholder (not in the design: what blocks a Field landing): those, the ground grid's rules for infantry. (`crates/sim/src/sim/landing.rs`)
- A Glider's flight home to an Airfield centred on `centre`, as the landing step leaves it in `tick` (module docs, `Sim::step_landings`): its landing approach to `slot`, the slot it takes, unless it flies it already (a new one from wherever it is, over another slot or its approach's way); with none free, on to the centre, to circle there as a Glider does at its goal (`movement::glider`), unless it circles there already. Placeholder (the design's own) (`systems/mechanics/aircraft_landing.md > Vertical`). (`crates/sim/src/sim/landing.rs`)

### Mirage (2)

- A blocked spot moves its illusion to the nearest free one: where it fits by the rule of every unit put on the map (`Sim::check_unit_fits_facing`: on the map, its box clear of blocked tiles, of blocking footprints and of the units of its layer, its parent and the illusions placed before it among them), the first free point of the rings round the spot, from the nearest out, each ring's points from the one straight on from the Disciple round both ways in turn. Placeholder (not in the design: how finely and how far it looks, which of two spots as near it takes, and what becomes of an illusion with no free spot near): the rings `Spells::mirage_search_step_su` apart out to `Spells::mirage_search_radius_gu`, and an illusion with no free spot within them isn't made. (`crates/sim/src/mirage.rs`)
- It starts idle. Placeholder (not in the design: what else of its parent's it has): nothing more. (`crates/sim/src/mirage.rs`)

### Movement (37)

- It turns toward the point by at most its turn at its speed (MaxCentripetalAcceleration / v), but for a point inside the circle it flies turning its most at that speed (`circles`), which it would circle for ever, that the tick's turn can't bring ahead of it: it flies straight on until it can turn onto it, round again if it overflew it. Placeholder (the design's own). (`crates/sim/src/movement/approach.rs`)
- One tick of a Glider's landing along a runway (`Mover::touchdown`), its landing's frames `descent`: it holds as on any spot (`hold`), where its touch-down has it, slowing from where its landing began to its spot as from IdleSpeed to rest at an even rate (the distance left as the square of the share of its frames left), and on its spot once it is down. Placeholder (not in the design: how it slows along the runway). (`crates/sim/src/movement/approach.rs`)
- Without a goal such a unit drifts, its velocity kept by the drag alone, `v ← v × (1 − DragRatio)`, and Placeholder (not in the design: how a unit braking by drag alone comes to rest): it holds still once a frame's thrust at the design's 16 frames a second takes all its drag leaves (the HoverCraft; `Drag::braking`), so as soon a second at any rate of ticks. (`crates/sim/src/movement/drag.rs`)
- `ARRIVED_WITHIN = 0.001`: How near its goal a unit that no step lands on has arrived, in su: rounding only. Placeholder (not in the design: arrivals land on the goal; this is float noise). (`crates/sim/src/movement/follow.rs`)
- `BESIDE_GOAL_WITHIN = 1.0`: How near its goal a vehicle whose Silhouette turns, its step sliding along tiles, has arrived, in su. Placeholder (not in the design: a path ends where the unit's Silhouette, unturned, fits; turned a few degrees off square against a wall, it stays short by a fraction of a su). (`crates/sim/src/movement/follow.rs`)
- Backing up from rest onto a leg square to the way it backs, a tracked vehicle 80 × 56 su whose ReverseMaxSpeed, 28 su a second, is well below its MaxSpeed, 160 (Placeholder (not in the design: every tracked vehicle of the design backs as fast as it drives, and from rest spins first); the Demolisher's kind given these numbers) backs as it turns, as its corner choice has it, rather than spinning first: on the arc of that choice's speed, planned from where it stands, which it gathers speed on (`movement::turns`, `Tracked::arc`). (`crates/sim/src/movement/tracked/tests.rs`)
- Past the point (`movement::follow` moves `next` on), a unit within the tolerance of its planned route has rejoined it; one still off it passed over the point (a wheeled unit's waypoint inside its turning circle, which no turn reaches) and heads for its next waypoint as planned, choosing no other point on that leg: more than `Movement::deviation_repath_gu` off its planned route, or terrain or a structure across the line from its centre to that waypoint, it plans a new path. Placeholder (not in the design: a rejoin point the unit can't reach; choosing again would choose another it can't reach, over and over, while its turn takes it off its leg). (`crates/sim/src/paths/checks.rs`)
- `stagger = secs(0.25)`: `docs/movement.md > 5.6`: a unit runs its staggered checks in the ticks where `(tick + id) % stagger == 0`. Placeholder (not in the design): the movement implementation's; a quarter of the units check in each tick, and each unit four times a second. (`crates/sim/src/tuning/movement.rs`)
- `jammed_ticks = secs(0.75) as u16`: `docs/movement.md > 6.3`: a unit that found no way forward for this many ticks in a row counts as stationary for the others. Placeholder (not in the design): the movement implementation's, three quarters of a second. (`crates/sim/src/tuning/movement.rs`)
- `avoid_commit_ticks = secs(1.0)`: `docs/movement.md > 6.3`, rule 4: a switch of `avoid_side` commits for this many ticks. Placeholder (not in the design): the movement implementation's, a second, so that a unit doesn't swap sides at every contact. (`crates/sim/src/tuning/movement.rs`)
- `lean = 0.3`: `docs/movement.md > 6.3`, rule 4: from this share of its move along the blocker's face on, a unit goes around on the side it leans to; below it the contact is head-on and `Mover::avoid_side` decides. Placeholder (not in the design): the movement implementation's. (`crates/sim/src/tuning/movement.rs`)
- `row_clearance_su = 2.0`: The detour round a row of its owner's firing units passes the row's box at this distance, space units, so that the leg after it clears the row's corner (`movement::round`). Placeholder (not in the design). (`crates/sim/src/tuning/movement.rs`)
- `lane_look = 4.0`: Lane seeking (`docs/movement.md > 6.3`): how far ahead a unit looks for units to pass, in its own lengths. Placeholder (not in the design): 96 su for a Peacekeeper: at 4.5 su a tick each way, two of them have 10 ticks to step out of each other's way. (`crates/sim/src/tuning/movement.rs`)
- `lane_reach = 3.0`: (G) Lane seeking: a unit steps towards a clear lane at most this far to either side, in its own widths, and looks no farther for units in its way; with none that near it settles for the best gap between them. Placeholder (not in the design). (`crates/sim/src/tuning/movement.rs`)
- `lane_around_idle = 4.0 / 3.0`: (G) Lane seeking: a unit walks around a group of idle units that would make way for it only if a clear lane is this near, in its own widths; else it walks through the group, between its units, and they step aside. Placeholder (not in the design). (`crates/sim/src/tuning/movement.rs`)
- `lane_margin_su = 2.0`: It is what spreads two dense groups that meet: a unit squeezed between two oncoming lanes takes the middle, and the units on the outside, which have room, move out until this much is free. Placeholder (not in the design). (`crates/sim/src/tuning/movement.rs`)
- `lane_tie_su = 4.0`: (G) Lane seeking: when the clear lanes to the left and to the right are this close to equally far, the unit takes its `Mover::avoid_side`: Right at first, so head-on units pass like traffic. Placeholder (not in the design). (`crates/sim/src/tuning/movement.rs`)
- `lane_near = 0.5`: (G) Lane seeking: of two gaps between lanes, the unit takes the farther one only if it is wider by this share of the extra way, so it doesn't hop from gap to gap as the units around it shift. Placeholder (not in the design). (`crates/sim/src/tuning/movement.rs`)
- `lane_oncoming_cos = -0.5`: (G) Lane seeking: a unit counts as oncoming when its heading is against the mover's by more than this cosine (within 60° of straight at it). Placeholder (not in the design). (`crates/sim/src/tuning/movement.rs`)
- `yield_centred_su = 4.0`: Friendly yielding (`systems/units.md > UnitCollision > Ground Collision > Friendly yielding`; `docs/movement.md > 6.6`, `mover::sidestep`, `movement::yielding`): an idle unit whose centre is within this many space units of the line a mover walks along stands right in its way, and steps to the side the mover isn't going round on; farther out it steps to the side it is already on. Placeholder (not in the design). (`crates/sim/src/tuning/movement.rs`)
- `yield_min_sidestep_su = 1.0`: Friendly yielding: the shortest sidestep, space units. Placeholder (not in the design): one, so that a request always moves the unit a little. (`crates/sim/src/tuning/movement.rs`)
- `yield_chain_depth = 4`: Friendly yielding in a dense idle group: a sidestep blocked by another idle unit of the owner passes the request on, at most this many units deep; beyond that the first unit stays an ordinary blocker (`docs/movement.md > 6.6`). Placeholder (not in the design). (`crates/sim/src/tuning/movement.rs`)
- `stuck_grace_ticks = secs(0.5)`: `docs/movement.md > 6.5`: a stuck unit that isn't in contact with a unit this very tick waits this many ticks more to meet its blocker again before it recovers without knowing it. Placeholder (not in the design): the movement implementation's, half a second. (`crates/sim/src/tuning/movement.rs`)
- `turn_margin_su = 0.5`: How far inside a wheeled unit's turning circle a waypoint along the arc of its turn, which lies on that circle, must lie for its steering to take it for a point inside the circle (`Wheeled::inside`): a rounding never sends it straight on past one, nor passes one by (`movement::turns`, `movement::follow`). Placeholder (not in the design: a technical margin, many times what the ticks' chords carry a wheeled unit off its circle). (`crates/sim/src/tuning/movement.rs`)
- `step_halvings = 5`: A blocked turn of a Silhouette that turns with its facing, or a move up to an oriented shape that the sweep's contact leaves inside it by a rounding, is bisected this many times, so the unit keeps all but at most a 32nd of the free part (`systems/units.md > UnitCollision > Collision Response (Un-sticking)`, `movement::collide::turn`). Placeholder (not in the design: a technical choice). (`crates/sim/src/tuning/movement.rs`)
- `turn_try_su = 4.0`: A spin of the Hand of Heaven (64x40, its corners 37.7 su from its centre) at its SpinRate, 1/3 radian a tick, takes 4 tries. Placeholder (not in the design: a technical bound). (`crates/sim/src/tuning/movement.rs`)
- `FRAC_PI_8`: The most a SpeedTurnRadiusMovement unit's arc turns between two of the poses at which the corner choice tests it against the nav grid: 22.5°. Placeholder (not in the design: a technical bound): between two tests the corners of the Hand of Heaven's Silhouette (37.7 su from its centre) bulge out of both by less than 1 su. (`crates/sim/src/tuning/movement.rs`)
- `tracked_miss_su = 1.0`: And how near to where it passes a waypoint it counts as there, braking for the corner at it (`Tracked::ahead`). Placeholder (not in the design: a technical bound). (`crates/sim/src/tuning/movement.rs`)
- `way_back_ratio = 1.5`: A unit's way back is close by unless it is more than this many times the way it expects and at least `way_back_slack_gu` longer; else it plans a new path (`paths::checks::WayBack`; `docs/movement.md > 5.6`). Placeholder (the design's). (`crates/sim/src/tuning/movement.rs`)
- `way_back_slack_gu = 1.0`: `systems/controls/command_behaviors.md > MovingToLocation > Algorithm`, step 4: a unit's way back more than `way_back_ratio` times the way it expects is still close by while it is at most this many grid units longer than that way (`paths::checks::WayBack`; `docs/movement.md > 5.6`). Placeholder (the design's). (`crates/sim/src/tuning/movement.rs`)
- `path_budget = 32_000`: `docs/movement.md > 5.5`: node expansions per tick within which the path server starts jobs. Placeholder (not in the design): the navigation library's, a bound on a tick's path work. (`crates/sim/src/tuning/paths.rs`)
- `group_field_min = 4`: `docs/movement.md > 5.5`: from this many requests of one order group on whose goals the group's anchor sees, they share one Dijkstra field. Placeholder (not in the design): the navigation library's. (`crates/sim/src/tuning/paths.rs`)
- `step_cost = 10`: `docs/movement.md > 5.3`: cost of an orthogonal step. Placeholder (not in the design): with `Paths::diagonal_cost`, 1 and √2 in whole numbers. (`crates/sim/src/tuning/paths.rs`)
- `cramped_cost = 5`: `docs/movement.md > 5.3`: what a step onto a tile costs on top for a unit that fits there by its width but has no room there to turn by its longest side (`nav::turning_room`): half an orthogonal step. Placeholder (not in the design): the reason for its value is in that section. (`crates/sim/src/tuning/paths.rs`)
- `chase_replan_gu = 1.0`: `docs/movement.md > 5.6`: a path to an object is planned again once the object is farther than this from where it was when the path was planned, grid units. Placeholder (not in the design). (`crates/sim/src/tuning/paths.rs`)
- `chase_replan_share = 0.25`: or than this share of the unit's distance to it, whichever is more (`docs/movement.md > 5.6`). Placeholder (not in the design). (`crates/sim/src/tuning/paths.rs`)
- `chase_replan_ticks = secs(0.5)`: It doesn't count against the repath cap. Placeholder (not in the design), a multiple of `Movement::stagger`. (`crates/sim/src/tuning/paths.rs`)

### Network (4)

- Nothing drains a held unit's tank (its toggles went off as it came in), so the units waiting keep their order, the first come first served. Placeholder (not in the design: how a turn shares a slot): a slot serves a whole unit, both its tanks at once. (`crates/sim/src/network/services.rs`)
- With none it stays over the door: Placeholder (not in the design: an aircraft out of the air doors with no rally point hovers where it rose), as aircraft never block the way out. (`crates/sim/src/sim/network/ejects.rs`)
- With no room, the order ends as below, `full`, as at a full building: Placeholder (not in the design: a unit that gets to a full Transport). (`crates/sim/src/sim/network/entries.rs`)
- A burst under way ends (`crate::thrust`): Placeholder (not in the design: a unit that goes in mid-burst). (`crates/sim/src/sim/network.rs`)

### Orders (16)

- How far beyond the rims of the circles it turns on a unit that can't turn in place needs its mark to come round onto it with its weapon, `attrs`: `Orders::aim_turn_margin_su`, and the weapon's MinRange (the Assault Bike's 1.5 grid units). Placeholder (not in the design: how a vehicle comes round onto a mark beyond its MinRange): coming round at speed, it brakes straight on, up to 78 su from the Bike's top speed, and from a mark only the turn margin out it came to rest inside its MinRange, and backed off. (`crates/sim/src/orders/aim.rs`)
- A location, which no vision loses (`systems/controls/command_behaviors.md > AttackingLocation > Algorithm`), has no such bound. Placeholder (not in the design: a way to a firing position that takes the unit out of its own sight of its target). (`crates/sim/src/orders/approach.rs`)
- A unit with a fixed turn radius, which turns only while driving (`factions/cults/units/prayer_mobile.md > Abilities`, Suppress), drives round on its turning circle: a leg to the point across that circle from it (`round_point`), on the side of the point, or the other side for a point inside that circle (from near its centre no point of the circle sees the point within its arc), a leg after another until the point is within its arc. Placeholder (not in the design: the circle's side). (`crates/sim/src/orders/cast_toward.rs`)
- On an order's own target, with no spot near, it looks farther; hemmed in, with none there either, it does as before (Placeholder (not in the design: a unit with no spot it can aim from within the search)): one that turns in place stands and turns as far as it can, a wheeled one goes on toward the target and gives it up as near as it gets. (`crates/sim/src/orders/engage.rs`)
- A Glider can't back off: its passes carry it through and away. Placeholder (not in the design: a Glider's target inside its MinRange; the Sparrow has none). (`crates/sim/src/orders/engage.rs`)
- One that comes to rest off the door before its descent (pushed off by the air units' soft separation while it waits its turn, `movement::air`, or given up by the stuck rule while they keep it off) flies back to it. Placeholder (not in the design: an aircraft waiting its turn at the entry door). (`crates/sim/src/orders/enter.rs`)
- A walk that arrived as near as it gets goes after the carrier again if the carrier has moved since its path was planned (`Mover::planned_target`), as a chase does (`orders::engage`). Placeholder (not in the design: boarding within Proximity, from any side). (`crates/sim/src/orders/enter.rs`)
- Its walk goes there again whenever the spot behind it has moved: by more than a tile while the unit is on its way, at all once it has stopped. Placeholder (not in the design: how far the carrier moves before the walk is planned again). (`crates/sim/src/orders/enter.rs`)
- An illusion mirrors its parent's channel (`crate::mirage`): a channel that started in this phase gives the illusion a Shroud order of its own, in place of its orders, which ends when its parent channels no more (`super::shroud`), the parent, made before it, having had its turn. Placeholder (not in the design): an illusion made in the tick its parent starts channelling, which has no turn in it, doesn't mirror that channel. (`crates/sim/src/orders/run.rs`)
- `descent: Option<Progress>`: A new order ends the Enter and its descent with it: Placeholder (not in the design: an order during the descent). (`crates/sim/src/orders/state.rs`)
- `pursuit_margin_ticks = secs(0.0625)`: `systems/controls/command_behaviors.md > AttackingObject`, step 4's Pursuit braking: a chaser brakes only while its target would stay this far inside its Range, as the distance its top speed covers in this time, so that it is the same distance at any tick rate (`orders::engage::close_in`). Placeholder (the design's): a sixteenth of a second. (`crates/sim/src/tuning/orders.rs`)
- `aim_spot_step_su = 16.0`: `systems/controls/command_behaviors.md > AttackingObject > Can't aim from where it stands`: a unit that must move to attack looks for a spot it can on rings round it this far apart, at points this far apart along each, space units (`orders::aim`). Placeholder (not in the design: how finely the unit looks for its spot). (`crates/sim/src/tuning/orders.rs`)
- `aim_spot_radius_gu = 4.0`: How far from the unit it looks for that spot at most, grid units (`orders::aim`). Placeholder (not in the design: how far the unit looks). (`crates/sim/src/tuning/orders.rs`)
- `aim_turn_margin_su = SU_PER_GU`: A unit that can't turn in place, with a narrow turret (the Assault Bike, the Raptor), can't come round onto a target that lies inside either of the circles it turns on or less than this beyond their rims, space units (`orders::aim`, whose margin adds the weapon's MinRange). Placeholder (not in the design: how far out a wheeled vehicle needs a target to point it into its arc): 1 grid unit. (`crates/sim/src/tuning/orders.rs`)
- `aim_spot_far_gu = 16.0`: A unit on an order's own target that finds no spot within `aim_spot_radius_gu` looks this far from it at most, at the tiles' centres, its way there however long, grid units (`orders::aim`). Placeholder (not in the design: how far the unit looks once no spot is near). (`crates/sim/src/tuning/orders.rs`)
- `approach_reach_gu = 8.0`: `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, Approach to a firing position: a unit whose turret's arc is less than a full turn plans its way to a firing position once its centre is within its Range plus this of its target's shape, and drives at most the time twice this takes at its MaxSpeed, so that a way round a short wall counts, grid units (`orders::engage::close_in`, `orders::approach`). Placeholder (not in the design: how near a unit plans its way and how far it looks). (`crates/sim/src/tuning/orders.rs`)

### Paradrop (1)

- The landing spot: below where it jumped (the carrier's point, on the map); else the nearest spot where it fits as every unit put on the map does (`Sim::check_unit_fits_facing`: those fallen before it in the way), wherever on the map that is (`sim/holding/drops.rs`, `nearest_spot`). Placeholder (not in the design: where a falling unit is while it falls): on that spot from its jump, held still there (`movement`), so that nothing takes it meanwhile. (`crates/sim/src/paradrop.rs`)

### Patches (2)

- The slow (`slow`, in phase 5d before the units move): a unit of a base sludge slows (`SlowDef::bases`), on the ground by its type's Domain (`UnitDef::domain()`: a Drill Unit's base is underground, and the Subterranean Transport above ground has its own, Ground, its burrowed type its base's), whose centre is in a sludge patch where the last tick left it (on its edge too, as the Shrine's area: Placeholder (not in the design)), holds the sludge's slow (`BuffKind::Sludge`) for the slow's time after (`SlowDef::after`; the slow refreshes while the unit stays in it). (`crates/sim/src/patches.rs`)
- `spacing = 24.0`: how far a trail's head moves on from the patch behind it before it leaves another, space units: under half the trails' 64 su across, so that the discs overlap by more than half, with no gap (`crate::patches::lay`). Placeholder (not in the design: how a trail is made of patches). (`crates/sim/src/tuning/patches.rs`)

### Production (11)

- No type has it now: Placeholder (not in the design: the order of several exit sides, for a building that will have them). (`crates/sim/src/defs/structures/production.rs`)
- It appears with its silhouette wholly over the runway, against the `from` end, centred across it: Placeholder (not in the design: where over the end it appears), read from `factions/cults/structures/airstrip.md > Placeholder stats`, which places a finished aircraft on the runway. (`crates/sim/src/production/exit/runway.rs`)
- The run (`Runway::takeoff`, `Mover::takeoff`): it flies straight along the runway, speeding up toward its MaxSpeed, until its centre is past the `toward` end; then it goes where its order sends it, as any Glider (`movement::glider`). Placeholder (not in the design: where the run ends). (`crates/sim/src/production/exit/runway.rs`)
- A building with several exit sides has a door in the middle of each, and releases each unit through the first free one in its order (`Doorway::order`: the one facing the rally point, the bottom one without a rally point, then clockwise; Placeholder (not in the design: no building has several exit sides now)). (`crates/sim/src/production/exit.rs`)
- The doors in the order a unit tries them (`Sim::release_unit`), the first free one taking it: the one facing `toward`, the direction from the building's centre to its rally point, then the next ones clockwise (the rule for the Hall's four sides before Placeholder (not in the design: no building has several exit sides now)). (`crates/sim/src/production/exit.rs`)
- Placeholder (not in the design: a spot off the map, or on ground a vehicle can't stand on): the point of the map nearest to it (`Map::clamp_point`), so that it is one the gate would take (`Sim::check_production`: a rally point off the map is refused), and kept on any ground, as a rally point set by hand may be. (`crates/sim/src/production/rally.rs`)
- With none on the map the vehicle drives to the point. Placeholder (not in the design: how finely it looks, and which of two spots as near it takes). (`crates/sim/src/sim/producers/park.rs`)
- Never a research structure, which has no RallyPoint (`factions/cults/structures/temple.md > Placeholder stats`: its panel has no Set Rally Point), its staff walking straight out of its exit side and stopping there (`core/entities.md > Structure Type > Exit Doorway` 2): Placeholder (not in the design: where a Temple's staff go). (`crates/sim/src/sim/producers/queuing.rs`)
- Each entry reserving a unit inside, a full queue has no free unit left either, and it is the refusal given. Placeholder (not in the design: which of the two refusals); the nominal max 20 is above the capacity, so never reached. (`crates/sim/src/sim/producers/queuing.rs`)
- `parking_step_su = 8.0`: Placeholder (not in the design: how finely a released vehicle looks round its taken rally point), space units: the search for a free spot near the point (`core/entities.md > Entrance and exit > Exit Doorway` point 7, `sim/producers/park.rs`) tries the rings round the point this far apart, and the points of each ring this far apart along it. (`crates/sim/src/tuning/production.rs`)
- `parking_lane_margin_su = 8.0`: Placeholder (not in the design: how much room a released vehicle wants on its way to a parking spot), space units: the spot is one it drives to straight from the doorway without meeting the vehicles parked round the point, the lane there as wide as the vehicle and this much more on either side (`sim/producers/park.rs`, *Free*). (`crates/sim/src/tuning/production.rs`)

### Radar (1)

- A press that names both stations (Placeholder (not in the design: a command naming several casters), as the Shrine's): it scans from the first in id order that is ready, once. (`crates/sim/tests/radar/cooldown.rs`)

### Recruit gathering (1)

- Read for one patch, the patch facing the long side's middle tile gives three Recruits, one a lane, 3.42, 89% of three alone (3.84), and the patch at the end of a short side 3.36: the middle patch keeps within 3% of the end's. Placeholder (not in the design: the bounds are what strides give, below the full efficiency of `factions/cults/economy.md > Economy check`). (`crates/sim/tests/recruit_gathering/crowds.rs`)

### Repair (10)

- A kind with none of these has no terms, and isn't repaired. Placeholder (not in the design: a paid repair of a target bought with another resource): a repairer that pays pays in Space Crystals, so it doesn't repair a target whose price isn't in them (a Tunnel's is in Supplies, and only the Agent, which repairs it for free, repairs it). (`crates/sim/src/hp_restoration/repair.rs`)
- `price: Ratio`: The ratio of the price per HP that those that pay pay (`Effect::RepairPrice`). Placeholder (not in the design: repairers of one object at different prices per HP; no faction has two kinds that repair): the dearest of theirs. (`crates/sim/src/hp_restoration/repair.rs`)
- At a vehicle it closes in and follows it, as a Move to a unit does (`orders::travel::approach`, Follow), so that a vehicle that drives off takes its repairers along (`RepairWork::Follow`). Placeholder (not in the design: how a repairer keeps up with a vehicle): closing in as a melee attacker does is read as the Follow's proximity (`tuning::orders::Orders::proximity_su`); a Follow whose move fails ends the order, as a Move's. (`crates/sim/src/orders/repair.rs`)
- Those that repair it for free first, then those that pay (Placeholder (not in the design: free and paying repairers on one object), which no faction has yet: the Agent's free Tunnel is no one else's to repair). (`crates/sim/src/sim/repairs.rs`)
- The end (`factions/cults/units/recruit.md > Repair`): at full HP, the current Repair of every unit on the object ends; when its owner's bank can't pay for the next step, that of every unit that pays for it does, those still on their way included (Placeholder (not in the design: whether the repairers on their way stop too): the order ends for all who pay). (`crates/sim/src/sim/repairs.rs`)
- A Repair given while the bank is empty is taken, and ends as soon as it needs a crystal (Placeholder (not in the design: a Repair ordered with no crystals): the gate doesn't judge the bank, which may fill on the way). (`crates/sim/src/sim/repairs.rs`)
- A repairer in stasis does nothing, nor does any on a target in stasis, which neither regains nor pays, the order kept for afterwards (`crate::stasis`; the target's: Placeholder (not in the design)). (`crates/sim/src/sim/repairs.rs`)
- The ten crystals pay for 30 HP, a crystal every 3 HP; at the next crystal, which the bank can't pay, the Repairs end, the far Recruit's on its way included (Placeholder (not in the design: whether the repairers on their way stop too)), the Armory at 180 HP, the top of the last step paid, and the bank at 0. (`crates/sim/tests/repair/bank.rs`)
- A Repair given with no crystals: the gate takes it (Placeholder (not in the design: a Repair ordered with no crystals): it doesn't judge the bank, which may fill on the way), the two Recruits walk to the Armory, and their Repairs end as soon as one of them is at work, at the first crystal: nothing restored, nothing paid. (`crates/sim/tests/repair/bank.rs`)
- The Laser Turret is repaired, by the Agents, and regenerates nothing (Placeholder (not in the design: whether a turret, built from the ExpandMenu, regenerates as the expansions do): `factions/syndicate/units/agent.md > Repair` sets it apart from them). (`crates/sim/tests/repair/regeneration.rs`)

### Ruleset (1)

- `WIDEST_RECRUITMENT_AREA = 255`: The widest Recruitment Area, tiles a side (`RecruitmentDef::area`; the design's is 10): a bound on the tiles a Hall's claims look over (`crate::recruitment`). Placeholder (not in the design: a technical bound, the side of the largest map). (`crates/sim/src/ruleset/check.rs`)

### Sites (1)

- The side it walked in from is a designer placeholder (`factions/gdo/units/field_engineer.md > Building`, point 3). Placeholder (not in the design: how far out it lands, and where if that side is blocked). (`crates/sim/src/sim/sites.rs`)

### Sludge (1)

- The Vehicle Assembly trains it (W, with a Vault): without a Vault the Train is refused for it (`Reject::Requires`); with one, paid at the click (175), the Shadebringer comes into the game 640 frames (20 s) on inside the network (Syndicate vehicles go into the network), its Tunnel Space of 2 taken, and its tanks full and off (Placeholder (not in the design: a new Shadebringer's charges)). (`crates/sim/tests/sludge/building.rs`)

### Spells (2)

- `mirage_search_step_su = 8.0`: Placeholder (not in the design: how finely and how far a blocked illusion looks for its nearest free spot; `factions/cults/units/disciple.md > Spells > Mirage`): the spacing of the rings round the blocked spot that are searched, and of the points on each, space units (`Sim::cast_mirage`). (`crates/sim/src/tuning/spells.rs`)
- `mirage_search_radius_gu = 3.0`: Placeholder (as `mirage_search_step_su`): how far from the blocked spot the search goes, grid units. (`crates/sim/src/tuning/spells.rs`)

### Spells and energy (5)

- The area (`in_area`, `AbilityDef::area`): the Shrine's a circle round the point it is cast at ( on its edge too: Placeholder (not in the design)); Inspire's a circle round its caster (within 4 grid units of the vehicle), on its edge too, as the Shrine's; Suppress's an arc ahead of its caster's facing (`crate::suppress::in_arc`). (`crates/sim/src/buffs.rs`)
- Wherever the unit is: one inside a building keeps its buff, which goes on working there. Placeholder (not in the design: keeping the buff after leaving the area names no exception), as the energy's regeneration. (`crates/sim/src/buffs.rs`)
- Wherever the unit is: a unit inside a building (a Disciple in a Garrison) regenerates too. Placeholder (not in the design: the natural regeneration names no exception). (`crates/sim/src/energy.rs`)
- one of those has the energy it costs (`factions/cults/structures/shrine.md > Abilities`; a free ability, Scan's, costs none), else `Reject::NotEnoughEnergy`, and waits out no cooldown (`Object::cooldown`), else `Reject::CoolingDown`: the first such one in id order casts (each press casts from one caster: the client sends it to the one Shrine, Prayer-mobile or Radar Station of the ActiveGroup). Placeholder (not in the design: a command naming several casters) (`crates/sim/src/sim/casts.rs`)
- Placeholder (not in the design: the Disciple's energy regenerates naturally over time and names no exception): a Disciple inside a building, a Garrison (`factions/cults/structures/garrison.md`: it takes the Cults' infantry), regenerates as on the map, and comes out with what it gained inside. (`crates/sim/tests/energy/regeneration.rs`)

### Stasis (2)

- `systems/mechanics/hp_restoration.md > Archetype: Repair (by a repairer)`, a target in stasis (Placeholder (not in the design)): its repairer's order stays on, but restores and costs nothing; it is repaired again after. (`crates/sim/src/sim/stasis/tests/paused.rs`)
- No work on it: a repairer's repair of it restores and costs nothing, the repairer's order kept, so that it repairs once the stasis is over (`Sim::step_repairs`; Placeholder (not in the design)); a Healing area heals it no more (above). (`crates/sim/src/stasis.rs`)

### Suicide charge (1)

- `CONTACT_SU = MELEE_CONTACT_GU * SU_PER_GU`: How far apart, edge to edge, a charging unit and its target count as touching, space units. Placeholder (not in the design: the movement step may stop a unit a rounding error, or a ground unit a step, short of a building's wall): the melee contact gap (`MELEE_CONTACT_GU`). (`crates/sim/src/suicide_charge.rs`)

### Supply run (7)

- Not for a tower a map or a debug spawn puts in the game, which places the one object it names: Placeholder (not in the design: whether a Supply Tower a map places comes with its chopper). (`crates/sim/src/sim/supply_run.rs`)
- It counts toward its owner's Unit Control as any unit, and may take it past the cap: Placeholder (not in the design: a free chopper over the Unit Control cap). (`crates/sim/src/sim/supply_run.rs`)
- A tower keeps it when its chopper's attachment breaks, its deliveries waiting for an attached chopper again: Placeholder (not in the design: a schedule whose tower has no chopper attached any more). (`crates/sim/src/sim/supply_run.rs`)
- One chopper at a time flies to that SDS: none leaves while one of them has a Pick Up Supplies there (one player's: Placeholder (not in the design: whether two players' schedules on one station wait for each other), they don't). (`crates/sim/src/sim/supply_run.rs`)
- One whose tower has another chopper attached by then (two ordered to it in one tick, the lower id first) ends its order: Placeholder (not in the design: an Attach to a tower that another chopper attached to meanwhile). (`crates/sim/src/sim/supply_run.rs`)
- Each chopper flying to a spot (`orders::supply_run`), spot by spot in id order, flies on to it, and lands on it once it has come to rest over it (`Air::landing_reach_su`) and holds it: a spot is held by the chopper on it, landing, down or rising off it, else by the chopper flying to it that is nearest it (the lower id of two as near), and a tower's by its attached chopper alone (`factions/gdo/economy.md > SupplyTower > Landing and Attachment`; a Drop Off or an Attach to a tower that another chopper is attached to ends: Placeholder (not in the design: a drop-off under way when another chopper attaches to the tower)). (`crates/sim/src/sim/supply_run.rs`)
- The spots (`spot`): a tower has one, its def's (`SupplyTowerDef::spot_offset_su`; `factions/gdo/economy.md > SupplyTower > SupplyTowerInstanceState`), and so has a station, its centre (Placeholder (not in the design: where on a Supply Delivery Station a chopper lands, and how many at once): one at a time, at its centre). (`crates/sim/src/supply_run.rs`)

### Suppress (3)

- A unit already suppressed has it restarted by a recast: Placeholder (not in the design), as Inspire's recast restarts the duration. (`crates/sim/src/suppress.rs`)
- The arc (`in_arc`): from the vehicle's centre, where the last tick left it, along the direction to the point, 45° to each side, bounds included, out to 5 grid units from its centre, the edge included: Placeholder (not in the design: the bounds), as a turret's arc (`combat::turret`) and the Shrine's circle (`crate::buffs`). (`crates/sim/src/suppress.rs`)
- An attack under way as it is suppressed: Placeholder (not in the design: an Aiming cancelled or paused, and a Firing that has begun): an aim is cancelled, as a new command cancels one (`systems/combat.md > Aiming`), and a shot being fired, a Cooldown and a reload under way run on to their ends (Firing and Cooldown are not interruptible, `systems/combat.md > AttackPhase`; a reload keeps counting): the hit of a Firing under way lands. (`crates/sim/src/suppress.rs`)

### Testing (1)

- How far off its anchor a teleported unit may arrive, space units: the nearest spot where it fits, in a crowd. Placeholder (not in the design: "beside" bounds no distance). (`crates/sim/src/testing/invariants/anchors.rs`)

### Tether (1)

- Falling is instant: the drone leaves the game in the tick its end comes, with a `SimEvent::DroneFell` saying why and a `SimEvent::Died`, before phase 5e, so it attacks nothing then. Placeholder (not in the design: which end comes first when two come in one tick): the order above. (`crates/sim/src/tether.rs`)

### Thrust (3)

- A thrust that starts during another's burst waits for it, its charge unspent. Placeholder (not in the design: a queued thrust at the point the unit stands on as it starts): one at a point inside its Silhouette ends at once, without a burst, its charge unspent. (`crates/sim/src/thrust/tests.rs`)
- A queued thrust whose point the unit stands on as it starts ends at once, its charge unspent: Placeholder (not in the design: a queued thrust at the point the unit stands on as it starts). (`crates/sim/src/thrust.rs`)
- Placeholder (not in the design: a queued thrust at the point the unit stands on as it starts). (`crates/sim/src/thrust.rs`)

## The client (`crates/game`)

### Aircraft (1)

- `SHADOW_ALPHA = 0.35`: A shadow's darkness: black at this alpha. Placeholder (not in the design). (`crates/game/src/object_render/flight.rs`)

### Blight view (1)

- A sickly yellow-green with a darker rim, every rim drawn first and every body over them, so that the cells of a patch show as one field with one outline round it, and round each cleaned track. Placeholder (not in the design: the patch's look). (`crates/game/src/blight_view.rs`)

### Combat (30)

- Its look is Placeholder (not in the design: the anchor's look). (`crates/game/src/combat_effects/anchors.rs`)
- A bomb is a projectile whose attack falls a fixed time (`sc_sim::defs::units::AttackAttrs::fall_ticks`). Placeholder (not in the design: the art pass): the look. (`crates/game/src/combat_effects/bomb_marks.rs`)
- `srgba(0.75, 0.95, 1.0, 0.85)`: The outline's colour: Placeholder (not in the design: the art direction), a pale cyan. (`crates/game/src/combat_effects/burrowing.rs`)
- Both are Placeholder (not in the design: the disable's look), distinct from the stasis shell's cyan and from the beams. (`crates/game/src/combat_effects/disables.rs`)
- A disabled vehicle's owner also sees its timer under the ring, a short bar as long as the seconds it stays disabled over `TIMER_FULL_SECONDS`, full beyond (`systems/mechanics/disabled.md > Shown`), drawn as the blight mark's (`super::buffs::timer_bar`). Placeholder (not in the design: the timer's look and its full bar's seconds). (`crates/game/src/combat_effects/disables.rs`)
- `srgb(0.72, 0.45, 1.0)`: An energy bar's fill: Placeholder (not in the design: the art direction), a violet, apart from the HP bar's green, yellow and red and the shield bar's blue. (`crates/game/src/combat_effects/draw.rs`)
- `srgb(1.0, 0.68, 0.15)`: An ammo pip's fill, a round left: Placeholder (not in the design: the art direction), an amber, apart from the bars' colours; a spent round's pip is its dark frame alone. (`crates/game/src/combat_effects/draw.rs`)
- `rgb(0.55, 0.50, 0.16)`: The tank bar's fill: Placeholder (not in the design: the art direction), the sludge's olive brown (`crate::patches_view`); while a toggle is on, lightened by `TANK_ON_LIGHTEN`. (`crates/game/src/combat_effects/draw.rs`)
- `srgb(1.0, 0.55, 0.1)`: A carried Supply's pip's fill: Placeholder (not in the design: the art direction), a teal, apart from the bars' colours and the ammo's amber. (`crates/game/src/combat_effects/draw.rs`)
- `srgb(1.0, 0.55, 0.1)`: The fill of a set-off mine's fuse bar. Placeholder (not in the design: the art direction). (`crates/game/src/combat_effects/draw.rs`)
- `srgb(0.75, 0.62, 0.40)`: The fill of a burrowing or surfacing unit's progress bar. Placeholder (not in the design: the art direction). (`crates/game/src/combat_effects/draw.rs`)
- `srgb(0.93, 0.91, 0.80)`: A passenger pip's fill, a place taken aboard a carrier: Placeholder (not in the design: the art direction), a pale ivory, apart from the bars' colours and the ammo's amber; a free place's pip is its dark frame alone. (`crates/game/src/combat_effects/draw.rs`)
- `srgb(0.35, 0.95, 1.0)`: The Charged mark over a Hangar carrier's passenger pip, a bright cyan strip along its top edge, a third of its height: Placeholder (not in the design: the art direction). (`crates/game/src/combat_effects/draw.rs`)
- Each lock has its own, several on one target drawn over each other. Placeholder (not in the design: who sees a lock, and its look): only the unit's owner, whose order the lock is. (`crates/game/src/combat_effects/locks.rs`)
- `ARC = 0.25`: How high the arc of a projectile rises halfway, as a share of its path's length. Placeholder (not in the design): a lob, so that a grenade reads as thrown. (`crates/game/src/combat_effects/projectiles.rs`)
- `BALLISTIC_PEAK = 192.0`: How high the Hand of Heaven's missile rises halfway along its parabola, su, at every distance: its flight takes the same time however far it goes. Placeholder (not in the design): 3 grid units. (`crates/game/src/combat_effects/projectiles.rs`)
- Placeholder (not in the design: the art direction): a pale cyan ring, its brightness pulsing a few times a second; at a Refract's cast, at its brightest, fading out. (`crates/game/src/combat_effects/shimmers.rs`)
- `REFRACT_SHIMMER_TICKS = secs(0.5)`: The ticks a Refract's cast shimmers, from its cast. Placeholder (not in the design: the shimmer's time). (`crates/game/src/combat_effects/shimmers.rs`)
- The shell is the design's, its colour and size Placeholder (not in the design: the shell's look); the ring's look and who sees it are Placeholder (not in the design: the field's look, who sees it). (`crates/game/src/combat_effects/stasis_looks.rs`)
- The shell is the design's, its colour and size Placeholder (not in the design: the shell's look); the ring's look and who sees it are Placeholder (not in the design: the field's look, who sees it). (`crates/game/src/combat_effects/stasis_looks.rs`)
- A tracer's glow and a projectile's body are in the colour of their shooter's owner, even one the viewer doesn't see (`core/vision.md > Attacks from outside vision`). Placeholder (the art): the look. (`crates/game/src/combat_effects.rs`)
- `ammo: Option<(u32, u32)>`: An aircraft's ammo, the rounds it has left and the most it carries (`sc_sim::aircraft`): a Hornet's missiles (`factions/gdo/units/hornet.md > AttackAttributes`), shown as pips under its bars, one a round. Placeholder (not in the design: the art direction). (`crates/game/src/combat_effects.rs`)
- `tank: Option<(f32, bool)>`: Shown as a bar under the others, brighter while a toggle is on. Placeholder (not in the design: the art direction). (`crates/game/src/combat_effects.rs`)
- `supplies: Option<u32>`: The Supplies a Supply Chopper carries, if any (`sc_sim::supply_run::carried`; `factions/gdo/units/skyhauler.md > SkyhaulerInstanceState`), shown as pips under its bars, one a Supply, at most `SUPPLY_PIPS`. Placeholder (not in the design: the art direction). (`crates/game/src/combat_effects.rs`)
- `passengers: Option<(u32, u32)>`: A carrier's places taken and its capacity (`sc_sim::carry`, `Sim::room`): the Subterranean Transport's passengers of its 4 (`factions/syndicate/units/subterranean_transport.md > Placeholder stats`), shown to its owner as pips over its bars, one a place (`systems/mechanics/carrying.md > Passengers`). Placeholder (not in the design: the art direction). (`crates/game/src/combat_effects.rs`)
- `aboard: Option<Aboard>`: A Hangar carrier's passengers, each shown in its pip with its health (`Aboard`), with its `passengers`, to whom those show (`factions/colonists/units/carrier.md > Charging`). Placeholder (not in the design: the art direction). (`crates/game/src/combat_effects.rs`)
- `fuse_left: Option<f32>`: A set-off mine's fuse left, the share of its delay still to burn (`sc_sim::combat::mines`, `factions/gdo/units/twister.md > Mines`), shown to the mine's owner alone as a bar under it. Placeholder (not in the design: the art direction). (`crates/game/src/combat_effects.rs`)
- `burrow_done: Option<f32>`: A unit burrowing or surfacing, the share of that done (`burrowing::burrow_done`), shown as a bar under the others to whoever sees the unit (`factions/syndicate/units/subterranean_transport.md > Looks`). Placeholder (not in the design: the art direction). (`crates/game/src/combat_effects.rs`)
- An object with an energy pool has its energy bar with its HP bar: Placeholder (not in the design, which says nothing of energy's display), so shown when the HP bar is, energy short of its maximum not counting as damage. (`crates/game/src/combat_effects.rs`)
- A crush is a death, marked as any other (Placeholder (not in the design: no look of its own)). (`crates/game/src/combat_effects.rs`)

### Commands and panels (12)

- Draws the wedge of a direction cast of `ability` from the caster at `from` toward the pointer at `to`, at `z`: a faint fill and its edges, in the Cast pink while a click there casts it (`valid`), else grey. Placeholder (not in the design: the look of the wedge while awaiting). (`crates/game/src/command_ui/indicators/cast.rs`)
- The scheduled stations of the selected Supply Towers (`factions/gdo/economy.md > SupplyTower > Scheduled Deliveries`): Placeholder (not in the design: `systems/controls/hud.md > CommandIndicators > Indicator assignments` has no row for a schedule), shown as a rally point is (`super::rally`): the Gather marker on the station, where the Tower's chopper picks up (`GatheringMarker::Gather`, the marker of an Agent's Gather there), with a line from the Tower's footprint to it, in the marker's colour. (`crates/game/src/command_ui/indicators/schedule.rs`)
- Schedules (`schedule`): each selected Supply Tower's scheduled station, the Gather marker on it with a line from the Tower, as a rally point shows: Placeholder (not in the design: whether and how a schedule shows). (`crates/game/src/command_ui/indicators.rs`)
- So is a Disciple's Shroud, an order (`sc_sim::OrderKind::Shroud`), which Shift queues behind the Disciple's others: Placeholder (not in the design: Shift's meaning for a spell), as for any unit order (`systems/controls/commands.md > Unit Command`). (`crates/game/src/command_ui/interface/commands/flow.rs`)
- A Shrine's cast is no order but a command of a structure, which has no order queue: a Shift-click casts it like a plain click and ends the targeting, as a rally point's (Placeholder (not in the design: Shift's meaning for a cast)). (`crates/game/src/command_ui/interface/commands/flow.rs`)
- A Supply Chopper's three supply commands are orders (`sc_sim::OrderKind::PickUpSupplies` and the next two), which Shift queues (`factions/gdo/units/skyhauler.md > Unit Transport`); a Supply Tower's Schedule Deliveries is a command of a structure, which has no order queue (`sc_sim::Command::Schedule`): a Shift-click sets it and ends the targeting like a plain click, as a rally point's (Placeholder (not in the design: Shift's meaning for a schedule)). (`crates/game/src/command_ui/interface/commands/flow.rs`)
- `pool: [u32; 4]`: The free units of each kind in the active pool building (`Sim::pool_counts`, by `RecruitKind as usize`): those no order reserves; the staff of each kind in the ActiveGroup's Temples, which each let one out (`sc_sim::HoldCommand::ReleaseOne`; Placeholder (not in the design: several Temples' counts are their sum)); none while the ActiveGroup is neither. (`crates/game/src/command_ui/interface/conditions.rs`)
- A Shrine's cast (`factions/cults/structures/shrine.md > Placeholder stats`), over a point the player sees now, while Q or W awaits it: Placeholder (not in the design's Types), a look of its own (`crate::command_ui::cursor`), with the ability's circle on the ground around the point (`crate::command_ui::indicators::cast`). (`crates/game/src/command_ui/resolution/pointer.rs`)
- A Laser Battery's Relay, over a Prism it can relay to, while C awaits its target (`systems/controls/hud.md > PointerDisplayType > Types`): Placeholder (not in the design: the art pass), a look of its own (`crate::command_ui::cursor`). (`crates/game/src/command_ui/resolution/pointer.rs`)
- An aircraft's right-click on an own Airfield, a Rebase onto another or a Return to Base onto its own (`systems/mechanics/aircraft_landing.md > Assigned base`), shows Enter: Placeholder (not in the design: `systems/controls/hud.md > Types` has no row for it; the aircraft flies there to land, as a unit goes into what it enters); and so does a Supply Chopper's Attach to Tower, the same placeholder, its Pick Up Supplies GatherResources and its Drop Off Supplies ReturnResources, an Agent's on a station and at its Tunnel (placeholders: no row names them). (`crates/game/src/command_ui/resolution/pointer.rs`)
- A targeted unit cast shows Attack: Placeholder (not in the design: no row names it; a cast picks its unit as an Attack does). (`crates/game/src/command_ui/resolution/pointer.rs`)
- A click over a unit casts on the ground under it: Placeholder (not in the design: a point is read as the ground under the cursor, whatever stands there). (`crates/game/src/command_ui/resolution.rs`)

### Construction and placement (7)

- their own Halls not completed yet (under construction and placed ghosts), in their order of placement: the sites in the order they started, before the ghosts in the order they were placed (`sc_sim::PendingBuild::group`). Placeholder (not in the design: the sim keeps no time of placement for a site, so the sites, already started, rank before every ghost still pending). Without Shift, the click replaces the orders of the Recruits placing, whose ghosts then don't count, as in their placement check (`sc_sim::Sim::group_build_check`). (`crates/game/src/placement/recruitment_areas.rs`)
- The look, Placeholder (the art), its colours and z in one place (below), consistent with the Tunnel Area display's: the tiles tinted on the terrain's surface, by what the preview finds on them, within the area's outline; a selected Hall's claimed tiles in a selected Tunnel's violet, outlined; not on the tiles the player hasn't explored, which stay black (`core/vision.md > Unexplored`), nor off the map. (`crates/game/src/placement/recruitment_areas.rs`)
- `srgba(0.25, 0.95, 0.35, 0.26)`: The tints of the previewed area's tiles (Placeholder (not in the design)): those the Hall would claim green, as a valid ghost area; those an own completed Hall has in a selected Tunnel's violet (`OWN_FILL`), brighter; those an own Hall not completed yet has in the lingering ghosts' blue (`super::lingering`); those another player's Hall has red, as a Tunnel ring's blocked cells (`BLOCKED_FILL`); the non-Recruitable ones dark. (`crates/game/src/placement/recruitment_areas.rs`)
- `LABEL_Z = -1.0`: The Effectiveness label (Placeholder (not in the design: where and how the Effectiveness shows)): its z over the overlays' band base (the ghost's letters', `super::ghost`), its text height in space units, its colour, and how far north of the footprint its centre stands, in tiles (or south of it, at the map's north edge: `label_ground`). (`crates/game/src/placement/recruitment_areas.rs`)
- The Effectiveness label's text. Placeholder (not in the design: it asks for the Effectiveness in %, not the wording; the InfoPanel's, `activity::recruitment`, without the tiles). (`crates/game/src/placement/recruitment_areas.rs`)
- The Halls the player of `sight` knows of, as the preview of their Hall placed counts them, in the order they claim (module docs): their own completed ones; the other players' completed ones they see or remember; then their own sites, and their pending Builds of a Hall but those the Recruits `replaced` alone hold (`Sim::pending_without`). Placeholder (not in the design: what the player knows doesn't say when another player's Hall was completed): another player's Hall ranks as completed at the start, the tie rule then splitting its tiles with an own Hall's by distance (as two starting Halls really do); which of the two has them only shows whose they are, not how many the Hall placed would get. (`crates/game/src/placement/recruitment_areas.rs`)
- The point of the ground under the Effectiveness label of a Hall's ghost on `footprint` (space units): north of the footprint, between it and the area's edge; south of it, as far, where that point would be off the map, which the view never shows (the camera stays over the map, `crate::camera`): a Hall flush against the north edge or a tile from it, which may be placed. Placeholder (not in the design: where the Effectiveness shows), as `LABEL_NORTH_GU`. (`crates/game/src/placement/recruitment_areas.rs`)

### Drawing (10)

- a portal's energy doorway (`ExitRule::Centre`): portals don't use exit sides (`core/entities.md > Exit Doorway`), their units leaving the centre through an open side (`factions/colonists/structures/README.md > Portal Exits (energy doorway)`): out, at the middle of each open side. Placeholder (not in the design: where a portal's arrows stand, its doorway being at the centre) (`crates/game/src/door_arrows.rs`)
- the Airstrip's runway (`ExitRule::Runway`; `factions/cults/structures/airstrip.md > Placeholder stats`): in at B, its entrance, out at C, the end its aircraft take off toward, which is also the doorway its Recruits leave by, on the ground (`exit_rule`: the holder's exit). Placeholder (not in the design: an aircraft takes off along the whole runway, not through a doorway; the arrow out at C reads its way off the runway, as the portals' arrows read their open sides) (`crates/game/src/door_arrows.rs`)
- A square footprint's slots are the same however it is turned, so the pads need only its type. Placeholder (not in the design: the pads' look, until the art direction). (`crates/game/src/object_render/pads.rs`)
- Placeholder (not in the design: the look of a falling passenger): a pale half-disc canopy over the unit's box with two cords down to it, a child of the visual of every light infantry unit (what a Pilgrim carries), shown only while the unit falls. (`crates/game/src/object_render/parachute.rs`)
- Placeholder (not in the design: the art direction): a pale translucent ellipse with a fainter rim, swelling and shrinking a little, in the blending material of the underground outlines. (`crates/game/src/object_render/refraction.rs`)
- Drawn alike at both ends, so that it needs only the footprint as placed: which end is B and which C, the door arrows show (`crate::door_arrows`). Placeholder (not in the design: the runway's look, until the art direction). (`crates/game/src/object_render/runway.rs`)
- The size a body is drawn at: whole, but for a unit that unfolds after its rise out of an air exit door (`sc_sim::Mover::unfold`, `factions/syndicate/units/prism.md > Launch`), which grows from `UNFOLD_FROM` of its size to all of it as the unfold is done. Placeholder (not in the design: the art direction): a scaling stands for the unfolding. (`crates/game/src/object_render/systems.rs`)
- `UNFOLD_FROM = 0.5`: How much of its size an unfolding unit starts at. Placeholder (not in the design). (`crates/game/src/object_render/systems.rs`)
- A burrowed unit's visual: the outline of its body's extents (a turned square's, its diamond), drawn in the blending material (`structures::underground_material`). Placeholder (not in the design: the art direction) (`factions/syndicate/units/subterranean_transport.md > Looks`). (`crates/game/src/object_render/units.rs`)
- The colour of an illusion of the local player's (`MeshKey::illusion`), from its owner's `color`: most of the way to a pale lilac, a washed-out Disciple. Placeholder (not in the design, which says only that illusions look different on the screen, `factions/cults/units/disciple.md > Spells > Mirage`; the art direction). (`crates/game/src/object_render.rs`)

### Feedback (14)

- `SUPPRESSED_TEXT = "Cannot cast while suppressed"`: The message of a cast whose casters are all suppressed (`Reject::Suppressed`, `sc_sim::suppress`). Placeholder (not in the design: the wording). (`crates/game/src/command_ui/feedback.rs`)
- `CANNOT_MOVE_TEXT = "Cannot move while deployed"`: The message of an order that would move units of a type that can't move (`Reject::CannotMove`; `factions/gdo/units/artillery_rig.md > Modes`), and of such an order a deploy dropped (`SimEvent::OrderDropped`). Placeholder (not in the design: the wording). (`crates/game/src/command_ui/feedback.rs`)
- `DEPLOYING_TEXT = "Still switching modes"`: The message of a Deploy or an Undeploy while every one of its units deploys already (`Reject::Deploying`; `factions/gdo/units/artillery_rig.md > Modes`). Placeholder (not in the design: the wording). (`crates/game/src/command_ui/feedback.rs`)
- `INVALID_CAST_TARGET_TEXT = "Invalid target"`: The message of a targeted unit cast on a unit it doesn't take, and of such a queued cast dropped at its turn (`Reject::InvalidCastTarget`; `systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast`). Placeholder (not in the design: the wording). (`crates/game/src/command_ui/feedback.rs`)
- `AT_AIR_DOOR_TEXT = "Cannot cast at an air door"`: The message of a cast only castable in flight while its aircraft descends into an air entry door or rises out of an air exit door (`Reject::AtAirDoor`; `systems/mechanics/refract.md > Rules`). Placeholder (not in the design: the wording). (`crates/game/src/command_ui/feedback.rs`)
- A cast the gate would take now failed for what it doesn't judge (a Suppress whose point its caster couldn't turn within its CastArc, `sc_sim::orders::cast_toward`): `CANNOT_DO_TEXT`. Placeholder (not in the design: the message of a failure no press refuses). (`crates/game/src/command_ui/feedback.rs`)
- `flash_ticks = secs(0.5)`: How long the flash of a given order lasts, ticks (`crate::command_ui::indicators`). Placeholder (not in the design): half a second. (`crates/game/src/tuning/feedback.rs`)
- `feedback_ticks = secs(2.0)`: How long a refused command's message shows, ticks (2 s; `crate::command_ui::feedback`). Placeholder (not in the design): the design says "short". (`crates/game/src/tuning/feedback.rs`)
- `tracer_ticks = secs(0.3125)`: How long a tracer shows, ticks (`crate::combat_effects`). Placeholder (not in the design) until the art direction. (`crates/game/src/tuning/feedback.rs`)
- `death_marker_ticks = secs(2.5)`: How long a death marker shows, ticks (`crate::combat_effects`). Placeholder (not in the design) until the art direction. (`crates/game/src/tuning/feedback.rs`)
- `blast_ticks = secs(0.75)`: How long a blast's ring shows, ticks (`crate::combat_effects::blasts`). Placeholder (not in the design) until the art direction. (`crates/game/src/tuning/feedback.rs`)
- `notice_ticks = secs(5.0)`: How long a HUD notice shows, ticks (5 s; `crate::hud::notices`). Placeholder (not in the design). (`crates/game/src/tuning/feedback.rs`)
- `cast_ticks = secs(1.0)`: How long a cast shows, ticks: a second (`crate::combat_effects::casts`). Placeholder (not in the design) until the art direction. (`crates/game/src/tuning/feedback.rs`)
- `refusal_ticks = secs(6.0)`: How long a data directory's refusal shows in the feedback line, ticks (6 s; `crate::data`, `crate::command_ui::feedback`). Placeholder (not in the design): long enough to read a file's path and a member's. (`crates/game/src/tuning/feedback.rs`)

### Input (7)

- `drag_threshold_px = 4.0`: A press that moves further than this from where it went down (logical pixels) is a drag, which makes `InputAction::Select` a box instead of a click (`crate::input`). Placeholder (not in the design): a few pixels, like desktop drags. (`crates/game/src/tuning/input.rs`)
- `double_click_seconds = 0.4`: Two clicks of the same action within this many seconds (from press to press) are a double-click (`systems/controls/selection.md > MapClickSelection`). Placeholder (not in the design): the design gives no time. (`crates/game/src/tuning/input.rs`)
- `double_click_distance_px = 6.0`: ... and when the second is at most this far from the first (logical pixels). Placeholder (not in the design). (`crates/game/src/tuning/input.rs`)
- `double_tap_seconds = 0.4`: Two presses of the same chord within this many seconds are a double tap (`systems/controls/selection.md > ControlGroups > Default keys`). Placeholder (not in the design): the design gives no time; a double-click's. (`crates/game/src/tuning/input.rs`)
- `pick_slop_su = 4.0`: A click this close to an object's drawn box (space units) still picks it (`crate::selection`). Placeholder (not in the design): a few pixels, so small units stay easy to click. (`crates/game/src/tuning/input.rs`)
- `marker_grab_radius_gu = 0.5`: How close (in tiles) a click must be to a camera start marker in the map editor to grab it. Placeholder (not in the design): half a tile. (`crates/game/src/tuning/input.rs`)
- `pixels_per_line = 40.0`: Wheels that report pixels instead of lines: this many pixels count as one line (`crate::input`). Placeholder (not in the design). (`crates/game/src/tuning/input.rs`)

### Look (10)

- `cloud_alpha = 100`: The Shroud's haze, its opacity out of 255 (`crate::shroud_view`): under half opaque, so that the units under it show. Placeholder (not in the design). (`crates/game/src/tuning/look.rs`)
- `smoke_alpha = 80`: The Shadebringer's smoke haze, its opacity out of 255 (`crate::patches_view`): light, so that its owner's units in it show. Placeholder (the art pass). (`crates/game/src/tuning/look.rs`)
- `cloud_flash_alpha = 170.0`: A release's flash over a cloud, its opacity out of 255 as it starts, under which the units still show (`crate::shroud_view`). Placeholder (not in the design). (`crates/game/src/tuning/look.rs`)
- `release_ticks = secs(0.375)`: How long a release flashes, fading, ticks (`crate::shroud_view`). Placeholder (not in the design). (`crates/game/src/tuning/look.rs`)
- `bar_gap = 9.0`: How far over the corners of a unit's silhouette (clear of a selection ring, which lies 7 su outside them: `crate::selection::markers`), or over a tile-based object's footprint, its HP bar lies, su (`crate::combat_effects`). Placeholder (not in the design). (`crates/game/src/tuning/look.rs`)
- `bar_min_width = 24.0`: The narrowest bar, su (`crate::combat_effects`). Placeholder (not in the design). (`crates/game/src/tuning/look.rs`)
- `flight_lift_levels = 3.0`: How high an air unit's body is drawn above the ground under it, in terrain levels: its shadow's offset down the screen (`crate::coords::lift`: 16 su a level, so 48 su, more than a Sparrow's own height; `crate::object_render::flight`). Placeholder (not in the design). (`crates/game/src/tuning/look.rs`)
- `lift_off_su = 128.0`: How far before its run's end an aircraft on its takeoff run leaves the runway, su: 2 grid units, about half the Airstrip's runway (4 grid units long), so that a Sparrow rolls along its first half and rises along the rest (`crate::object_render::flight`). Placeholder (not in the design). (`crates/game/src/tuning/look.rs`)
- `sludge_fade_ticks = secs(2.0)`: How long a patch of sludge shrinks before it goes, ticks: its last 2 s, as long as a unit stays slowed after it leaves one (`crate::patches_view`). Placeholder (not in the design). (`crates/game/src/tuning/look.rs`)
- `sprite_shadow_alpha = 0.35`: A sprite-drawn unit's ground shadow, its opacity from 0 to 1 (`crate::sprites`), the Art Director's to tune (`artifacts/director/art/contract.md > The sprites`). Placeholder (not in the design: the Art Director's choice). (`crates/game/src/tuning/look.rs`)

### Orders (7)

- A targeted unit cast, on its unit (`systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast`). Placeholder (not in the design: its indicator and pointer), a Move's to an object. (`crates/game/src/command_ui/orders.rs`)
- Its point is marked as a Move's. Placeholder (not in the design: its indicator). (`crates/game/src/command_ui/orders.rs`)
- An anchor's launch toward a point (`systems/mechanics/anchored_teleport.md`). Placeholder (not in the design: its indicator and pointer), a Move's at a point. (`crates/game/src/command_ui/orders.rs`)
- No row for a Landing carrier's Load or targeted Unload All either: an Enter's and a Move's, indicator and pointer (Placeholder (not in the design: `systems/controls/hud.md > Types` has no row for them)). (`crates/game/src/command_ui/orders.rs`)
- No row for a Hangar carrier's Launch Talons: an Attack's indicator and pointer at its target (Placeholder (not in the design: `systems/controls/hud.md > Types` has no row for it)). (`crates/game/src/command_ui/orders.rs`)
- A Prism's thrust toward a point (`sc_sim::thrust`): Placeholder (not in the design: `systems/controls/hud.md > Indicator assignments` and `systems/controls/hud.md > Types` have no row for it), a Location, the Move's, and Move. (`crates/game/src/command_ui/orders.rs`)
- A Seeker's or a Sparrow's Last Resort (`sc_sim::suicide_charge`), an order on an object as an Attack: the Attack's indicator and pointer (Placeholder (not in the design: `systems/controls/hud.md > Indicator assignments` has no row for it)). (`crates/game/src/command_ui/orders.rs`)

### Patches view (1)

- The sim's rule that smoke blocks sight is the fog's, not this layer's. Placeholder (the art pass: the haze's colour and look). (`crates/game/src/patches_view.rs`)

### Replay (2)

- `KEEP_INTERVAL = secs(16.0)`: Ticks between two kept states, 16 s: a multiple of the checkpoints' interval (`sc_sim::replay::CHECKPOINT_INTERVAL`), so a kept state is a verified one. Placeholder (not in the design: a clone of a computer-against-computer game of up to about 130 objects measured at about 300 KB, so a 60-minute game's 225 states take about 70 MB, under 200 MB with room for larger games; the test build steps 10 to 25 ticks a millisecond, so a jump steps at most about 50 ms past its kept state). (`crates/game/src/replay/seek.rs`)
- `from_millis(40)`: The longest a frame steps a seek, unless it is the frame's first step: the window keeps drawing meanwhile. Placeholder (not in the design: a frame at 20 per second). (`crates/game/src/replay/seek.rs`)

### Shroud view (1)

- A violet ring just outside the unit's silhouette, which swells and settles once a second by the sim's ticks plus the render alpha, so that a QA screenshot of a tick shows it alike. Placeholder (not in the design: the animation's look): the Disciple had no channelling animation of its own before its illusions needed one to mirror. (`crates/game/src/shroud_view/stance.rs`)

### Spells and energy (3)

- Every player who sees the unit sees them, as its bars: Placeholder (not in the design: who sees a buff, and its look). (`crates/game/src/combat_effects/buffs.rs`)
- A poisoned object (`sc_sim::Object::blight`), a building too, shows a blight mark after its buffs' (`BlightMark`): a blot in the blight's yellow-green (`crate::blight_view`), seen by every player who sees the object; its owner also sees its timer, a short bar under the mark, as long as the seconds it has left over `TIMER_FULL_SECONDS`, full beyond (`systems/mechanics/blight.md > Poisoned`). Placeholder (not in the design: the mark's look, and the timer's). (`crates/game/src/combat_effects/buffs.rs`)
- The Sonic Grenade's burst (`AbilityArea::Thrown`, cast where it lands) is a pink ring of its circle over a faint disc, as Inspire's (`factions/syndicate/units/guard.md > Sonic Grenade (ability)`). Placeholder (not in the design: the casts' look). (`crates/game/src/combat_effects/casts.rs`)

### The HUD (8)

- The ammo of the units that carry it (`systems/controls/hud.md > Ammo display`), shown to their owner alone: the InfoPanel's ammo line (`ammo_line`) and, while several objects are selected, a row of pips under each portrait (`spawn_pips`, from `portrait_ammo`). Placeholder (not in the design: the art pass): the pips' look, which is the pips on the unit's (`crate::combat_effects`), and the payloads' names (`payload_name`). (`crates/game/src/hud/ammo.rs`)
- What a unit of `kind` drops or fires, for its ammo line. Placeholder (not in the design: no name is given): by kind. (`crates/game/src/hud/ammo.rs`)
- Another's occupants, the Garrison's, each kind it takes in that is inside, in the order it lists them (`sc_sim::defs::HoldsDef::accepts`), with how many: Placeholder (not in the design: the Garrison has no InstanceState). (`crates/game/src/hud/info_panel/activity.rs`)
- A tech building's staff (`holding::staffed`, the Temple's), those inside that aren't on their way out (`Sim::staff`), of its capacity, in place of everyone inside, and of each kind, as its A/S/D/F count them: Placeholder (not in the design: the Temple has no InstanceState). (`crates/game/src/hud/info_panel/activity.rs`)
- An object that has Shields (the Colonists', `systems/combat.md > Shields > Display`) shows them on the line after its HP, `Shields a / b`; one that has an energy pool (a Disciple, `factions/cults/units/disciple.md > Energy`) its energy on the line after those, `Energy a / b`, rounded down, so that a spell's threshold is met when the line says it is (`Battery a / b` for a Laser Battery's charge). Placeholder (not in the design: shown as the Shields are, to every player who sees the object). (`crates/game/src/hud/info_panel.rs`)
- What one of the local player's own units that deploys into `into` shows (`sc_sim::vehicle_deploy::under_way`; `factions/gdo/units/artillery_rig.md > Modes`): `Deploying: 50%` into a type that can't move, `Undeploying: 50%` into one that can (`sc_sim::vehicle_deploy::immobile`), its progress in whole percent rounded down, 100% only once complete. Placeholder (not in the design: what a deploying unit's panel shows), only its owner seeing it, as a worker's load. (`crates/game/src/hud/info_panel.rs`)
- What one of the local player's own buildings under upgrade in place to `to` shows (`sc_sim::Object::stage_upgrade`; `factions/colonists/structures/README.md > Portal Upgrade Line > Upgrading a portal`): `Upgrading to Heavy Portal: 50%`, its progress in whole percent rounded down. Placeholder (not in the design: what an upgrading building's panel shows), shown as a deploy's is. (`crates/game/src/hud/info_panel.rs`)
- What pings (`take_alerts`): a `SimEvent::Hit` of the frame on an object of the player the minimap shows, as that player perceives the frame's events (`crate::viewer_events`: the owner always perceives a hit on their own object). Placeholder (not in the design: it says taking damage alone): whoever's the attack, an ally's or the player's own included; and placeholder (likewise): a hit that only takes Shields counts too. (`crates/game/src/hud/minimap/alerts.rs`)

### The camera (5)

- `pan_speed_gu_per_second = 24.0`: How fast the arrow keys and the screen edge pan the view, GridUnits per second (`crate::camera`). Placeholder (not in the design) until the pan inputs and speed are settled. (`crates/game/src/tuning/camera.rs`)
- `min_zoom = 0.5`: The map editor's closest zoom: half the game's view (`crate::editor::view`). Placeholder (not in the design). (`crates/game/src/tuning/camera.rs`)
- `fit_margin = 1.04`: Room around the map when the editor's view is zoomed to fit it: 4% (`crate::editor::view`). Placeholder (not in the design). (`crates/game/src/tuning/camera.rs`)
- `max_zoom_past_fit = 1.5`: How much further out than "fit" the editor's view may zoom: half as far again (`crate::editor::view`). Placeholder (not in the design). (`crates/game/src/tuning/camera.rs`)
- `zoom_per_line = 0.85`: The editor's zoom per wheel line: one line up shows this fraction of the map shown before (`crate::editor`). Placeholder (not in the design). (`crates/game/src/tuning/camera.rs`)

### The map editor (9)

- `HP_PER_LINE = 5`: How many survivors' HP a line of the results gives before the next line goes on. Placeholder (not in the design: it keeps a line within the end panel's width). (`crates/game/src/editor/arena/after.rs`)
- Side 1 against an attack-moving AI. Placeholder (not in the design: the design has the player choose both). (`crates/game/src/editor/arena/fight.rs`)
- `Gdo`: The faction each side has until the player picks one. Placeholder (not in the design: the design has the player pick each side's). (`crates/game/src/editor/arena.rs`)
- `UNDO_LIMIT = 200`: The most undo steps kept; older ones are forgotten. Placeholder (not in the design): the design sets no limit. (`crates/game/src/editor/doc.rs`)
- `NEW_MAP_NAME = "untitled"`: The name of a new map. Placeholder (not in the design). (`crates/game/src/editor/files.rs`)
- `NEW_MAP_SIZE = (64, 48)`: Size of the map the editor starts with when it has no file: the creation dialog's default (`MapSettings::default`). Placeholder (not in the design): `core/map_editor.md > Map Creation` leaves the size to the map maker. (`crates/game/src/editor/files.rs`)
- `MAX_PRESET_NAME_CHARS = 24`: The longest preset name. Placeholder (not in the design): the design sets no limit. (`crates/game/src/editor/presets.rs`)
- `BRUSH_SIZES = [1, 3, 5, 9]`: Brush sizes: the side of the square brush, in tiles. Placeholder (not in the design): odd sides, so that the brush centres on the tile under the cursor (`terrain::brush_tiles`). (`crates/game/src/editor/tools.rs`)
- `MAX_NAME_CHARS = 40`: Longest map name a field accepts. Placeholder (not in the design): the design sets no limit. (`crates/game/src/editor/ui/fields.rs`)

### What a player sees (1)

- A shot's or a projectile's path from `from` to `to` (ground points), drawn to every viewer only over their Visible tiles, its shooter's owner included (`core/vision.md > Attacks from outside vision`). Placeholder (not in the design: it says nothing of hidden targets): one at an object hidden from the viewer shows over their Visible tiles all the same, up to where the object is. (`crates/game/src/viewer_events.rs`)

## The computer players (`crates/ai`)

### Army (12)

- `STAGING_DISTANCE_GU = 12.0`: Placeholder (not in the design): how far the army gathers from its start toward the map's centre, grid units, and at most halfway there (`STAGING_SHARE`). (`crates/ai/src/tuning.rs`)
- `STAGING_SHARE = 0.5`: Placeholder (not in the design): at most this share of the way from the start to the map's centre. (`crates/ai/src/tuning.rs`)
- `STAGING_RADIUS_GU = 6.0`: Placeholder (not in the design: how far a unit may stand from the staging point and still wait there), grid units. (`crates/ai/src/tuning.rs`)
- `STAGING_CLEAR_GU = 4.0`: Placeholder (not in the design: no building of the computer player's own goes this near the staging point, which its units fill), grid units. (`crates/ai/src/tuning.rs`)
- `FIRST_WAVE_SIZE = 8`: Placeholder (not in the design): the units waiting at staging that make the first wave. (`crates/ai/src/tuning.rs`)
- `WAVE_SIZE = 32`: Placeholder (not in the design): the units waiting at staging that make each later wave. (`crates/ai/src/tuning.rs`)
- `WAVE_PATIENCE_TICKS = secs(120.0)`: Placeholder (not in the design: once units have waited at staging this long, they go as a wave however few they are, as once the fields run dry the wave fills slowly or never), ticks (2 minutes; two Barracks fill a wave of 32 in 80 seconds). (`crates/ai/src/tuning.rs`)
- `SEARCH_RADIUS_GU = 20.0`: Placeholder (not in the design: a wave with nothing known to attack searches the patches this near an enemy's start, where its last buildings may stand unseen), grid units. (`crates/ai/src/tuning.rs`)
- `SEARCH_STEP_GU = 8.0`: Placeholder (not in the design: once those patches are searched, a wave searches the ground around the start, on a square grid of points this far apart, within `SEARCH_RADIUS_GU` of it, for the buildings a Cults player spreads over its Recruitable land, a Colonists' last Beacons and a Syndicate's last Tunnels), grid units. (`crates/ai/src/tuning.rs`)
- `DEFENSE_TICKS = secs(10.0)`: Placeholder (not in the design): how long the defense lasts after the last damage to one of its buildings, ticks (10 seconds). (`crates/ai/src/tuning.rs`)
- `DEFENSE_MOVE_GU = 4.0`: Placeholder (not in the design: a defense moves to the newly attacked building when it is this far from the last one), grid units. (`crates/ai/src/tuning.rs`)
- `GATHER_RETRY_TICKS = secs(4.0)`: Placeholder (not in the design: a unit at home that stands idle away from the staging point is sent back to it, at most this often), ticks (4 seconds). (`crates/ai/src/tuning.rs`)

### Build (4)

- `MARGIN = 1`: Placeholder (not in the design: a free ring around each building keeps lanes open for the units), tiles. (`crates/ai/src/tuning.rs`)
- `SPOT_CHECKS = 400`: Placeholder (not in the design: the most placement checks one search for a spot makes, so that a full base costs little). (`crates/ai/src/tuning.rs`)
- `SPOT_RETRY_TICKS = secs(1.0)`: Placeholder (not in the design: after a search finds no spot, the next waits this long), ticks (1 second). (`crates/ai/src/tuning.rs`)
- `PRODUCER_SHARE = 0.5`: Placeholder (not in the design: a production building stands this share of the way from its constructor toward the staging point, so that its units leave toward it). (`crates/ai/src/tuning.rs`)

### Colonists (12)

- `FIELD_RADIUS_GU = 8.0`: Placeholder (not in the design: the field it saturates is the patches this near its Egress Node, where its Drones deliver), grid units: a Skirmish Default start's 8 patches lie within 6 of it. (`crates/ai/src/tuning.rs`)
- `DRONES_PER_PATCH = 3`: Placeholder (not in the design): the gathering Drones it keeps for each patch of its field with crystals left. (`crates/ai/src/tuning.rs`)
- `DRONE_QUEUE = 1`: Placeholder (not in the design): the Drones each Robo Portal keeps queued while its field wants more or a Beacon is wanted. (`crates/ai/src/tuning.rs`)
- `WARP_INS`: Placeholder (not in the design): the buildings it warps in, each once it has this many gathering Drones, in their order of priority for the bank. (`crates/ai/src/tuning.rs`)
- `TRAIN_QUEUE = 2`: Placeholder (not in the design): the Sabre Legionnaires each Bio Portal keeps queued, while Beacon Capacity has room for them. (`crates/ai/src/tuning.rs`)
- `RIFLE_EVERY = 2`: Placeholder (not in the design): one Legionnaire in this many is a Rifle. (`crates/ai/src/tuning.rs`)
- `BEACON_LEAD = 2`: Placeholder (not in the design: Beacon Capacity kept ahead of the army, `factions/colonists/units/drone.md > BeaconCapacityCost`): a Drone deploys once the room under Beacon Capacity, the Beacons on their way counted, falls short of what the queued units take plus this many of each portal's next units: two, a portal's next 20 seconds. (`crates/ai/src/tuning.rs`)
- `SITE_REACH = 16`: Placeholder (not in the design: where Beacons go): how far from the Robo Portal the Beacon sites reach, each way, tiles. (`crates/ai/src/tuning.rs`)
- `SITE_CHECKS = 24`: Placeholder (not in the design: the most deploy checks one search for a Beacon site makes, so that a full base costs little). (`crates/ai/src/tuning.rs`)
- `DEPLOY_PATIENCE_TICKS = secs(20.0)`: Placeholder (not in the design: a Drone sent to deploy that hasn't begun its deployment this long after its order is stopped, its Deploy failed), ticks (20 seconds: a walk across the Beacon sites' reach takes 10). (`crates/ai/src/tuning.rs`)
- `FAILED_DEPLOY_TICKS = secs(60.0)`: Placeholder (not in the design: a Drone whose Deploy failed, and that Deploy's site, are left out of the next Deploys this long), ticks (1 minute). (`crates/ai/src/tuning.rs`)
- `RUSH_WAVE = 6`: Placeholder (not in the design): the Legionnaires of the rush's first wave, Sabres its Bio Portal trains before the Robo Portal's Drones (half of them convert into Rifles, `RIFLE_EVERY`), which leave as soon as they wait at staging (`FactionAi::waves`). (`crates/ai/src/tuning.rs`)

### Combat (1)

- `RESEND_GU = 1.0`: Placeholder (not in the design: a unit at rest is sent again when its target is more than this far from where it was last sent, so that one at rest beside a target it can't reach isn't ordered again each tick), grid units. (`crates/ai/src/tuning.rs`)

### Cults (20)

- `FIELD_RADIUS_GU = 10.0`: Placeholder (not in the design: the field is the patches the start sees as its own): its starting field is the Space Crystals patches whose centres lie this near its start location, grid units. (`crates/ai/src/tuning.rs`)
- `SEATS_AT_CORNER = 1`: Placeholder (not in the design: a patch at a Storage's corner, a tile from it, has no face across from it): the Recruits it seats for that Storage, as `sc_sim::testing::cults::skirmish`'s seats give such a patch one. (`crates/ai/src/tuning.rs`)
- `STORAGE_SEATS = 3`: Placeholder (not in the design: a Storage worth its 100 Space Crystals): the fewest seats a new Storage must add. (`crates/ai/src/tuning.rs`)
- `FIELD_ZONE = 4`: Placeholder (not in the design: no building but a Storage goes this near the field, so that the Storages' sites and the Recruits' ways stay free), tiles from a patch of the field: a 1-tile gap and a Storage's 3 tiles. (`crates/ai/src/tuning.rs`)
- `HALLS = 8`: Placeholder (not in the design): the most Halls it keeps, the starting one included. (`crates/ai/src/tuning.rs`)
- `HALL_EFFECTIVENESS = 90`: Placeholder (not in the design): a new Hall goes only where it would claim at least this share of its area, percent, as far as the player knows the Halls there. (`crates/ai/src/tuning.rs`)
- `SEARCH_RADIUS_GU`: Placeholder (not in the design: a Hall's site is sought this near the start, grid units): the ground the army's waves search around an enemy's start (`super::army::SEARCH_RADIUS_GU`), so that a game against it ends. (`crates/ai/src/tuning.rs`)
- `GUNWORKS_AFTER_HALLS = 2`: Placeholder (not in the design): the complete Halls it owns before it builds a Gunworks. (`crates/ai/src/tuning.rs`)
- `GUNNER_EVERY = 1`: Placeholder (not in the design): once a Gunworks stands, one in this many units the Armory trains is a Gunner, the rest Militants. 1, all Gunners: its Recruits' Unit Control bounds the Cults' army while Space Crystals pile up, and a Gunner does more with its Recruit (`factions/cults/units/gunner.md > AttackAttributes`: "Damage: 16") than a Militant (`factions/cults/units/militant.md > AttackAttributes`: "Damage: 4"). (`crates/ai/src/tuning.rs`)
- `STORAGE_BUILDERS = 2`: Placeholder (not in the design: who builds, `factions/cults/economy.md > BaseConstructionTime Scaling`): the Recruits that build a Storage. (`crates/ai/src/tuning.rs`)
- `ARMORY_BUILDERS = 3`: Placeholder (not in the design; `sc_sim::testing::cults`' lines build their Armory and Halls with 3): the Recruits that build the Armory and the Gunworks. (`crates/ai/src/tuning.rs`)
- `HALL_BUILDERS = 4`: Placeholder (not in the design): the Recruits that build a Recruitment Hall, a fourth of its 90 seconds each. (`crates/ai/src/tuning.rs`)
- `SITE_RETRY_TICKS = secs(10.0)`: Placeholder (not in the design: after a search finds no site for a building, the next waits this long), ticks (10 seconds): a field whose Storages all stand stays so until one is lost. (`crates/ai/src/tuning.rs`)
- `BUILD_PATIENCE_TICKS = secs(40.0)`: Placeholder (not in the design: a Build whose site hasn't started this long after it was ordered is given up, its builders sent back to work, so that nothing waits for good), ticks (40 seconds). (`crates/ai/src/tuning.rs`)
- `BANK_HIGH = 600`: Placeholder (not in the design): once the bank holds more than this, Space Crystals, the crew stops growing and Recruits leave the field for the Armory (`PULL_TICKS`), until it holds less than `BANK_LOW`. (`crates/ai/src/tuning.rs`)
- `BANK_LOW = 300`: Placeholder (not in the design): see `BANK_HIGH`, Space Crystals. (`crates/ai/src/tuning.rs`)
- `PULL_TICKS = secs(1.0)`: Placeholder (not in the design: while the bank outruns the army, `BANK_HIGH`), ticks (1 second): a seated Recruit leaves the field for the Armory at most this often, which trains one every 2 seconds (`factions/cults/structures/armory.md > Training`). (`crates/ai/src/tuning.rs`)
- `MIN_CREW = 8`: Placeholder (not in the design): the fewest Recruits left mining while the bank outruns the army (`BANK_HIGH`). (`crates/ai/src/tuning.rs`)
- `RUSH_CREW = 6`: Placeholder (not in the design): the Recruits that mine while a rush plays its opening, the Starting Conditions' six (`factions/cults/economy.md > Starting Conditions`). (`crates/ai/src/tuning.rs`)
- `RUSH_WAVE = 6`: Placeholder (not in the design): the Militants of the rush's first wave, which its Armory trains before any other building goes up, and which leave as soon as they wait at staging (`FactionAi::waves`). (`crates/ai/src/tuning.rs`)

### GDO (6)

- `OPENING`: Placeholder (not in the design): the Deployment Center's opening, while the Extraction Facility builds its plates. (`crates/ai/src/tuning.rs`)
- `BARRACKS = 2`: Placeholder (not in the design): the Barracks it keeps. (`crates/ai/src/tuning.rs`)
- `SECOND_BARRACKS_PLATES = 6`: Placeholder (not in the design): the plates it owns before the second Barracks, or every patch of its field plated if it has fewer. (`crates/ai/src/tuning.rs`)
- `TRAIN_QUEUE = 2`: Placeholder (not in the design): the Peacekeepers each Barracks keeps queued. (`crates/ai/src/tuning.rs`)
- `RUSH_OPENING`: Placeholder (not in the design): the rush's opening, a Barracks before the second Generator. (`crates/ai/src/tuning.rs`)
- `RUSH_WAVE = 6`: Placeholder (not in the design): the Peacekeepers of the rush's first wave, which its Barracks trains before the plates and the Generators, and which leave as soon as they wait at staging (`FactionAi::waves`). (`crates/ai/src/tuning.rs`)

### Profile (1)

- How a computer player plays (`core/game_rules.md > Computer players (playtest tool)`). Placeholder (not in the design): the profiles and what each does. (`crates/ai/src/profile.rs`)

### Syndicate (17)

- Each crystal hatch, the new one's and those of the Tunnels on a field, would take in the crystals left in the patches within `FIELD_REACH_GU` that are nearer it than any other: the spots that leave the poorest hatch the most first (a hatch that takes a whole field from another adds no income), then those nearest their patch, turned any of the four ways, with the square in front of the hatch open (Traversible, and no patch nor structure on it: an Agent unloads standing there, close to the crystal hatch), the first the build check takes. Placeholder (not in the design: the design has no computer players' bases). (`crates/ai/src/factions/syndicate/tunnels.rs`)
- Else, for Tunnel Space (`site`): the nearest spot the build check takes (`core/entities.md > Placement Validation > Worker-Built Structures`) to the point `PRODUCER_SHARE` of the way from the player's first Tunnel toward the staging point, unturned. Placeholder (not in the design): the anchor, the order, and the search's budget, `SITE_CHECKS` build checks within `SITE_REACH_GU`. (`crates/ai/src/factions/syndicate/tunnels.rs`)
- `AGENTS_PER_HATCH = 3`: Placeholder (not in the design): the Agents that gather Space Crystals for each Tunnel on a field (`FIELD_REACH_GU`). (`crates/ai/src/tuning.rs`)
- `FIELD_REACH_GU = 8.0`: Placeholder (not in the design: a Tunnel is on a field while a patch it knows, with crystals left, lies this near its crystal hatch, centre to centre), grid units. (`crates/ai/src/tuning.rs`)
- `RUNNERS = 1`: Placeholder (not in the design: the Agents that gather Supplies at a Supply Delivery Station and build the Tunnels, `factions/syndicate/overview.md > SyndicateResources > Supplies`), for each Tunnel on a field, so that Tunnel Space grows with the income. (`crates/ai/src/tuning.rs`)
- `TUNNELS = 6`: Placeholder (not in the design: the Tunnels it owns at most; `factions/syndicate/overview.md > TheSyndicate`: more Tunnels grow Tunnel Space, its army cap). (`crates/ai/src/tuning.rs`)
- `EXPANSIONS`: Placeholder (not in the design): the expansions it keeps, one of each, in order (`factions/syndicate/structures/hideout.md > Produces`: the Guard needs at least one Optics Lab). (`crates/ai/src/tuning.rs`)
- `TRAIN_QUEUE = 2`: Placeholder (not in the design): the units each Hideout keeps queued. (`crates/ai/src/tuning.rs`)
- `WAVE_SIZE = 20`: Placeholder (not in the design): the Guards waiting at staging that make each of its waves, the first too (`FactionAi::waves`). (`crates/ai/src/tuning.rs`)
- `WAVE_PATIENCE_TICKS = secs(240.0)`: Placeholder (not in the design: as `crate::tuning::army::WAVE_PATIENCE_TICKS`, once Guards have waited at staging this long, they go as a wave however few they are), ticks (4 minutes; at a crystal hatch's 12.5 Space Crystals a second, a wave of 20 Guards takes about 3 and a half). (`crates/ai/src/tuning.rs`)
- `RUSH_WAVE = 6`: Placeholder (not in the design): the Guards of the rush's first wave, which it trains before it wants a runner or builds a second Tunnel, and which leave as soon as they wait at staging (`FactionAi::waves`). (`crates/ai/src/tuning.rs`)
- `JOB_RETRY_TICKS = secs(2.0)`: Placeholder (not in the design: an Agent standing idle is given a job again at most this often), ticks (2 seconds). (`crates/ai/src/tuning.rs`)
- `SITE_REACH_GU = 16.0`: Placeholder (not in the design: a new Tunnel's site lies within this distance of where it is wanted), grid units. (`crates/ai/src/tuning.rs`)
- `INCOME_MARGIN_GU = 1.0`: Placeholder (not in the design: a new Tunnel adds crystal income at patches its crystal hatch is nearer than every other hatch of the player's by this much at least, centre to centre, so that the Agents mining them, standing at their edge, deliver there), grid units. (`crates/ai/src/tuning.rs`)
- `INCOME_REACH_GU = 4.5`: Placeholder (not in the design: the patches a new Tunnel adds income at lie within this distance of its crystal hatch, centre to centre, from the patch's edge), grid units. (`crates/ai/src/tuning.rs`)
- `SITE_CHECKS = 400`: Placeholder (not in the design: the most build checks one search for a Tunnel's site makes, so that it costs little). (`crates/ai/src/tuning.rs`)
- `SITE_RETRY_TICKS = secs(10.0)`: Placeholder (not in the design: after a search for a Tunnel's site finds none, the next waits this long), ticks (10 seconds). (`crates/ai/src/tuning.rs`)

<!-- generated: placeholders, end -->
