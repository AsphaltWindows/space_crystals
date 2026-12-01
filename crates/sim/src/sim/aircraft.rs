//! The aircraft that rearm, in the game (`crate::aircraft`): a Rebase,
//! applied as it is given ([`Sim::rebase`]); and the return of the aircraft whose last round went in phase 5e
//! ([`Sim::send_home`]). An Airfield's new aircraft, landed on a free slot and assigned to it, and the
//! landings are `sim/landing.rs`'s (`Sim::release_onto_slot`, `Sim::step_landings`).

use glam::Vec2;

use crate::aircraft;
use crate::defs::Rearm;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::network::{self, Paths, services};
use crate::object::Object;
use crate::orders::OrderKind;
use crate::orders::state::{AttackOrder, Behaviour, Enter, Home};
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
                // Its Attack standing, it flies home with it, its queue after it (`Sim::rearm_for_attack`).
                Some(Rearm::Network { .. }) if attacking(o) => {
                    self.rearm_for_attack(id, false);
                    continue;
                }
                Some(Rearm::Network { .. }) => self.network_base(o).map(OrderKind::Enter),
                None => None,
            };
            if let Some(kind) = home {
                self.give_order(&[id], kind, false);
            }
        }
    }

    /// The step right after phase 5a, after the failed Attacks (`sim/too_close.rs`): each aircraft from before this
    /// tick (`first_new`) out of ammo that rearms in its network (`aircraft::unarmed_in_network`), in id order, by
    /// `factions/syndicate/units/specter.md > Attack`, with its Out of ammo rule:
    /// - **On an Attack or an Attack Ground** not yet flying home: it flies home with it ([`Sim::rearm_for_attack`]),
    ///   or without a Tunnel to rearm in drops it (`SimEvent::OrderDropped`) and goes on to its next order.
    /// - **Idle** (no order, none queued): an Enter into its [`Sim::network_base`]; with none it circles. One that
    ///   stays out (`AircraftState::stays_out`, ejected with no Vault) circles too, until its owner has a Vault in
    ///   operation: then it flies home.
    ///
    /// One whose process holds its orders (`Object::holds_orders`) waits for its end.
    pub(super) fn step_unarmed(&mut self, first_new: ObjectId) {
        let mut attacks = Vec::new();
        let mut idle = Vec::new();
        for (&id, o) in self.objects.range(..first_new) {
            if o.aircraft.is_none() || !aircraft::unarmed_in_network(o) || o.holds_orders() {
                continue;
            }
            let Some(orders) = &o.orders else {
                continue;
            };
            match &orders.current {
                Some(_) if attacking(o) => attacks.push(id),
                None if orders.queue.is_empty() => idle.push(id),
                _ => {}
            }
        }
        for id in attacks {
            self.rearm_for_attack(id, true);
        }
        for id in idle {
            let Some(o) = self.objects.get(&id) else {
                continue;
            };
            if o.aircraft.is_some_and(|state| state.stays_out) {
                if !o
                    .owner
                    .is_some_and(|owner| services::has_vault(self.objects.values(), owner))
                {
                    continue;
                }
                if let Some(state) = self.objects.get_mut(&id).and_then(|o| o.aircraft.as_mut()) {
                    state.stays_out = false;
                }
            }
            if let Some(tunnel) = self.objects.get(&id).and_then(|o| self.network_base(o)) {
                self.give_order(&[id], OrderKind::Enter(tunnel), false);
            }
        }
    }

    /// Aircraft `id`, out of ammo and rearming in its network, holds an Attack (`factions/syndicate/units/specter.md >
    /// Attack`): carrying it out means rearming first, so it flies to its [`Sim::network_base`] with
    /// the Attack standing (`AttackOrder::home`) and its queue kept behind it: the Attack ends as its target is
    /// destroyed, the next order starting, and going in wipes them all. An Attack Ground, whose location is never
    /// destroyed, gets the Enter in place of its orders. With no such Tunnel the attack is dropped, with its
    /// `SimEvent::OrderDropped` if `feedback`, and the next order starts in the next phase 5a.
    pub(super) fn rearm_for_attack(&mut self, id: ObjectId, feedback: bool) {
        let base = self.objects.get(&id).and_then(|o| self.network_base(o));
        let Some(o) = self.objects.get_mut(&id) else {
            return;
        };
        let Some(active) = o.orders.as_mut().and_then(|orders| orders.current.as_mut()) else {
            return;
        };
        let order = active.order.kind;
        match (order, &mut active.state, base) {
            (OrderKind::Attack(_), Behaviour::Attack(state), Some(tunnel)) => {
                state.home = Some(Home {
                    tunnel,
                    flying: false,
                    entry: Enter::default(),
                });
                return;
            }
            (OrderKind::AttackGround(_), _, Some(tunnel)) => {
                self.give_order(&[id], OrderKind::Enter(tunnel), false);
                return;
            }
            (OrderKind::Attack(_) | OrderKind::AttackGround(_), _, None) => {}
            _ => return,
        }
        if let Some(orders) = &mut o.orders {
            orders.current = None;
        }
        if let Some(mover) = &mut o.mover {
            mover.stop();
        }
        if feedback {
            self.events.push(SimEvent::OrderDropped { unit: id, order });
        }
    }

    /// Whether `o`'s ammo lets it take an Attack or an Attack Ground (`Reject::OutOfAmmo` otherwise): it is armed
    /// (`aircraft::armed`), or it rearms in its network, with a Tunnel to rearm in or not: as the order starts, it
    /// flies there first, or with none drops it ([`Sim::step_unarmed`], `factions/syndicate/units/specter.md >
    /// Attack`). The gate's rule, which the client's panel reads.
    pub fn takes_attack_for_ammo(&self, o: &Object) -> bool {
        aircraft::armed(o) || aircraft::unarmed_in_network(o)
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

    /// The order a Return to Base gives aircraft `o` as it is applied, by its rearming archetype (`AmmoDef::rearm`):
    /// - **Network base** (`systems/mechanics/aircraft_landing.md > Network base`): an Enter into its
    ///   [`Sim::network_base`], the nearest now; none without one.
    /// - **Assigned base** (`systems/mechanics/aircraft_landing.md > Assigned base`): the Return to Base itself, with a
    ///   base (`aircraft::base_of`); none without one.
    ///
    /// The gate refuses the order to an aircraft this gives none (`Sim::check_return`).
    pub(super) fn return_order(&self, o: &Object) -> Option<OrderKind> {
        match aircraft::rearms_in_network(o.kind) {
            true => self.network_base(o).map(OrderKind::Enter),
            false => aircraft::base_of(o).map(|_| OrderKind::ReturnToBase),
        }
    }
}

/// Whether `o`'s current order is an Attack on an object not yet flying home (`AttackOrder::home`), or an Attack
/// Ground.
fn attacking(o: &Object) -> bool {
    let active = o.orders.as_ref().and_then(|orders| orders.current.as_ref());
    active.is_some_and(|active| {
        matches!(
            (active.order.kind, &active.state),
            (OrderKind::Attack(_), Behaviour::Attack(AttackOrder { home: None, .. })) | (OrderKind::AttackGround(_), _)
        )
    })
}

#[cfg(test)]
mod tests;
