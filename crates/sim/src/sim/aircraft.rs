//! The aircraft that rearm, in the game (`crate::aircraft`): a Rebase,
//! applied as it is given ([`Sim::rebase`]); and the return of the aircraft whose last round went in phase 5e
//! ([`Sim::send_home`]). An Airfield's new aircraft, landed on a free slot and assigned to it, and the
//! landings are `sim/landing.rs`'s (`Sim::release_onto_slot`, `Sim::step_landings`).

use glam::Vec2;

use crate::aircraft;
use crate::defs::Rearm;
use crate::ids::ObjectId;
use crate::network::{self, Paths};
use crate::object::Object;
use crate::orders::OrderKind;
use crate::sim::Sim;

impl Sim {
    /// A Rebase of aircraft `id` to `airfield`, applied as it is given (`Sim::give_order`): the aircraft is then flying
    /// to its new base: whether the aircraft takes the order. One assigned to it already does; another does if
    /// `airfield` is an Airfield of its owner's in operation with room for it (`aircraft::room`), and is assigned to it
    /// now. The gate let through as many as it had room for; this checks again for a rally point's order, which no gate
    /// judges, and for the units of a command after which the Airfield has filled.
    pub(super) fn rebase(&mut self, id: ObjectId, airfield: ObjectId) -> bool {
        let Some(o) = self.objects.get(&id).filter(|o| o.aircraft.is_some()) else {
            return false;
        };
        if aircraft::base_of(o) == Some(airfield) {
            return true;
        }
        let owner = o.owner;
        let fits = (self.objects.get(&airfield)).is_some_and(|a| a.owner == owner && aircraft::is_airfield(a))
            && aircraft::room(&self.objects, airfield) > 0;
        if let Some(state) = (self.objects.get_mut(&id))
            .and_then(|o| o.aircraft.as_mut())
            .filter(|_| fits)
        {
            state.base = Some(airfield);
        }
        fits
    }

    /// The aircraft whose last round went in this tick's phase 5e (`emptied`, `combat::step`) fly home by themselves,
    /// each by its rearming archetype (`AmmoDef::rearm`), still in the game; one killed in the tick gets nothing. After
    /// the removal of the dead.
    /// - **Assigned base** (`systems/mechanics/aircraft_landing.md > Assigned base`): one with a base gets a Return to
    ///   Base in place of its orders, which any other order replaces in turn. An order Shift-queued behind the return
    ///   itself starts as it lands (`orders::air_base`). One unassigned, by its Airfield's fall in the tick or before,
    ///   gets nothing until reassigned.
    /// - **Network base** (`systems/mechanics/aircraft_landing.md > Network base`): an Enter into the nearest Tunnel it
    ///   can land in ([`Sim::network_base`]), in place of its orders; with none it gets nothing, and circles where it is
    ///   as a Glider at rest does (`movement::glider`).
    pub(super) fn send_home(&mut self, emptied: &[ObjectId]) {
        for &id in emptied {
            let Some(o) = self.objects.get(&id) else {
                continue;
            };
            let home = match aircraft::def_of(o.kind).map(|def| def.rearm) {
                Some(Rearm::Assigned) => aircraft::base_of(o).map(|_| OrderKind::ReturnToBase),
                Some(Rearm::Network { .. }) => self.network_base(o).map(OrderKind::Enter),
                None => None,
            };
            if let Some(kind) = home {
                self.give_order(&[id], kind, false);
            }
        }
    }

    /// The structure aircraft `o` lands into to rearm in its network (`systems/mechanics/aircraft_landing.md > Network
    /// base`): of its owner's Tunnels that let it in by their air doors (`network::lets_in`, `network::uses_air_doors`),
    /// the one whose air entry door's spot (`network::door_spot`) is nearest its centre, ties to the lower id. None for
    /// an aircraft that uses no air doors, or with no such Tunnel.
    pub(super) fn network_base(&self, o: &Object) -> Option<ObjectId> {
        if o.owner.is_none() || !network::uses_air_doors(o.kind) {
            return None;
        }
        let half = o.def().half_extents().unwrap_or(Vec2::ZERO);
        let mut nearest: Option<(f32, ObjectId)> = None;
        for tunnel in self.objects.values() {
            if tunnel.owner != o.owner || tunnel.tunnel.is_none() || network::lets_in(tunnel, o.kind).is_err() {
                continue;
            }
            let Some(paths) = Paths::of_object(tunnel) else {
                continue;
            };
            let far = o
                .pos
                .distance_squared(network::door_spot(&self.map, paths.air_entry, half));
            if nearest.is_none_or(|(best, _)| far < best) {
                nearest = Some((far, tunnel.id));
            }
        }
        nearest.map(|(_, id)| id)
    }
}

#[cfg(test)]
mod tests;
