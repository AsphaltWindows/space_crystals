//! Burrow's and Surface's checks (`crate::underground`): at the gate, and as a Burrow or a Surface that starts later
//! takes its first frame; and the Surface an Enter while burrowed puts ahead of it, moved on along its route where it
//! can't surface.

use glam::Vec2;

use super::Sim;
use super::gate::Reject;
use crate::defs::ObjectKind;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::network::EntryPath;
use crate::orders::{MAX_QUEUED_ORDERS, Order, OrderKind, Target};
use crate::shape::Shape;
use crate::{math, nav, network, underground, vehicle_deploy};

impl Sim {
    /// Whether unit `unit` may burrow or surface into an `into` (`crate::underground`, Burrow's and Surface's checks):
    /// `into`'s Silhouette where the deploy leaves it (`vehicle_deploy::end_pos`, one length ahead for the Transport),
    /// facing as the unit does, fits as a unit put on the map fits (`Sim::check_unit_fits_facing`), else
    /// [`Reject::Blocked`] or [`Reject::Occupied`]: for a Surface, the surfaced type's grid's tiles, this tick's
    /// blocking footprints and the units of its layer, the unit itself underground, in no layer; for a Burrow, the
    /// underground grid's tiles alone, the drillable ones.
    pub(crate) fn check_dig(&self, unit: ObjectId, into: ObjectKind) -> Result<(), Reject> {
        let Some(o) = self.objects.get(&unit) else {
            return Ok(());
        };
        self.check_unit_fits_facing(into, vehicle_deploy::end_pos(o), o.facing, None)
    }

    /// The gate's part of Burrow's and Surface's checks (`orders::Steps::check` of `OrderKind::VehicleDeploy`), given
    /// `units`, the player's units that take orders: each that would burrow or surface into `into` now, its order
    /// given without Shift (`queued` false) to a unit that doesn't deploy, must pass [`Sim::check_dig`]; the others
    /// pass on to the gate's next filters. If every unit that would burrow or surface is refused and no other unit is
    /// left, the first one's refusal is the order's.
    pub(crate) fn check_digs(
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
                if !underground::digs(o.kind, into) || vehicle_deploy::is_deploying(o) {
                    return true;
                }
                let check = self.check_dig(id, into);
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

    /// Unit `id`'s Burrow or Surface into an `into` is about to take its first frame (`Sim::step_vehicle_deploys`):
    /// whether its check lets it ([`Sim::check_dig`]). If not, and it surfaces for the Enter queued next in the
    /// same order group ([`Sim::surface_ahead`]), it drives on underground to the first spot on its way that passes
    /// ([`Sim::surface_on_the_way`]): a Move there goes ahead of the Surface, one order with it, and the Surface is
    /// checked again as it starts there. Else its order ends: the unit stays where it is, its queued orders going on
    /// from the next tick, with a `SimEvent::OrderDropped`, and such an Enter is dropped with it, with its own.
    pub(super) fn dig_starts(&mut self, id: ObjectId, into: ObjectKind) -> bool {
        if self.check_dig(id, into).is_ok() {
            return true;
        }
        let surfacing = self
            .objects
            .get(&id)
            .is_some_and(|o| underground::surfaces(o.kind, into));
        let spot = self.surface_on_the_way(id, into).filter(|_| surfacing);
        let Some(o) = self.objects.get_mut(&id) else {
            return false;
        };
        if let Some(mover) = &mut o.mover {
            mover.stop();
        }
        if let (Some(spot), Some(orders)) = (spot, &mut o.orders)
            && let Some(active) = orders.current.take()
        {
            let to = Order {
                kind: OrderKind::Move(Target::Point(spot)),
                group: active.order.group,
                slot: None,
            };
            orders.queue.push_front(active.order);
            orders.queue.push_front(to);
            return false;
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

    /// Where unit `id`, underground, its Surface into an `into` refused where it stands, surfaces on its way to the
    /// Tunnel of the Enter it surfaces for, queued next in the same order group (`crate::underground`, an Enter while
    /// burrowed): its route is its grid's tile path (A*) to the spot of the Tunnel's entry path, and the spot the
    /// centre of the first tile on it after its own from which Surface's check passes, facing the way it drives onto
    /// that tile: the check's spot is where the Surface leaves it, its drive ahead of there
    /// (`vehicle_deploy::drive`). `None` with no such Enter, no route, no tile that passes, or no room in its queue
    /// for the Move there. One search, as the Surface starts.
    fn surface_on_the_way(&self, id: ObjectId, into: ObjectKind) -> Option<Vec2> {
        let o = self.objects.get(&id)?;
        let orders = o.orders.as_ref()?;
        let group = orders.current.as_ref()?.order.group;
        let next = orders.queue.front().filter(|next| next.group == group)?;
        let OrderKind::Enter(target) = next.kind else {
            return None;
        };
        if orders.queue.len() + 2 > MAX_QUEUED_ORDERS {
            return None;
        }
        let path = EntryPath::of_object(self.objects.get(&target).filter(|t| network::is_exit(t))?)?;
        let goal = path.stand(Shape::silhouette(into, Vec2::ZERO, math::vector_angle(-path.outward)).bound_half());
        let def = o.kind.def();
        let class = def.unit.as_ref()?.nav_class()?;
        let size = nav::size_class(def.silhouette()?);
        let (_, grid) = self.nav.plan_grid(o.owner, class, size, o.pos)?;
        let route = nav::Search::new().astar(grid, grid.tile_of(o.pos), grid.tile_of(goal), &[])?;
        let drive = vehicle_deploy::drive(o.kind);
        let mut from = grid.center(*route.tiles.first()?);
        route.tiles.iter().skip(1).find_map(|&tile| {
            let at = grid.center(tile);
            let facing = math::vector_angle(at - from);
            from = at;
            let end = at + math::facing_vector(facing) * drive;
            (self.check_unit_fits_facing(into, end, facing, None).is_ok()).then_some(at)
        })
    }
}
