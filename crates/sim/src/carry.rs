//! Carriers: one capability for every unit that carries units, the Syndicate's
//! Subterranean Transport first (`factions/syndicate/units/subterranean_transport.md`). A type has it by its def
//! (`UnitDef::carries`, [`CarrierDef`]): its places, and the bases it takes with the places a unit of each takes.
//!
//! - **Aboard** (`crate::network`): a passenger is held off the map at `network::Place::Carrier`, as a unit inside a
//!   building is: no object of the map, with its id, its HP and its load, its orders cleared. It goes wherever its
//!   carrier goes, on the map or into its owner's Tunnel Network (`factions/syndicate/units/subterranean_transport.md >
//!   Entering the Tunnel Network loaded`), and nothing else lets it out (`Sim::network` leaves passengers out, so the
//!   EjectMenu lists the carrier alone). They count toward the cap like any held unit (`Sim::army_cap`).
//! - **Not in the network themselves** (`factions/syndicate/units/subterranean_transport.md`): a passenger regenerates
//!   nothing (`Held::regenerate`) and takes no Null Chamber turn (`network::services`, which serves the network's
//!   units), while its carrier, in the network, does both.
//! - **Loading** ([`loads`]; `factions/syndicate/units/subterranean_transport.md > Above-ground mode`): a carrier takes
//!   units in, and lets them out, while it is a ground object (`combat::object_domain`): the Transport's above-ground
//!   type, a Ground unit by its own Domain (`UnitDef::domain`), not its burrowed one.
//! - **Boarding** ([`admits`]; `factions/syndicate/units/subterranean_transport.md > Placeholder stats`): the Enter
//!   order on a carrier, with infantry selected; it must be above ground
//!   (`orders::enter`), by the one rule of every way in (`network::admits`). Its owner's units of a base it takes
//!   ([`places`]: the Transport carries infantry only) walk up to it, after it as it drives, and board as their
//!   shape comes within Proximity of its, edge to edge (`Orders::proximity_su`), from any side (but through a rear
//!   hatch, below), if it has room for them
//!   (`Sim::room`: its places less those its passengers take; capacity 4 infantry). With no room, the Enter ends
//!   and the unit idles beside it, as at a full building: so a fifth Guard stays out. Only
//!   the owner's units board: there are no allies yet. **Placeholder (not in the design: from which
//!   side a unit boards, and how near it must be)**: any side, within Proximity.
//! - **Unload All** ([`ring_spots`]; `factions/syndicate/units/subterranean_transport.md > Placeholder stats`):
//!   F: Unload All, above ground only; they come out around it. An order, untargeted and
//!   queueable, as the Drone Operator's Launch is: the carrier stops, and once it is at rest a step
//!   of the economy phase puts every passenger back on the map round it, longest aboard first, and ends the order
//!   (`Sim::step_unloads`). Each comes out at the first free spot of the rings round the carrier's shape as it lies
//!   ([`ring_spots`]), its walk round the nearest ring starting from its share of it, so that they spread round the
//!   carrier: a spot is free where the unit, facing as its carrier does, fits by the rule of every unit put on the map
//!   (`Sim::check_unit_fits`: clear of blocked tiles, of footprints and of the units of its layer, those that came out
//!   before it included), so none overlaps another. Idle, as an evacuated unit is
//!   (`factions/cults/economy.md > Cults Building Mechanics > Evacuation on Destruction`), with a
//!   `SimEvent::Unloaded` (`systems/mechanics/carrying.md > Unloading`). The rings are
//!   `Holding::unload_gap_su` apart, `Holding::unload_rings` of them, the
//!   nearest first, and a passenger for whom none of them has a spot stays aboard, for the next Unload All.
//! - **The rear hatch** (`CarrierDef::rear`; `factions/syndicate/units/subterranean_transport.md > Rear hatch`): a
//!   carrier with one is boarded and unloaded through its back alone. A unit on an Enter walks round to behind it
//!   ([`hatch_spot`], `orders::enter`), after it as it moves, and boards on coming within Proximity of its back edge
//!   with its centre behind it ([`rear_edge`], [`behind`], `Sim::board`); Unload All puts its passengers on the nearest
//!   free spots of the rows behind it, the nearest row first ([`rear_spots`]), none at its sides or in front: one with
//!   no free spot there stays aboard.
//! - **Death** (`factions/syndicate/units/subterranean_transport.md > Destroyed with passengers`): if it is
//!   destroyed, all infantry inside die with it (above ground or underground): the removal path takes a carrier's
//!   passengers along, those of a passenger that carries too, each with a `SimEvent::Died` where the carrier died
//!   (`Sim::remove_objects`), or with the carrier held in the network as it leaves the game (`Sim::remove_held`:
//!   stranded, or its owner defeated); their Tunnel Space is free.
//! - **No firing out** (`factions/syndicate/units/subterranean_transport.md > AttackAttributes`): passengers don't
//!   fire out, they are carried, not fighting: only a building's units fire from inside it (`combat::occupants`).
//!
//! **One carrier for every transport**: the Supply Chopper and the Pilgrim reuse it. A base's places are its own
//! ([`CarrierDef::places`]): the Chopper's 4 infantry (one place each, Light or Heavy) or 1 vehicle of any kind, one
//! kind at a time, is 4 places, an infantry unit taking 1 and a vehicle 4; the Pilgrim's 16 infantry are 16 places. A
//! carrier loads while it is a ground object, by [`loads`]: an aircraft landed on the ground is one
//! (`combat::object_domain`'s landed arm), so the Pilgrim's loading only while landed needs no rule of its own, and
//! nor does a flying carrier's hold, which goes wherever its carrier is.

