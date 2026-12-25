//! The underground layer (`systems/units.md > DrillUnit`, `systems/units.md > UnitCollision > Underground Collision`;
//! `factions/syndicate/units/subterranean_transport.md`): the rules of a unit whose type's Domain is Underground
//! (`UnitDef::domain`), the burrowed Subterranean Transport so far, and its way in and out, a vehicle deploy pair
//! (`crate::vehicle_deploy`: Burrow is the surfaced type's deploy into the underground one, Surface the way back).
//!
//! - **Its path** is its grid's, the drillable tiles' (`NavClass::Underground`), which no footprint blocks: it drives
//!   under buildings and cliffs, through the expansions of any player, a lowered pop-up turret and the mines.
//! - **No collision** (`Domain::hard_collision`): it is in no collision layer (`movement::scratch::layer_of`), so it
//!   passes through the other underground units and every surface unit, and none of them through it; nor does it
//!   crush (`UnitDef::crushes`, its base's).
//! - **Hidden** from every player but its owner, by its type (`vision::Hiding::of_kind`), while it is below ground
//!   ([`below_ground`]): the others neither see nor record it, and so can't target it (`systems/combat.md >
//!   ValidTarget` 2). Area damage still hits it (`combat::area`). Nothing hidden blocks it, so its moves reveal
//!   nothing.
//! - **The drive** (`vehicle_deploy::drive`; `factions/syndicate/units/subterranean_transport.md > Burrowing and
//!   surfacing drive it forward one length`): its Burrow and its Surface each move it one of its lengths straight
//!   ahead over their frames, so that it ends each one length ahead. Meanwhile it stands, for the ground units and
//!   for placements, on its drive's surface end ([`surface_pos`]): where it burrows from, its part above ground never
//!   leaving that spot, and the spot it surfaces onto. Its position, where it is seen and hit, moves on evenly.
//! - **Burrow's check** (`Sim::check_dig`): the underground type's Silhouette where the Burrow leaves it, one length
//!   ahead, must lie on drillable tiles (its grid's, `NavClass::Underground`); what stands on the surface there is no
//!   obstacle, as it passes beneath it. Judged as Surface's is, at the gate and as it starts.
//! - **On the surface from the start of its surfacing** (`systems/units.md > UnitCollision > Underground Collision`,
//!   `systems/mechanics/stealth_and_detection.md > Hidden`): from the frame its spot is reserved ([`reserves`]) it is
//!   hidden from no one (`vision::Hiding::own`), a Ground target (`combat::object_domain`, `systems/combat.md >
//!   ValidTarget` 3) and the Disable's (`disable::takes`, `systems/mechanics/disable.md > Rules`), though its type,
//!   and so its mode, stay the underground one until it is up. Burrowing needs nothing of its own: the unit's type is
//!   the surfaced one until it is underground.
//! - **Surface's check** (`Sim::check_dig`): the tile itself, not a path. The surfaced type's Silhouette, where the
//!   Surface leaves it (one length ahead) and facing as it does, must lie on tiles its surface grid lets it onto (a
//!   tracked vehicle's: not Rugged, not water, no building), and overlap no above-ground unit; an expansion is no
//!   obstacle, nor is a plateau that no ground path reaches. The gate judges a Surface given without Shift
//!   (`Sim::check_digs`, its refusal the reason); a Surface that starts later, Shift-queued or held, is judged as its
//!   first frame is taken (`Sim::step_vehicle_deploys`): refused, its order ends with a `SimEvent::OrderDropped`, the
//!   usual feedback, and the unit stays underground where it is, neither waiting nor moved.
//! - **Reserved while surfacing** (`systems/units.md > UnitCollision > Underground Collision`): from the frame its
//!   check passes until it is up ([`reserves`]), the unit stands in the ground layer as an obstacle that never moves
//!   (`movement::scratch::obstacle_layer`), its Silhouette the surfaced type's on the spot it surfaces onto, so that a
//!   ground unit can't move onto that spot and is held back at its edge. A refused Surface reserves nothing.
//! - **An Enter while burrowed** (`factions/syndicate/units/subterranean_transport.md > Entering the Tunnel Network
//!   loaded`): an Enter onto a Tunnel given to a unit that is underground when the order runs puts a Surface of its own
//!   ahead of it, one order with it (`Sim::surface_ahead`); it never enters from below. Refused where it is as it
//!   starts, the Surface moves on (`Sim::surface_on_the_way`): one search plans the unit's underground route to the
//!   Tunnel's entry path, and a Move to the first tile on it from whose centre, facing the way it drives there,
//!   Surface's check passes (its spot one length ahead), goes ahead of the Surface. There the Surface is checked again
//!   as it starts, and refused, moves on along the route from where the unit stands. With no such tile on the route,
//!   the Surface's Enter is dropped with it, the usual feedback for each, and the unit stays underground where it is.
//! - **Held orders** are the deploy model's (`crate::vehicle_deploy`): each is checked against the type the unit
//!   becomes, so an Unload All given while it burrows is dropped (`carry::loads`: above ground only), and one given
//!   while it surfaces runs once it is up. Its passengers stay aboard throughout.

