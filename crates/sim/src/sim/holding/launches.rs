//! A Hangar carrier's Launch Talons in a game (`OrderKind::LaunchTalons`, `orders::launch_talons`;
//! `factions/colonists/units/carrier.md > Launch Talons`): the gate's rule and the stream, a step of the economy phase
//! beside the Drops, for the same reasons (`sim/holding/drops.rs`).
//!
//! - **The press**: the Hangar carriers among the units take it, of them those with a passenger aboard
//!   ([`Sim::check_launch_talons`]); a carrier in stasis takes no order (the shared gate).
//! - **The first look**, in the tick the order starts, takes the passengers aboard then, longest aboard first: only
//!   they leave, and one that boards meanwhile stays aboard. It judges the target too: an enemy unit the owner sees, or
//!   an enemy structure it sees or remembers, is attacked; any other object the owner knows of, by where it is or is remembered, and a point, are
//!   Attack-moved to. With no one aboard, or an object the owner no longer knows of (a queued launch), the order is
//!   dropped with the refusal feedback (`SimEvent::OrderDropped`; `systems/mechanics/energy_and_effects.md >
//!   Queueing`).
//! - **The stream**: one passenger every `launch_interval` frames (`carry::launch_interval`), the first at once, each
//!   back on the map through the one way out of the carrier (`Sim::leave_hangar`), at a spot round it as the thrown
//!   out have (`hangar::spots`, so that none stacks on another), facing as it does, with its Attack or Attack-move
//!   and a `SimEvent::TalonLaunched`. Once the last of them is out, the order ends; its queued orders go on from the
//!   next tick.
//! - **The enemy lost**: once the owner no longer knows of it (a unit dead or out of its sight; a structure destroyed
//!   or its place seen without it), the order ends, the rest staying
//!   aboard. Those out keep their Attack, which ends by its own rules.
//! - **Held** (`crate::acts::held`): a carrier disabled holds its stream until it is released. A stasis, or any order
//!   given without Shift, drops the order, the rest staying aboard.

use glam::Vec2;

use super::hangar;
use crate::carry;
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::math;
use crate::network::Place;
use crate::orders::{Behaviour, LaunchStream, OrderKind, Target};
use crate::sim::{Reject, Sim};
use crate::targets::TargetView;

impl Sim {
    /// The gate's rule for a Launch Talons on `target` (module docs): the Hangar carriers among `units`, else
    /// [`Reject::LacksAbility`]; an object `player` sees or remembers (`Sim::check_target_known`); of the carriers
    /// those with a passenger aboard, else [`Reject::NothingInside`].
    pub(crate) fn check_launch_talons(
        &self,
        player: PlayerId,
        units: Vec<ObjectId>,
        target: Target,
    ) -> Result<Vec<ObjectId>, Reject> {
        let hangar = |id: &ObjectId| (self.objects.get(id).and_then(carry::def_of)).is_some_and(carry::hangar);
        let carriers: Vec<ObjectId> = units.into_iter().filter(hangar).collect();
        if carriers.is_empty() {
            return Err(Reject::LacksAbility);
        }
        if let Target::Object(id) = target {
            self.check_target_known(player, id)?;
        }
        let loaded: Vec<ObjectId> = (carriers.into_iter())
            .filter(|&id| self.held.values().any(|held| held.place == Place::Carrier(id)))
            .collect();
        if loaded.is_empty() {
            return Err(Reject::NothingInside);
        }
        Ok(loaded)
    }

    /// The Launch Talons streams (module docs): each carrier before `first_new` on one, in id order.
    pub(in crate::sim) fn step_launch_talons(&mut self, first_new: ObjectId) {
        let launching: Vec<(ObjectId, Target, LaunchStream)> = (self.objects.range(..first_new))
            .filter_map(|(&id, o)| {
                let active = o.orders.as_ref()?.current.as_ref()?;
                match (active.order.kind, &active.state) {
                    (OrderKind::LaunchTalons(target), Behaviour::LaunchTalons(stream)) => {
                        Some((id, target, stream.clone()))
                    }
                    _ => None,
                }
            })
            .collect();
        for (carrier, given, stream) in launching {
            let stream = self.launch_stream(carrier, given, stream);
            let Some(orders) = self.objects.get_mut(&carrier).and_then(|o| o.orders.as_mut()) else {
                continue;
            };
            match (stream, orders.current.as_mut()) {
                (Some(stream), Some(active)) => active.state = Behaviour::LaunchTalons(stream),
                _ => orders.current = None,
            }
        }
    }