//!
//! **The archetypes** (`systems/mechanics/carrying.md > Archetypes`; `CarrierDef::archetype`, [`CarrierArchetype`]):
//! the logic reads the carrier's def, never its kind.
//! - **Ground** ([`loads`]): it loads where it stands, in its loading state if it has one; its Unload All is
//!   untargeted.
//! - **Landing** (`systems/mechanics/carrying.md > Landing carrier`; the Supply Chopper,
//!   `factions/gdo/units/supply_chopper.md > Unit Transport`): it loads and unloads while landed ([`loads`]: down, on
//!   any spot), and an Enter onto it is good while it flies ([`enterable`]): an idle one with a unit on its way that it
//!   has room for lands where it is, by Field landing (`Mover::land_at`), a busy one dropping its orders first, and
//!   once landed in the field, idle with no
//!   one on the way, it takes off by itself (`Sim::step_entries`). Its Load (`OrderKind::Load`, [`loads_by_order`])
//!   flies it to the unit and lands it beside it, and the unit is sent to walk in (`Sim::step_loads`); its Unload All
//!   is targeted (`OrderKind::UnloadAllAt`): it flies to the point, lands at the free spot nearest it, and lets
//!   everyone out round it as a Ground carrier does (`Sim::step_unloads`). Either order done, it takes off by itself
//!   (`landing::lift_off`). Down in the field, it is an obstacle to ground units (`landing::blocks_ground`), so the
//!   units boarding it stop at its edge, and board from there (`Sim::board`, by the gap between their shapes).
//! - **Docked** (`systems/mechanics/carrying.md > Docked carrier`; the Pilgrim, `factions/cults/units/pilgrim.md >
//!   Carrying`): it loads and unloads only while it is docked ([`docked`]): down on a structure of its owner's of a
//!   kind its archetype lists, as its landing says (`landing::at`), with no state of its own. An Enter onto it is the
//!   gate's to refuse while it isn't (`Reject::NotDocked`), and a unit on its way to
//!   it stops where it is, idle, once it isn't (`Sim::board`: it took off). Its Unload
//!   All is untargeted and taken only while it is docked (`Sim::check_unload`); it doesn't take it off, as any other
//!   order does (`landing::take_off`), and everyone comes out on the nearest free spots of the rows along the
//!   structure's side its archetype names ([`side_spots`], `DockSide`); a passenger with none stays aboard.
//! - **Hangar** (`systems/mechanics/carrying.md > Hangar carrier`; the Colonists Carrier,
//!   `factions/colonists/units/carrier.md > Carrying Talons`): an aircraft that loads in flight, always ([`loads`]),
//!   with no Load input. An Enter onto it flies its units to it from any distance and on after it (`orders::enter`),
//!   each boarding as it reaches it, in the air, by the rule of every carrier (`Sim::board`). One that can't board,
//!   the carrier full or held (`crate::acts::held`: nothing boards a carrier in stasis), keeps its Enter and follows
//!   it, boarding as soon as it can: the Enter ends only with the carrier, which leaves it idle (`Sim::board`; an
//!   exception to `systems/mechanics/carrying.md > Loading`'s units that don't fit). It takes no Unload All
//!   ([`unloads`]: the gate refuses one, `Sim::check_unload`) nor Eject All (no `ObjectDef::hold`): its Launch is the
//!   way out. Destroyed, its passengers die with it, unless they survive ([`passengers_survive`]): then they are
//!   thrown out alive where it was (`sim/holding/hangar.rs`, through the one way out of it, `Sim::leave_hangar`).
//!   Its type may give a service aboard (`crate::service_aboard`: repair and charging, stepped by
//!   `Sim::step_service_aboard` after the repairs, and the Overcharge a Charged passenger gains on that way out).
//! - **Who boards** is the def's ([`CarrierDef::places`]), by base, and of those bases only the kinds it names, if it
//!   names any ([`CarrierDef::only`]: the Carrier takes the Talon alone, whatever other Glider a debug game gives
//!   its owner). No carrier takes a one-way unit
//!   (`network::one_way`, the Prism, a HoverCraft), so none rides into the Tunnel Network (a test keeps it so).
//! - **One kind of cargo** (`factions/gdo/units/supply_chopper.md > Cargo`): a carrier with
//!   Supplies aboard takes no unit ([`admits`]).

