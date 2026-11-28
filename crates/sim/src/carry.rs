//! Carriers — plan decision T94, slice M6-ST1: one capability for every unit that carries units, the Syndicate's
//! Subterranean Transport first (`factions/syndicate/units/subterranean_transport.md`). A type has it by its def
//! (`UnitDef::carries`, [`CarrierDef`]): its places, and the bases it takes with the places a unit of each takes.
//!
//! - **Aboard** (plan decision T30, `crate::network`): a passenger is held off the map at `network::Place::Carrier`,
//!   as a unit inside a building is: no object of the map, with its id, its HP and its load, its orders cleared. It
//!   goes wherever its carrier goes, on the map or into its owner's Tunnel Network
//!   (`factions/syndicate/units/subterranean_transport.md > Entering the Tunnel Network loaded`: "they travel along
//!   inside it and stay aboard"), and nothing else lets it out: "they only come out when the transport unloads (on the
//!   surface), and can't be ejected from a Tunnel on their own" (`Sim::network` leaves them out, so the EjectMenu lists
//!   the carrier alone). "**They always keep counting against the Tunnel Space cap**, aboard or not, inside the network
//!   or on the surface", as every held unit does (`Sim::army_cap`).
//! - **Not in the network themselves** (design change 0432 point 2, answering Q0166: "only the Transport regenerates
//!   and takes a Null Chamber turn; its passengers don't regenerate and come out **unbuffed** when it unloads"): a
//!   passenger regenerates nothing (`Held::regenerate`) and takes no Null Chamber turn (`network::services`, which
//!   serves the network's units), while its carrier, in the network, does both.
//! - **Loading** ([`loads`]; `factions/syndicate/units/subterranean_transport.md > Above-ground mode`: "In this mode,
//!   **infantry can be loaded** into it, and it can **unload** them"): a carrier takes units in, and lets them out,
//!   while it is a ground object (`combat::object_domain`): the Transport's above-ground type, a Ground unit by its own
//!   Domain (`UnitDef::domain`), not its burrowed one.
//! - **Boarding** ([`admits`]; `factions/syndicate/units/subterranean_transport.md > Placeholder stats`: "**Loading**:
//!   right-click the transport with infantry selected (Enter); it must be above ground"): the Enter order on a carrier
//!   (`orders::enter`), by the one rule of every way in (`network::admits`). Its owner's units of a base it takes
//!   ([`places`]: the Transport "carries **infantry only**") walk up to it, after it as it drives, and board as their
//!   shape comes within Proximity of its, edge to edge (`Orders::proximity_su`), from any side, if it has room for them
//!   (`Sim::room`: its places less those its passengers take; "**Capacity 4** infantry"). With no room, the Enter ends
//!   and the unit idles beside it, as at a full building (design change 0347 point 2): so a fifth Guard stays out. Only
//!   the owner's units board: there are no allies yet (the plan's D45). **Placeholder (not in the design: from which
//!   side a unit boards, and how near it must be)**: any side, within Proximity.
//! - **Unload All** ([`ring_spots`]; `factions/syndicate/units/subterranean_transport.md > Placeholder stats`:
//!   "**Unloading**: **F: Unload All** (above ground only; they come out around it)"): an order, untargeted and
//!   queueable, as the Drone Operator's Launch is (plan decision T91): the carrier stops, and once it is at rest a step
//!   of the economy phase puts every passenger back on the map round it, longest aboard first, and ends the order
//!   (`Sim::step_unloads`). Each comes out at the first free spot of the rings round the carrier's shape as it lies
//!   ([`ring_spots`]), its walk round the nearest ring starting from its share of it, so that they spread round the
//!   carrier: a spot is free where the unit, facing as its carrier does, fits by the rule of every unit put on the map
//!   (`Sim::check_unit_fits`: clear of blocked tiles, of footprints and of the units of its layer, those that came out
//!   before it included), so none overlaps another. Idle, as an evacuated unit is
//!   (`factions/cults/economy.md > Cults Building Mechanics > Evacuation on Destruction`: "Afterwards evacuated units
//!   **idle**"), with a `SimEvent::Unloaded`. `systems/mechanics/carrying.md > Unloading`: "**On the move, it stops
//!   first**"; "Passengers come out on the **nearest free spots** around the carrier"; "**Crowded**: passengers with no
//!   free spot **stay aboard**": the rings `Holding::unload_gap_su` apart, `Holding::unload_rings` of them, the
//!   nearest first, and a passenger for whom none of them has a spot stays aboard, for the next Unload All.
//! - **Death** (`factions/syndicate/units/subterranean_transport.md > Destroyed with passengers`: "If it is destroyed,
//!   **all infantry inside die** with it (above ground or underground)"): the removal path takes a carrier's passengers
//!   along, those of a passenger that carries too, each with a `SimEvent::Died` where the carrier died
//!   (`Sim::remove_objects`), or with the carrier held in the network as it leaves the game (`Sim::remove_held`:
//!   stranded, or its owner defeated); their Tunnel Space is free.
//! - **No firing out** (`factions/syndicate/units/subterranean_transport.md > AttackAttributes`, design change 0432
//!   point 1: "**Passengers don't fire out**: they are carried, not fighting"): only a building's units fire from
//!   inside it (`combat::occupants`).
//!
//! **One carrier for every transport** (the plan's §B: M6-GS2's Supply Chopper, design change 0442, and M6-CP's
//! Pilgrim, design change 0462, reuse it). A base's places are its own ([`CarrierDef::places`]): the Chopper's "4
//! infantry (one place each, Light or Heavy) or 1 vehicle of any kind [...]; one kind at a time" is 4 places, an
//! infantry unit taking 1 and a vehicle 4; the Pilgrim's 16 infantry are 16 places. A carrier loads while it is a
//! ground object, by [`loads`]: an aircraft landed on the ground is one (`combat::object_domain`'s landed arm), so the
//! Pilgrim's "Loading: only while landed" needs no rule of its own, and nor does a flying carrier's hold, which goes
//! wherever its carrier is.

