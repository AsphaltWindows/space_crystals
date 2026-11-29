//! Surface's check (`crate::underground`): at the gate, and as a Surface that starts later takes its first frame; and
//! the Surface an Enter while burrowed puts ahead of it.

use super::Sim;
use super::gate::Reject;
use crate::defs::ObjectKind;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::orders::OrderKind;
use crate::{network, underground, vehicle_deploy};

impl Sim {
    /// Whether unit `unit` may surface into an `into` where it stands (`crate::underground`, Surface's check): the
    /// surfaced type's Silhouette there, facing as the unit does, fits as a unit put on the map fits
    /// (`Sim::check_unit_fits_facing`: its grid's tiles, this tick's blocking footprints and the units of its layer),
    /// else [`Reject::Blocked`] or [`Reject::Occupied`]. The unit itself is underground, in no layer.
    pub(crate) fn check_surface(&self, unit: ObjectId, into: ObjectKind) -> Result<(), Reject> {
        let Some(o) = self.objects.get(&unit) else {
            return Ok(());
        };
        self.check_unit_fits_facing(into, o.pos, o.facing, None)
    }

    /// The gate's part of Surface's check (`orders::Steps::check` of `OrderKind::VehicleDeploy`), given `units`, the
    /// player's units that take orders: each that would surface into `into` now, its order given without Shift
    /// (`queued` false) to a unit that doesn't deploy, must pass [`Sim::check_surface`]; the others pass on to the
    /// gate's next filters. If every unit that would surface is refused and no other unit is left, the first one's
    /// refusal is the order's.
    pub(crate) fn check_surfaces(
        &self,
        units: Vec<ObjectId>,
        into: ObjectKind,
        queued: bool,
    ) -> Result<Vec<ObjectId>, Reject> {
        if queued {
            return Ok(units);
        }
        let mut refused = None;
        let kept: Vec<ObjectId> = (units.into_iter())
            .filter(|&id| {
                let Some(o) = self.objects.get(&id) else {
                    return true;
                };
                if !underground::surfaces(o.kind, into) || vehicle_deploy::is_deploying(o) {
                    return true;
                }
                let check = self.check_surface(id, into);
                if let Err(why) = check {
                    refused.get_or_insert(why);
                }
                check.is_ok()
            })
            .collect();
        match (kept.is_empty(), refused) {
            (true, Some(why)) => Err(why),
            _ => Ok(kept),
        }
    }

    /// Unit `id`'s Surface into an `into` is about to take its first frame (`Sim::step_vehicle_deploys`): whether
    /// Surface's check lets it ([`Sim::check_surface`]). If not, its order ends: the unit stays underground where it
    /// is, its queued orders going on from the next tick, with a `SimEvent::OrderDropped`. The Enter it surfaced
    /// for ([`Sim::surface_ahead`]), queued next in the same order group, is dropped with it, with its own
    /// `SimEvent::OrderDropped`: Placeholder (not in the design: what an Enter does whose Surface is refused).
    pub(super) fn surface_starts(&mut self, id: ObjectId, into: ObjectKind) -> bool {
        if self.check_surface(id, into).is_ok() {
            return true;
        }
        let Some(o) = self.objects.get_mut(&id) else {
            return false;
        };
        if let Some(mover) = &mut o.mover {
            mover.stop();
        }
        let mut dropped = vec![OrderKind::VehicleDeploy { into }];
        if let Some(orders) = &mut o.orders {
            let group = orders.current.take().map(|active| active.order.group);
            let entry =
                |next: &&crate::orders::Order| Some(next.group) == group && matches!(next.kind, OrderKind::Enter(_));
            if let Some(next) = orders.queue.front().filter(entry) {
                dropped.push(next.kind);
                orders.queue.pop_front();
            }
        }
        for order in dropped {
            self.events.push(SimEvent::OrderDropped { unit: id, order });
        }
        false
    }

    /// The Surface unit `id` takes ahead of an order of `kind` given to it now (`Sim::give_order`), if any: an Enter
    /// onto a Tunnel, the unit underground when the order runs, as its deploys before it leave it
    /// (`vehicle_deploy::kind_then`), surfaces first where it is, then drives in (`crate::underground`, an Enter while
    /// burrowed). The Surface is given as the Enter would be, the Enter queued behind it in the same order group.
    pub(super) fn surface_ahead(&self, id: ObjectId, kind: OrderKind) -> Option<OrderKind> {
        let OrderKind::Enter(target) = kind else {
            return None;
        };
        if !self.objects.get(&target).is_some_and(network::is_exit) {
            return None;
        }
        let then = vehicle_deploy::kind_then(self.objects.get(&id)?);
        let into = vehicle_deploy::def_of(then)?.into;
        underground::surfaces(then, into).then_some(OrderKind::VehicleDeploy { into })
    }
}