use glam::Vec2;

use crate::combat;
use crate::defs::{CarrierArchetype, CarrierDef, DockSide, ObjectKind};
use crate::ids::ObjectId;
use crate::landing;
use crate::math;
use crate::network::NoTransit;
use crate::object::Object;
use crate::orders::OrderKind;
use crate::ruleset::rules;
use crate::shape::Shape;

/// The hold of a `kind` unit's type ([`CarrierDef`]): `None` for anything but a carrier.
pub fn def_of_kind(kind: ObjectKind) -> Option<&'static CarrierDef> {
    kind.def().unit.as_ref()?.carries.as_ref()
}

/// The hold of `o`'s type ([`def_of_kind`]): `None` for anything but a carrier.
pub fn def_of(o: &Object) -> Option<&'static CarrierDef> {
    def_of_kind(o.kind)
}

/// Whether carrier `o` takes units in and lets them out now (module docs), by its archetype: a Ground carrier in its
/// loading state (`combat::object_domain`: the Transport above ground, by its type's Domain, `UnitDef::domain`), a
/// Landing carrier down on a spot (`landing::down`), a Docked carrier docked on `dock`, the structure it is
/// landed on, if any (`landing::at`, [`docked`]), a Hangar carrier always, in flight. `false` for anything else.
pub fn loads(o: &Object, dock: Option<&Object>) -> bool {
    match def_of(o).map(|def| def.archetype) {
        Some(CarrierArchetype::Ground { loading_state }) => {
            loading_state.is_none_or(|domain| combat::object_domain(o) == domain)
        }
        Some(CarrierArchetype::Landing { .. }) => landing::down(o),
        Some(CarrierArchetype::Docked { .. }) => docked(o, dock),
        Some(CarrierArchetype::Hangar { .. }) => true,
        None => false,
    }
}

