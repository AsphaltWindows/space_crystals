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
//! - **Hidden** from every player but its owner, by its type (`vision::Hiding::of_kind`): the others neither see nor
//!   record it, and so can't target it (`systems/combat.md > ValidTarget` 2). Area damage still hits it
//!   (`combat::area`). Nothing hidden blocks it, so its moves reveal nothing.
//! - **Surface's check** (`Sim::check_surface`): the tile itself, not a path. The surfaced type's Silhouette, where
//!   the unit stands and facing as it does, must lie on tiles its surface grid lets it onto (a tracked vehicle's: not
//!   Rugged, not water, no building), and overlap no above-ground unit; an expansion is no obstacle, nor is a plateau
//!   that no ground path reaches. The gate judges a Surface given without Shift (`Sim::check_surfaces`, its refusal
//!   the reason); a Surface that starts later, Shift-queued or held, is judged as its first frame is taken
//!   (`Sim::step_vehicle_deploys`): refused, its order ends with a `SimEvent::OrderDropped`, the usual feedback, and
//!   the unit stays underground where it is, neither waiting nor moved.

use crate::defs::{Domain, ObjectKind};
use crate::object::Object;
use crate::orders::{Behaviour, OrderKind};
use crate::vehicle_deploy;

/// Whether a `kind` unit is underground: its type's Domain is Underground (`UnitDef::domain`). `false` for a type
/// that isn't a unit.
pub fn is_underground(kind: ObjectKind) -> bool {
    kind.def()
        .unit
        .as_ref()
        .is_some_and(|unit| unit.domain() == Domain::Underground)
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

/// The type `o` surfaces into, if its current order is a Surface none of whose frames is done yet: the one its
/// check waits for (module docs).
pub(crate) fn surface_to_start(o: &Object) -> Option<ObjectKind> {
    let active = o.orders.as_ref()?.current.as_ref()?;
    match (active.order.kind, &active.state) {
        (OrderKind::VehicleDeploy { into }, Behaviour::VehicleDeploy(progress))
            if progress.ticks_done() == 0 && surfaces(o.kind, into) =>
        {
            Some(into)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
