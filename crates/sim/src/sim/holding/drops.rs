//! The Drop's steps in a game (`crate::paradrop`): the gate's rule, the jumps and the falls, in the economy phase
//! beside the unloads (`sim/holding/carriers.rs`), after 5d, so that a unit never moves in the tick it appears, and
//! before 5f, which sees it.

use glam::Vec2;

use crate::carry;
use crate::defs::ObjectKind;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::landing;
use crate::math;
use crate::orders::{Behaviour, OrderKind};
use crate::paradrop::Fall;
use crate::sim::{Reject, Sim};

impl Sim {
    /// The gate's rule for a Drop (`OrderKind::Drop`): the carriers with a Paradrop (`CarrierDef::paradrop`) take it,
    /// the others ignore it; with none, [`Reject::LacksAbility`]. One with nothing aboard takes it too: it flies there.
    pub(in crate::sim) fn check_drop(&self, units: Vec<ObjectId>) -> Result<Vec<ObjectId>, Reject> {
        let takes = |id: &ObjectId| {
            (self.objects.get(id)).is_some_and(|o| carry::def_of(o).is_some_and(|def| def.paradrop.is_some()))
        };
        let carriers: Vec<ObjectId> = units.into_iter().filter(takes).collect();
        if carriers.is_empty() {
            return Err(Reject::LacksAbility);
        }
        Ok(carriers)
    }

    /// The falls (`crate::paradrop`): each falling unit's frame, those done landing where they are.
    pub(in crate::sim) fn step_falls(&mut self) {
        for o in self.objects.values_mut() {
            if o.fall.as_mut().is_some_and(Fall::step) {
                o.fall = None;
            }
        }
    }

    /// The Drops (`crate::paradrop`): each carrier before `first_new` whose Drop is due (`Behaviour::Drop`: there,
    /// and its interval since the last jump waited out), in id order, lets its next passenger jump ([`Sim::jump`]);
    /// one with no spot stays aboard, skipped. Once each passenger had its turn the order ends.
    pub(in crate::sim) fn step_drops(&mut self, first_new: ObjectId) {
        let tick = self.tick;
        let due: Vec<(ObjectId, u32)> = (self.objects.range(..first_new))
            .filter_map(|(&id, o)| {
                let active = o.orders.as_ref()?.current.as_ref()?;
                match (active.order.kind, &active.state) {
                    (
                        OrderKind::Drop(_),
                        &Behaviour::Drop {
                            next: Some(at),
                            skipped,
                            ..
                        },
                    ) if at <= tick => Some((id, skipped)),
                    _ => None,
                }
            })
            .collect();
        for (carrier, skipped) in due {
            let def = (self.objects.get(&carrier)).and_then(|o| carry::def_of(o)?.paradrop);
            let next = (self.passengers(carrier).get(skipped as usize)).map(|held| (held.object.id, held.object.kind));
            let state = match (def, next) {
                (Some(def), Some((unit, kind))) => {
                    let skipped = skipped + u32::from(!self.jump(carrier, unit, kind, def.fall));
                    let left = self.passengers(carrier).len() > skipped as usize;
                    left.then_some(Behaviour::Drop {
                        sent: true,
                        next: Some(tick + def.interval.max(1)),
                        skipped,
                    })
                }
                _ => None,
            };
            self.set_drop(carrier, state);
        }
    }

    /// `carrier`'s Drop goes on in `state`, or with `None` ends, its queued orders going on from the next tick.
    fn set_drop(&mut self, carrier: ObjectId, state: Option<Behaviour>) {
        let Some(orders) = self.objects.get_mut(&carrier).and_then(|o| o.orders.as_mut()) else {
            return;
        };
        match (state, orders.current.as_mut()) {
            (Some(state), Some(active)) => active.state = state,
            _ => orders.current = None,
        }
    }

    /// Passenger `unit` of type `kind` jumps out of `carrier` (`crate::paradrop`): onto the first spot of a Field
    /// landing's search round the carrier's point on the map where it fits facing as the carrier does
    /// (`Sim::check_unit_fits_facing`), falling there for `frames` frames, with a `SimEvent::Unloaded`. Whether it
    /// found one: without, it stays aboard.
    fn jump(&mut self, carrier: ObjectId, unit: ObjectId, kind: ObjectKind, frames: u32) -> bool {
        let Some(o) = self.objects.get(&carrier) else {
            return false;
        };
        let (from, facing) = (self.map.clamp_point(o.pos), o.facing);
        let fits = |p: Vec2| self.map.contains_point(p) && self.check_unit_fits_facing(kind, p, facing, None).is_ok();
        let Some(spot) = landing::field_points(from).find(|&p| fits(p)) else {
            return false;
        };
        if !self.put_on_map(unit, spot, math::facing_vector(facing)) {
            return false;
        }
        if let Some(out) = self.objects.get_mut(&unit) {
            out.facing = facing;
            out.prev_facing = facing;
            out.fall = Some(Fall::new(frames));
        }
        self.events.push(SimEvent::Unloaded { unit, carrier });
        true
    }
}