    /// One tick of `carrier`'s stream, its order given on `given` (module docs): how it goes on, or `None` once it
    /// ends.
    fn launch_stream(&mut self, carrier: ObjectId, given: Target, mut stream: LaunchStream) -> Option<LaunchStream> {
        let o = self.objects.get(&carrier)?;
        let (owner, held) = (o.owner?, crate::acts::held(o));
        let interval = carry::def_of(o).and_then(carry::launch_interval)?.max(1);
        let tick = self.tick;
        let Some(next) = stream.next else {
            stream.units = self.passengers(carrier).iter().map(|held| held.object.id).collect();
            stream.target = self.launch_target(owner, given);
            if stream.units.is_empty() || stream.target.is_none() {
                let order = OrderKind::LaunchTalons(given);
                self.events.push(SimEvent::OrderDropped { unit: carrier, order });
                return None;
            }
            stream.next = Some(tick);
            return self.launch_stream(carrier, given, stream);
        };
        if let Some(Target::Object(enemy)) = stream.target
            && !self.target_view(owner, enemy).is_known()
        {
            return None;
        }
        if held || next > tick {
            return Some(stream);
        }
        let target = stream.target?;
        while let Some(&unit) = stream.units.get(stream.out as usize) {
            let k = stream.out as usize;
            stream.out += 1;
            if self
                .held
                .get(&unit)
                .is_some_and(|held| held.place == Place::Carrier(carrier))
            {
                self.launch_talon(carrier, unit, (k, stream.units.len()), target);
                break;
            }
        }
        if stream.out as usize >= stream.units.len() {
            return None;
        }
        stream.next = Some(tick + interval);
        Some(stream)
    }

    /// What `player`'s Launch Talons given on `given` sends its passengers at (module docs): an enemy object it
    /// knows of, to Attack (a unit it sees; a structure it sees or remembers); a point to Attack-move to, for any other
    /// object it knows of, where it is or is remembered; `None` for an object it no longer knows of. The stream stops
    /// once an enemy target is no longer known (`TargetView::Gone`: a unit dead or out of sight, a structure destroyed
    /// in sight or its place seen without it), as a rally point on it resets
    /// (`systems/controls/interface.md > Rally points on enemy objects`).
    fn launch_target(&self, player: PlayerId, given: Target) -> Option<Target> {
        let Target::Object(id) = given else {
            return Some(given);
        };
        let enemy = |owner: Option<PlayerId>| owner.is_some() && owner != Some(player);
        match self.target_view(player, id) {
            TargetView::Visible => {
                let o = self.objects.get(&id)?;
                Some(if enemy(o.owner) { given } else { Target::Point(o.pos) })
            }
            TargetView::Remembered { position, .. } => {
                let owner = self
                    .vision
                    .player(player)
                    .and_then(|v| v.remembered_record(id))
                    .and_then(|r| r.owner);
                Some(if enemy(owner) { given } else { Target::Point(position) })
            }
            TargetView::Gone => None,
        }
    }

    /// Passenger `unit` of `carrier`, the `k`th of `of` its Launch Talons takes, leaves it (module docs) for `target`.
    fn launch_talon(&mut self, carrier: ObjectId, unit: ObjectId, (k, of): (usize, usize), target: Target) {
        let Some(o) = self.objects.get(&carrier) else {
            return;
        };
        let at: Vec2 = hangar::spots(o, of)[k];
        if !self.leave_hangar(unit, at, math::facing_vector(o.facing)) {
            return;
        }
        self.events.push(SimEvent::TalonLaunched { unit, carrier });
        let order = match target {
            Target::Object(enemy) => OrderKind::Attack(enemy),
            Target::Point(at) => OrderKind::AttackMove(at),
        };
        self.give_order(&[unit], order, false);
    }
}
