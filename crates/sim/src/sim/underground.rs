//! Surface's check (`crate::underground`): at the gate, and as a Surface that starts later takes its first frame.

use super::Sim;
use super::gate::Reject;
use crate::defs::ObjectKind;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::orders::OrderKind;
use crate::{underground, vehicle_deploy};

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
    /// is, its queued orders going on from the next tick, with a `SimEvent::OrderDropped`.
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
        if let Some(orders) = &mut o.orders {
            orders.current = None;
        }
        self.events.push(SimEvent::OrderDropped {
            unit: id,
            order: OrderKind::VehicleDeploy { into },
        });
        false
    }
}