/// Whether Docked carrier `o` is docked (module docs): down (`landing::down`) on a spot of `dock`, the
/// structure it is landed on (`landing::at`), which is its owner's and of a kind its archetype lists. `false` for any
/// other carrier, and for anything else.
pub fn docked(o: &Object, dock: Option<&Object>) -> bool {
    let Some(CarrierArchetype::Docked { on, .. }) = def_of(o).map(|def| def.archetype) else {
        return false;
    };
    dock.is_some_and(|dock| {
        landing::down(o)
            && landing::at(o) == Some(dock.id)
            && dock.owner.is_some()
            && dock.owner == o.owner
            && on.contains(&dock.kind)
    })
}

/// Whether a carrier whose hold is `def` is a Docked carrier.
pub fn docks(def: &CarrierDef) -> bool {
    matches!(def.archetype, CarrierArchetype::Docked { .. })
}

/// Whether an Enter onto carrier `o` is good now (module docs): a Ground carrier's while it loads ([`loads`]), a
/// Landing carrier's always, since the Enter lands it. A Docked carrier's always too: whether it is docked,
/// which needs its structure, is the sim's to judge (`Sim::check_enter`, `Sim::board`). A Hangar carrier's always.
/// `false` for anything else.
pub fn enterable(o: &Object) -> bool {
    match def_of(o).map(|def| def.archetype) {
        Some(CarrierArchetype::Ground { .. }) => loads(o, None),
        Some(CarrierArchetype::Landing { .. } | CarrierArchetype::Docked { .. } | CarrierArchetype::Hangar { .. }) => {
            true
        }
        None => false,
    }
}

/// Whether a carrier whose hold is `def` is a Hangar carrier (module docs).
pub fn hangar(def: &CarrierDef) -> bool {
    matches!(def.archetype, CarrierArchetype::Hangar { .. })
}

/// The frames between two passengers a Hangar carrier whose hold is `def` launches (`OrderKind::LaunchTalons`;
/// `sim/holding/launches.rs`); `None` for any other carrier.
pub fn launch_interval(def: &CarrierDef) -> Option<u32> {
    match def.archetype {
        CarrierArchetype::Hangar { launch_interval, .. } => Some(launch_interval),
        _ => None,
    }
}

/// Whether the passengers of a carrier whose hold is `def` are thrown out alive when it is destroyed (a Hangar
/// carrier's `passengers_survive`; `Sim::throw_out`), rather than die with it.
pub fn passengers_survive(def: &CarrierDef) -> bool {
    matches!(
        def.archetype,
        CarrierArchetype::Hangar {
            passengers_survive: true,
            ..
        }
    )
}

/// Whether a carrier whose hold is `def` takes an Unload All (`systems/mechanics/carrying.md > Unloading`): every
/// archetype's but a Hangar carrier's, whose Launch is its only way out.
pub fn unloads(def: &CarrierDef) -> bool {
    !hangar(def)
}

/// Whether a carrier whose hold is `def` lands to load and to unload (a Landing carrier).
pub fn lands(def: &CarrierDef) -> bool {
    matches!(def.archetype, CarrierArchetype::Landing { .. })
}

/// Whether a carrier whose hold is `def` takes the Load input (`OrderKind::Load`; `systems/mechanics/carrying.md >
/// Loading`).
pub fn loads_by_order(def: &CarrierDef) -> bool {
    matches!(def.archetype, CarrierArchetype::Landing { load: true })
}

/// Whether a carrier whose hold is `def` takes its Unload All targeted (`OrderKind::UnloadAllAt`, a Landing carrier)
/// rather than untargeted (`OrderKind::UnloadAll`, a Ground carrier).
pub fn unloads_at_a_point(def: &CarrierDef) -> bool {
    lands(def)
}

