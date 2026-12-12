//! The Transport in a game (`crate::transport`): the freeze at the cast ([`Sim::freeze`]), the arrivals
//! ([`Sim::step_transports`]) and the client's query ([`Sim::transport_of`]).

use glam::Vec2;

use super::Sim;
use super::holding::drops::nearest_spot;
use crate::combat::AttackPhase;
use crate::defs::{Domain, ObjectKind};
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::math;
use crate::shape::Shape;
use crate::transport::Transport;

impl Sim {
    /// `target`'s Transport's delay, if it is in one (`crate::transport`): its caster and the tick it arrives in.
    pub fn transport_of(&self, target: ObjectId) -> Option<Transport> {
        self.objects.get(&target)?.transport
    }

    /// `caster`'s Transport freezes `target` for `delay` ticks (`crate::transport`): its orders end, it stops, and its
    /// attack sequence is abandoned, but for a cooldown or a reload, which run on.
    pub(super) fn freeze(&mut self, caster: ObjectId, target: ObjectId, delay: u32) {
        let arrives = self.tick.saturating_add(delay);
        let Some(o) = self.objects.get_mut(&target) else {
            return;
        };
        o.transport = Some(Transport { caster, arrives });
        if let Some(orders) = &mut o.orders {
            orders.current = None;
            orders.queue.clear();
        }
        if let Some(mover) = &mut o.mover {
            mover.stop();
            mover.momentum = Vec2::ZERO;
        }
        if let Some(attack) = &mut o.attack {
            attack.engage(None);
            attack.lock(None);
            if !matches!(
                attack.phase,
                None | Some(AttackPhase::Cooldown | AttackPhase::Reloading)
            ) {
                attack.cancel();
            }
        }
    }

    /// The Transports' arrivals (`crate::transport`), of the units `in_delay`, in id order: those whose delay ends in
    /// this tick arrive at their caster; those whose caster has left the map, however it left, stay where they are,
    /// idle, in this tick at the latest.
    pub(super) fn step_transports(&mut self, in_delay: Vec<ObjectId>) {
        for id in in_delay {
            let Some(transport) = self.objects.get(&id).and_then(|o| o.transport) else {
                continue;
            };
            if transport.arrives > self.tick && self.objects.contains_key(&transport.caster) {
                continue;
            }
            let spot = self.arrival_spot(transport.caster, id);
            let tick = self.tick;
            let Some(o) = self.objects.get_mut(&id) else {
                continue;
            };
            o.transport = None;
            let Some(spot) = spot else {
                if let Some(orders) = &mut o.orders {
                    orders.current = None;
                    orders.queue.clear();
                }
                continue;
            };
            o.pos = spot;
            o.prev_pos = spot;
            if let Some(mover) = &mut o.mover {
                mover.repath(tick);
            }
            let caster = transport.caster;
            self.events.push(SimEvent::Transported { unit: id, caster });
        }
    }

    /// Where `unit` arrives at `caster` (`crate::transport`): an aircraft beside it, a ground unit below it, else at
    /// the nearest spot where it fits; `None` for a caster off the map.
    fn arrival_spot(&self, caster: ObjectId, unit: ObjectId) -> Option<Vec2> {
        let (c, o) = (self.objects.get(&caster)?, self.objects.get(&unit)?);
        let (kind, facing) = (o.kind, o.facing);
        let below = c.map_pos(&self.map);
        let from = match crate::combat::kind_domain(kind) {
            Domain::Air => {
                let apart = Shape::on_map(c, &self.map).bound_half().max_element()
                    + Shape::on_map(o, &self.map).bound_half().max_element();
                let side = math::facing_vector(c.facing).perp();
                self.map.clamp_point(below + side * apart)
            }
            _ => below,
        };
        self.arrival_near(unit, kind, facing, from)
    }

    /// Where `unit`, of type `kind` facing `facing`, arrives when it is put down at `at` with no walk there (a
    /// Transport's arrival, a teleport to its anchor: `crate::anchor`): at `at` if it fits there, else at the nearest
    /// spot on the map where it does, wherever that is (high ground, past walls); `None` if it fits nowhere.
    pub(super) fn arrival_near(&self, unit: ObjectId, kind: ObjectKind, facing: f32, at: Vec2) -> Option<Vec2> {
        let fits =
            |p: Vec2| self.map.contains_point(p) && self.check_unit_fits_facing(kind, p, facing, Some(unit)).is_ok();
        let tiles = self.map.width().max(self.map.height());
        nearest_spot(at, tiles, fits)
    }
}

#[cfg(test)]
mod tests;