//!
//! **The archetypes** (`systems/mechanics/carrying.md > Archetypes`; `CarrierDef::archetype`, [`CarrierArchetype`]):
//! the
//! logic reads the carrier's def, never its kind.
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
//!   gate's to refuse while it isn't (`Reject::NotDocked`; `systems/mechanics/carrying.md > Docked carrier`), and a unit on its way to
//!   it stops where it is, idle, once it isn't (`Sim::board`: it took off; `systems/mechanics/carrying.md > Docked carrier`). Its Unload
//!   All is untargeted and taken only while it is docked (`Sim::check_unload`); it doesn't take it off, as any other
//!   order does (`landing::take_off`), and everyone comes out on the nearest free spots of the rows along the
//!   structure's side its archetype names ([`side_spots`], `DockSide`); a passenger with none stays aboard.
//! - **Who boards** is the def's ([`CarrierDef::places`]), by base. No carrier takes a one-way unit
//!   (`network::one_way`, the Prism, a HoverCraft), so none rides into the Tunnel Network (a test keeps it so).
//! - **One kind of cargo** (`factions/gdo/units/supply_chopper.md > Cargo`: "One kind at a time"): a carrier with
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
/// Landing carrier down on a spot (`landing::down`), (M6-R3b) a Docked carrier docked on `dock`, the structure it is
/// landed on, if any (`landing::at`, [`docked`]). `false` for anything else.
pub fn loads(o: &Object, dock: Option<&Object>) -> bool {
    match def_of(o).map(|def| def.archetype) {
        Some(CarrierArchetype::Ground { loading_state }) => {
            loading_state.is_none_or(|domain| combat::object_domain(o) == domain)
        }
        Some(CarrierArchetype::Landing { .. }) => landing::down(o),
        Some(CarrierArchetype::Docked { .. }) => docked(o, dock),
        None => false,
    }
}

/// (M6-R3b) Whether Docked carrier `o` is docked (module docs): down (`landing::down`) on a spot of `dock`, the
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

/// (M6-R3b) Whether a carrier whose hold is `def` is a Docked carrier.
pub fn docks(def: &CarrierDef) -> bool {
    matches!(def.archetype, CarrierArchetype::Docked { .. })
}

/// Whether an Enter onto carrier `o` is good now (module docs): a Ground carrier's while it loads ([`loads`]), a
/// Landing carrier's always, since the Enter lands it. (M6-R3b) A Docked carrier's always too: whether it is docked,
/// which needs its structure, is the sim's to judge (`Sim::check_enter`, `Sim::board`). `false` for anything else.
pub fn enterable(o: &Object) -> bool {
    match def_of(o).map(|def| def.archetype) {
        Some(CarrierArchetype::Ground { .. }) => loads(o, None),
        Some(CarrierArchetype::Landing { .. } | CarrierArchetype::Docked { .. }) => true,
        None => false,
    }
}

/// Whether a carrier whose hold is `def` lands to load and to unload (a Landing carrier).
pub fn lands(def: &CarrierDef) -> bool {
    matches!(def.archetype, CarrierArchetype::Landing { .. })
}

/// Whether a carrier whose hold is `def` takes the Load input (`OrderKind::Load`; `systems/mechanics/carrying.md >
/// Loading`: "only where the archetype or carrier gives it").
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
/// if it boards at all: `None` for a unit of a base the hold doesn't list, and for anything but a unit.
pub fn places(def: &CarrierDef, kind: ObjectKind) -> Option<u32> {
    def.places_of(kind.def().unit.as_ref()?.base)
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

/// (M6-R3b) The spots of row `row` (0 the nearest) along the side of `dock` that Docked carrier `carrier`, docked on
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