/// Whether `o` is on a spot on open ground (`landing::Spot::Field`), landing or down: where a Landing carrier loads
/// and unloads.
pub fn in_the_field(o: &Object) -> bool {
    o.landing.is_some_and(|landing| landing.at.field().is_some())
}

/// Whether unit `o` is on its way to board `carrier`: an Enter onto it is its current order or queued (as a Load's
/// unit is sent, `Sim::step_loads`).
pub fn boarding(o: &Object, carrier: ObjectId) -> bool {
    let enter = |kind: OrderKind| kind == OrderKind::Enter(carrier);
    o.orders.as_ref().is_some_and(|orders| {
        let current = orders.current.as_ref().is_some_and(|active| enter(active.order.kind));
        current || orders.queue.iter().any(|order| enter(order.kind))
    })
}

/// The places a `kind` unit takes aboard a carrier whose hold is `def` (`CarrierDef::places_of`, by the unit's base),
/// if it boards at all: `None` for a unit of a base the hold doesn't list, or of a kind it leaves out
/// (`CarrierDef::only`), and for anything but a unit.
pub fn places(def: &CarrierDef, kind: ObjectKind) -> Option<u32> {
    if !def.admits_kind(kind) {
        return None;
    }
    def.places_of(kind.def().unit.as_ref()?.base)
}

/// The places of a hold `def` with `extra` more from its owner's research (`TechEffects::places`).
pub fn capacity(def: &CarrierDef, extra: u32) -> u32 {
    def.capacity.saturating_add(extra)
}

/// The places a `kind` unit takes aboard a hold `def` with `extra` more ([`places`], [`capacity`]): a unit that takes
/// every place of the hold as its type has it takes every place of the larger one (`TechEffects::places`).
pub fn places_in(def: &CarrierDef, kind: ObjectKind, extra: u32) -> Option<u32> {
    let places = places(def, kind)?;
    Some(match places >= def.capacity {
        true => places.saturating_add(extra),
        false => places,
    })
}

/// Whether a hold `def` takes a `kind` unit at all: of a base it lists, with no more places than it has ([`places`]).
pub fn takes(def: &CarrierDef, kind: ObjectKind) -> bool {
    places(def, kind).is_some_and(|places| places <= def.capacity)
}

/// Whether `carrier` takes a `kind` unit in (module docs; the carrier arm of `network::admits`): it is a carrier, with
/// an owner, that an Enter is good for now ([`enterable`]), else `NoTransit::NotATunnel`; the kind is a unit, else
/// `NoTransit::NotAUnit`, that its hold takes ([`takes`]), with no Supplies aboard, else `NoTransit::NotAccepted`.
/// Whose units may board, whether the carrier loads now and whether it has room are the sim's (`Sim::board`).
pub fn admits(carrier: &Object, kind: ObjectKind) -> Result<(), NoTransit> {
    let def = def_of(carrier).ok_or(NoTransit::NotATunnel)?;
    if carrier.owner.is_none() || !enterable(carrier) {
        return Err(NoTransit::NotATunnel);
    }
    kind.def().unit.as_ref().ok_or(NoTransit::NotAUnit)?;
    let supplies = carrier.chopper.as_ref().is_some_and(|chopper| chopper.cargo.is_some());
    if !takes(def, kind) || supplies {
        return Err(NoTransit::NotAccepted);
    }
    Ok(())
}