use glam::Vec2;

use crate::defs::{Domain, ObjectKind};
use crate::object::Object;
use crate::orders::{Behaviour, OrderKind};
use crate::vehicle_deploy;

/// Where `o` stands on the surface (module docs, the drive): a unit whose deploy drives it into or out of the ground
/// stands there on its drive's surface end, where it burrows from (`vehicle_deploy::start_pos`) or where it surfaces
/// (`vehicle_deploy::end_pos`): the ground units collide with it there, and a placement takes that spot. Any other
/// object where it is.
pub fn surface_pos(o: &Object) -> Vec2 {
    match vehicle_deploy::under_way(o) {
        Some((into, _)) if vehicle_deploy::drive(o.kind) > 0.0 && is_underground(into) => vehicle_deploy::start_pos(o),
        Some((into, _)) if vehicle_deploy::drive(o.kind) > 0.0 && surfaces(o.kind, into) => vehicle_deploy::end_pos(o),
        _ => o.pos,
    }
}

/// Whether a `kind` unit is underground: its type's Domain is Underground (`UnitDef::domain`). `false` for a type
/// that isn't a unit.
pub fn is_underground(kind: ObjectKind) -> bool {
    kind.def()
        .unit
        .as_ref()
        .is_some_and(|unit| unit.domain() == Domain::Underground)
}

/// Whether a `kind` unit's vehicle deploy into `into` is a Burrow or a Surface: into or out of the ground.
pub fn digs(kind: ObjectKind, into: ObjectKind) -> bool {
    is_underground(kind) != is_underground(into) && vehicle_deploy::deploys_into(kind, into)
}

/// Whether a `kind` unit's vehicle deploy into `into` is a Surface: from underground to above ground.
pub fn surfaces(kind: ObjectKind, into: ObjectKind) -> bool {
    is_underground(kind) && !is_underground(into) && vehicle_deploy::deploys_into(kind, into)
}

/// Whether a vehicle deploy into `into` is a Surface, by `into` alone: `into`'s own deploy leads underground, as the
/// Transport's Burrow does. The client names an R by it.
pub fn surfaces_into(into: ObjectKind) -> bool {
    !is_underground(into) && vehicle_deploy::def_of(into).is_some_and(|deploy| is_underground(deploy.into))
}

/// Whether `o` is surfacing with its spot reserved (module docs): its current order is a Surface whose first frame is
/// done, Surface's check passed (`Sim::step_vehicle_deploys`), until it is up. The ground units collide with it as an
/// obstacle (`movement::scratch::obstacle_layer`).
pub fn reserves(o: &Object) -> bool {
    reserved_as(o).is_some()
}

/// Whether `o` is below ground now: a unit of an underground type ([`is_underground`]) that hasn't started surfacing
/// ([`reserves`]). Only such a unit is hidden by its type, out of the Ground attacks' reach and no Disable's target
/// (module docs); `false` for any other object.
pub fn below_ground(o: &Object) -> bool {
    is_underground(o.kind) && !reserves(o)
}

/// The type `o` surfaces into while its spot is reserved ([`reserves`]): a placement takes the spot as that ground
/// unit's (`placement::Occupant::of`), so that nothing is built on it until it is up.
pub fn reserved_as(o: &Object) -> Option<ObjectKind> {
    let (into, progress) = vehicle_deploy::under_way(o)?;
    (progress.ticks_done() > 0 && surfaces(o.kind, into)).then_some(into)
}

/// The type `o` burrows or surfaces into, if its current order is a Burrow or a Surface none of whose frames is done
/// yet: the one its check waits for (module docs).
pub(crate) fn dig_to_start(o: &Object) -> Option<ObjectKind> {
    let active = o.orders.as_ref()?.current.as_ref()?;
    match (active.order.kind, &active.state) {
        (OrderKind::VehicleDeploy { into }, Behaviour::VehicleDeploy(progress))
            if progress.ticks_done() == 0 && digs(o.kind, into) =>
        {
            Some(into)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