/// The spots of ring `ring` (0 the nearest) round `carrier`'s shape as it lies, for passengers that each fit in a
/// circle of radius `radius` round their centre (module docs, *Unload All*): a rectangle in the carrier's frame,
/// `Holding::unload_gap_su` clear of its shape and of the ring inside it, with spots on its corners and spread evenly
/// along its sides, at least two radii and that gap apart, so that no two passengers on one ring, nor on two, overlap.
/// In their order round it, from the middle of the carrier's back (of two spots nearest it, the first) along one side
/// to its front and back along the other. Empty for anything but a unit, or a radius and a gap of nothing.
pub fn ring_spots(carrier: &Object, radius: f32, ring: u32) -> Vec<Vec2> {
    let Some(half) = carrier.def().half_extents() else {
        return Vec::new();
    };
    let gap = rules().tuning.holding.unload_gap_su.max(0.0);
    let pitch = 2.0 * radius + gap;
    if pitch <= 0.0 {
        return Vec::new();
    }
    // The rectangle's half extents in the carrier's frame: x along its facing, y across it.
    let out = radius + gap + ring as f32 * pitch;
    let (rx, ry) = (half.x + out, half.y + out);
    let corners = [
        Vec2::new(-rx, -ry),
        Vec2::new(-rx, ry),
        Vec2::new(rx, ry),
        Vec2::new(rx, -ry),
    ];
    let mut local: Vec<Vec2> = Vec::new();
    let mut back = 0;
    for (side, &from) in corners.iter().enumerate() {
        let to = corners[(side + 1) % corners.len()];
        // Along one axis of the frame. Every side is longer than the pitch (it spans at least two radii and two
        // gaps): one step at least.
        let length = (to - from).abs().max_element();
        let steps = ((length / pitch) as u32).max(1);
        if side == 0 {
            back = (steps / 2) as usize;
        }
        local.extend((0..steps).map(|step| from + (to - from) * (step as f32 / steps as f32)));
    }
    local.rotate_left(back);
    let ahead = math::facing_vector(carrier.facing);
    let across = Vec2::new(-ahead.y, ahead.x);
    local
        .into_iter()
        .map(|p| carrier.pos + ahead * p.x + across * p.y)
        .collect()
}

/// Whether a `kind` carrier is boarded and unloaded through its back alone (`CarrierDef::rear`; module docs, the rear
/// hatch).
pub fn rear(kind: ObjectKind) -> bool {
    def_of_kind(kind).is_some_and(|def| def.rear)
}

/// The back edge of `carrier`'s Silhouette as it lies (module docs, the rear hatch): a strip 1 su deep inside its
/// back, as wide as it is, which a unit boards on coming within Proximity of. Its whole shape for a carrier without a
/// Silhouette's extents.
pub fn rear_edge(carrier: &Object) -> Shape {
    let Some(half) = carrier.def().half_extents() else {
        return Shape::of(carrier);
    };
    let ahead = math::facing_vector(carrier.facing);
    Shape::oriented(carrier.pos - ahead * (half.x - 0.5), Vec2::new(0.5, half.y), ahead)
}

/// Whether `pos` is behind a `carrier` carrier at `at`, facing `facing`: past the line of its back edge (module docs,
/// the rear hatch), where a unit boards it.
pub fn behind(carrier: ObjectKind, at: Vec2, facing: f32, pos: Vec2) -> bool {
    let half = carrier.def().half_extents().map_or(0.0, |half| half.x);
    (pos - at).dot(math::facing_vector(facing)) < -half
}

/// Where a unit of `kind` walks to board a `carrier` carrier at `pos`, facing `facing`, through its back (module docs,
/// the rear hatch): behind the middle of its back edge, the unit's own half extent and half of Proximity clear of it,
/// so that it boards on getting there.
pub fn hatch_spot(carrier: ObjectKind, pos: Vec2, facing: f32, kind: ObjectKind) -> Vec2 {
    let half = carrier.def().half_extents().map_or(0.0, |half| half.x);
    let own = Shape::silhouette(kind, Vec2::ZERO, facing).bound_half().max_element();
    let clear = half + own + rules().tuning.orders.proximity_su / 2.0;
    pos - math::facing_vector(facing) * clear
}

/// The spots of row `row` (0 the nearest) behind carrier `carrier` (module docs, the rear hatch), for passengers that
/// each fit in a circle of radius `radius` round their centre: a line across its facing, `Holding::unload_gap_su`
/// clear of its back and of the row inside it, with spots spread across its width, centred on its middle, at least
/// two radii and that gap apart, so that no two passengers on one row, nor on two, overlap. In their order of distance
/// from the middle of its back, nearest first. Empty for anything but a unit, or a radius and a gap of nothing.
pub fn rear_spots(carrier: &Object, radius: f32, row: u32) -> Vec<Vec2> {
    let Some(half) = carrier.def().half_extents() else {
        return Vec::new();
    };
    let gap = rules().tuning.holding.unload_gap_su.max(0.0);
    let pitch = 2.0 * radius + gap;
    if pitch <= 0.0 {
        return Vec::new();
    }
    let ahead = math::facing_vector(carrier.facing);
    let across = Vec2::new(-ahead.y, ahead.x);
    let middle = carrier.pos - ahead * (half.x + radius + gap + row as f32 * pitch);
    let reach = (half.y - radius).max(0.0);
    let steps = (2.0 * reach / pitch) as u32 + 1;
    let first = -((steps - 1) as f32) * pitch / 2.0;
    let mut spots: Vec<Vec2> = (0..steps)
        .map(|step| middle + across * (first + step as f32 * pitch))
        .collect();
    spots.sort_by(|a, b| a.distance_squared(middle).total_cmp(&b.distance_squared(middle)));
    spots
}

/// The spots of row `row` (0 the nearest) along the side of `dock` that Docked carrier `carrier`, docked on
/// it, lets its passengers out along (module docs; [`DockSide`]), for passengers that each fit in a circle of radius
/// `radius` round their centre: a line parallel to that side of its footprint, `Holding::unload_gap_su` clear of it
/// and of the row inside it, with spots along the side's length, centred on its middle, at least two radii and that
/// gap apart, so that no two passengers on one row, nor on two, overlap. The side is the footprint's that faces
/// nearest the way `DockSide` names, from the runway's take-off direction (`production::Runway::along`), or from the
/// carrier's facing on a structure without a runway. In their order of distance from the carrier, nearest first.
/// Empty for anything but a Docked carrier, or a radius and a gap of nothing.
pub fn side_spots(carrier: &Object, dock: &Object, radius: f32, row: u32) -> Vec<Vec2> {
    let Some(CarrierArchetype::Docked { side, .. }) = def_of(carrier).map(|def| def.archetype) else {
        return Vec::new();
    };
    let gap = rules().tuning.holding.unload_gap_su.max(0.0);
    let pitch = 2.0 * radius + gap;
    if pitch <= 0.0 {
        return Vec::new();
    }
    let ahead =
        crate::production::Runway::of(dock).map_or(math::facing_vector(carrier.facing), |runway| runway.along());
    // To the left of the way ahead as the map is shown (+x east, +y south).
    let left = Vec2::new(ahead.y, -ahead.x);
    let way = match side {
        DockSide::Left => left,
        DockSide::Right => -left,
    };
    let normal = if way.x.abs() >= way.y.abs() {
        Vec2::new(way.x.signum(), 0.0)
    } else {
        Vec2::new(0.0, way.y.signum())
    };
    let along = Vec2::new(normal.y.abs(), normal.x.abs());
    let shape = Shape::of(dock);
    let half = shape.bound_half();
    let middle = shape.centre() + normal * (half.dot(normal.abs()) + radius + gap + row as f32 * pitch);
    let reach = (half.dot(along) - radius).max(0.0);
    let steps = (2.0 * reach / pitch) as u32 + 1;
    let first = -((steps - 1) as f32) * pitch / 2.0;
    let mut spots: Vec<Vec2> = (0..steps)
        .map(|step| middle + along * (first + step as f32 * pitch))
        .collect();
    spots.sort_by(|a, b| {
        a.distance_squared(carrier.pos)
            .total_cmp(&b.distance_squared(carrier.pos))
    });
    spots
}

#[cfg(test)]
mod tests;
