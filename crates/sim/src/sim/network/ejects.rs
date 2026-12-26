//! Leaving the Tunnel Network (`crate::network`): the gate's rules for a Tunnel's commands, its eject
//! queue, and the network's step of the economy phase (regeneration, the services, then the eject queues).
//!
//! **Ejecting** ([`Sim::step_network`], `factions/syndicate/tunnel_menus.md > EjectMenu`): each Tunnel's queue lets its
//! first unit out when the exit path's spot is clear; if it is blocked the next unit waits, and no other spot is tried.
//! The exit rate follows unit speed and size.
//!
//! **Two lanes** (an eject entry for an air kind releases from the air exit door on its own lane, one per 8 frames,
//! beside the ground lane, and the queue keeps its order within each lane): a queue's ground units
//! come out of Side A's exit path, one after another as above, and its air units out of the Tier 3 air exit door, one
//! every `Tunnel::air_door_interval_ticks` ). Neither lane waits for the other.
//!
//! **Buffed** ([`Sim::leave_network`], `network::services`): a unit whose Null Chamber turn is done comes out
//! of either lane with the Null Chamber exit buff, while its owner owns a chamber.
//!
//! **The Tunnel's rally point** ([`Sim::exit_order`], `factions/syndicate/tunnel_menus.md > Tunnel
//! ObjectInterfaceState`, Rally point): a unit a player's Eject brings out takes its order on the Tunnel's rally point
//! as it comes out, of either lane, as a newly produced unit takes its producer's; a unit an expansion produced keeps
//! the order of that expansion's rally point (`sim/network/produced.rs`).

use glam::Vec2;

use crate::aircraft;
use crate::augmentation::Research;
use crate::command::TunnelCommand;
use crate::defs::{ObjectKind, UnitBase};
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::math;
use crate::movement;
use crate::network::{self, Eject, Paths, services};
use crate::orders::{OrderKind, Target};
use crate::progress::Progress;
use crate::shape::Shape;
use crate::sim::gate::Checked;
use crate::sim::{Reject, Sim};
use crate::tunnel::TunnelState;

impl Sim {
    /// The gate for `Command::Tunnel`: the Tunnel is the player's ([`Reject::NotOwned`]) and in
    /// operation ([`Reject::NotATunnel`]). An **Eject** (`factions/syndicate/tunnel_menus.md > EjectMenu`): its tier
    /// lets units of the kind out (a unit type whose base category exceeds this Tunnel's tier is disabled:
    /// [`Reject::NoTransit`]), and a unit of the kind is free to leave ([`Sim::next_out`]), which the command
    /// reserves. An **Expand**, an **Upgrade** and a **Cancel** are the Tunnel's operation's (`sim/expansions.rs`,
    /// `sim/upgrades.rs`).
    pub(in crate::sim) fn check_tunnel(
        &self,
        player: PlayerId,
        tunnel: ObjectId,
        command: TunnelCommand,
    ) -> Result<Checked, Reject> {
        let target = self.referenced(tunnel, Some(player))?;
        if !network::is_exit(target) {
            return Err(Reject::NotATunnel(tunnel));
        }
        match command {
            TunnelCommand::Eject { kind } => {
                if network::admits(target, kind).is_err() {
                    let kind = Some(kind);
                    return Err(Reject::NoTransit { tunnel, kind });
                }
                let unit = self.next_out(player, kind)?;
                Ok(Checked::Eject { tunnel, unit })
            }
            TunnelCommand::Expand {
                kind,
                origin,
                orientation,
            } => self.check_expand(player, target, kind, origin, orientation),
            TunnelCommand::Upgrade => self.check_upgrade(player, target),
            TunnelCommand::Cancel => self.check_cancel_operation(target),
        }
    }

    /// Held unit `unit` joins the end of `tunnel`'s eject queue, to come out with `order` (`> EjectMenu`).
    pub(in crate::sim) fn queue_eject(&mut self, tunnel: ObjectId, unit: ObjectId, order: Option<OrderKind>) {
        if !self.held.contains_key(&unit) {
            return;
        }
        if let Some(state) = self.objects.get_mut(&tunnel).and_then(|o| o.tunnel.as_mut()) {
            state.eject.push(Eject {
                unit,
                order,
                order_dropped: false,
                abreast: false,
            });
        }
    }

    /// The network's step of the economy phase, after the producers (module docs): every unit inside the networks
    /// regenerates (`> Tunnel Network > Regeneration inside`), the manned units take a tick
    /// of their Null Chamber turns (`network::services::step`), then each Tunnel with an eject queue, in id order, lets
    /// the first unit of each of its two lanes out if it can: its ground lane's by Side A's exit path
    /// ([`Sim::eject_next`]), its air lane's by its air exit door ([`Sim::eject_air`]). The turns before the
    /// queues, so that a unit whose turn is done in a tick leaves buffed in it.
    pub(in crate::sim) fn step_network(&mut self) {
        if self.held.is_empty() {
            return;
        }
        for held in self.held.values_mut() {
            held.regenerate(Research::new(&self.players));
        }
        services::step(&self.objects, &mut self.held);
        let queued: Vec<ObjectId> = self
            .objects
            .values()
            .filter(|o| o.tunnel.as_ref().is_some_and(|t| !t.eject.is_empty()))
            .map(|o| o.id)
            .collect();
        for tunnel in queued {
            self.eject_next(tunnel);
            self.eject_air(tunnel);
        }
    }

    /// The first entry of `tunnel`'s eject queue in its air lane (`air`) or its ground lane, with its index in
    /// the queue (module docs): the first whose unit goes out by the air doors (`network::uses_air_doors`), or the
    /// first whose unit doesn't, an entry whose unit is no longer held among them.
    fn lane_front(&self, tunnel: ObjectId, air: bool) -> Option<(usize, Eject)> {
        let queue = &self.objects.get(&tunnel)?.tunnel.as_ref()?.eject;
        let flies =
            |entry: &Eject| (self.held.get(&entry.unit)).is_some_and(|h| network::uses_air_doors(h.object.kind));
        queue
            .iter()
            .enumerate()
            .find(|(_, entry)| flies(entry) == air)
            .map(|(i, &entry)| (i, entry))
    }

    /// `factions/syndicate/tunnel_menus.md > EjectMenu`: the first unit of `tunnel`'s ground lane ([`Sim::lane_front`])
    /// comes out, if its spot on the exit path is clear for it: its box there overlaps no blocked tile, no blocking
    /// footprint and no unit of its layer (`Sim::check_unit_fits`, the rule of every unit put on the map). Else the
    /// lane waits: no other spot is tried. While it waits, an idle unit of its owner over the spot is asked to step off
    /// it (`movement::clear_spot`): following units nudge idle ones aside, and the one held inside is the following
    /// unit (`factions/syndicate/tunnel_menus.md`). The unit appears facing out of Side A (`SimEvent::LeftNetwork`) and
    /// gets its order ([`Sim::exit_order`]): its rally's, or, with no rally point, a short Move straight out of Side A
    /// to the path's end (`network::Paths::walk_out`); a wheeled or tracked vehicle's goes on to its stop point clear
    /// of the path (`factions/syndicate/tunnels.md > SymmetryType`; `network::Paths::vehicle_stop`),
    /// and it parks round that if it is taken (`sim/producers/park.rs`).
    ///
    /// **Its spot** ([`ExitSpot`]; `factions/syndicate/tunnels.md > Tunnel > Look by tier`): on a path that takes two
    /// abreast (`network::Paths::abreast`), a unit that pairs with the next unit of the lane (`network::pair`), and
    /// that unit after it ([`Eject::abreast`]), come out on the path's halves (`network::Paths::halves`): each on the
    /// first of the two halves' spots that is clear, so that a half freed in a tick is taken in that tick by the next
    /// unit due on a half, whether or not the other half is free. Any other unit (on a narrower path, or one that pairs
    /// with neither the unit before it nor the one after, as the last, odd one) comes out alone on the path's own spot,
    /// in its middle, which every unit on a half overlaps but a Bike there. So one unit a tick at most comes out, or
    /// two on the halves: a third would stand on them. The order out is the queue's either way.
    ///
    /// Its box is the one it has where it appears ([`exit_half`]: Syndicate vehicles
    /// out of a Tier 2+ Tunnel's Side A exit path): a vehicle's Silhouette turned to face out of Side A, so that
    /// it stands against the wall whichever way the Tunnel is turned, a Bike 56 su deep out of it, and its spot is
    /// checked with it turned so.
    ///
    /// An entry the Tunnel can't serve leaves the queue, and its unit stays in the network, free again: a unit that
    /// is no longer held, and one the tier no longer lets out (a tier a debug command lowered).
    fn eject_next(&mut self, tunnel: ObjectId) {
        for after in 0..2 {
            if self.eject_front(tunnel, after) != Some(ExitSpot::Half) {
                return;
            }
        }
    }

    /// [`Sim::eject_next`] for the first unit of `tunnel`'s ground lane, after `after` units came out on the halves in
    /// this tick: the spot it came out on, `None` if it didn't. A unit that would come out alone waits behind them.
    fn eject_front(&mut self, tunnel: ObjectId, after: u8) -> Option<ExitSpot> {
        let (index, entry) = self.lane_front(tunnel, false)?;
        let target = self.objects.get(&tunnel)?;
        let paths = Paths::of_object(target)?;
        let unit = entry.unit;
        let kind = self.held.get(&unit).map(|held| held.object.kind);
        let served = kind.filter(|&kind| network::admits(target, kind).is_ok());
        let facing = math::vector_angle(paths.outward);
        let (Some(kind), Some(half)) = (served, served.and_then(|kind| exit_half(kind, paths.outward))) else {
            self.remove_eject(tunnel, index);
            return None;
        };
        // The unit after it in the lane, with which it would pair as the first of two.
        let partner = (!entry.abreast)
            .then(|| self.lane_after(tunnel, index))
            .flatten()
            .filter(|next| (self.held.get(&next.unit)).is_some_and(|held| network::pair(kind, held.object.kind)));
        let on = if paths.abreast && (entry.abreast || partner.is_some()) {
            ExitSpot::Half
        } else {
            ExitSpot::Alone
        };
        let spots = match on {
            ExitSpot::Half => paths
                .halves(paths.exit, 2.0 * paths.outward.perp().abs().dot(half))
                .to_vec(),
            ExitSpot::Alone if after == 0 => vec![paths.exit],
            ExitSpot::Alone => return None,
        };
        let stands = spots.into_iter().map(|spot| paths.stand_on(spot, half));
        let mut occupied = Vec::new();
        let mut clear = None;
        for stand in stands.filter(|&stand| self.map.contains_point(stand)) {
            match self.check_unit_fits_facing(kind, stand, facing, None) {
                Ok(()) => {
                    clear = Some(stand);
                    break;
                }
                Err(Reject::Occupied(other)) => occupied.push((stand, other)),
                Err(_) => {}
            }
        }
        let Some(stand) = clear else {
            // An idle friend on a spot steps off it (`movement::clear_spot`); the unit comes out once it has.
            let owner = self.held.get(&unit).and_then(|held| held.object.owner);
            let research = Research::new(&self.players);
            for (stand, other) in occupied {
                let half = Shape::silhouette(kind, stand, facing).bound_half();
                if let Some(o) = self.objects.get_mut(&other) {
                    movement::clear_spot(o, owner, stand, half, research);
                }
            }
            return None;
        };
        self.remove_eject(tunnel, index);
        if let Some(next) = partner.filter(|_| on == ExitSpot::Half) {
            self.mark_abreast(tunnel, next.unit);
        }
        if !self.leave_network(unit, stand, paths.outward) {
            return None;
        }
        self.events.push(SimEvent::LeftNetwork { unit, tunnel });
        if let Some(order) = self.exit_order(tunnel, entry) {
            self.give_order(&[unit], order, false);
            return Some(on);
        }
        // With no order: a vehicle drives clear of the path, parking round its stop point if that is taken; any other
        // unit walks to the path's end (above).
        let vehicle = drives_clear(kind);
        let stop = [vehicle.then(|| paths.vehicle_stop(stand)), Some(paths.walk_out(stand))];
        let Some(stop) = stop.into_iter().flatten().find(|&p| self.map.contains_point(p)) else {
            return Some(on);
        };
        self.give_order(&[unit], OrderKind::Move(Target::Point(stop)), false);
        if vehicle {
            self.park_by(unit, paths.outward, paths.exit);
        }
        Some(on)
    }

    /// The entry after the one at `index` in `tunnel`'s ground lane ([`Sim::lane_front`]'s rule).
    fn lane_after(&self, tunnel: ObjectId, index: usize) -> Option<Eject> {
        let queue = &self.objects.get(&tunnel)?.tunnel.as_ref()?.eject;
        let flies =
            |entry: &Eject| (self.held.get(&entry.unit)).is_some_and(|h| network::uses_air_doors(h.object.kind));
        queue.iter().skip(index + 1).find(|entry| !flies(entry)).copied()
    }

    /// The entry of `unit` in `tunnel`'s eject queue is marked the second of a pair ([`Eject::abreast`]).
    fn mark_abreast(&mut self, tunnel: ObjectId, unit: ObjectId) {
        let queue = self
            .objects
            .get_mut(&tunnel)
            .and_then(|o| o.tunnel.as_mut())
            .map(|t| &mut t.eject);
        if let Some(entry) = queue.and_then(|queue| queue.iter_mut().find(|entry| entry.unit == unit)) {
            entry.abreast = true;
        }
    }

    /// The first unit of `tunnel`'s air lane ([`Sim::lane_front`]) comes out of its air exit door, if the door is free
    /// (`factions/syndicate/tunnel_menus.md > EjectMenu`; [`TunnelState::door_free`]). It appears over the door, facing
    /// out of Side A as every unit out of a Tunnel does, and the door is taken for its interval
    /// (`TunnelState::air_out`); it rises out of it for its type's `UnitDef::air_door_ticks` (an air target meanwhile),
    /// holding still on the map meanwhile (`Mover::rise`), and gets its order at once, as a runway's aircraft does
    /// (`Mover::takeoff`): its rally's, which it starts on once risen. With none it stays over the door: **Placeholder
    /// (not in the design: an aircraft out of the air doors with no rally point hovers where it rose)**, as aircraft
    /// never block the way out. A type that unfolds (`UnitDef::unfold_ticks`) unfolds once risen, its orders held until
    /// then (`Mover::unfold`; `factions/syndicate/units/prism.md > Launch`).
    ///
    /// A HoverCraft stays inside the map (`systems/units.md > Air Collision > Map edge`, `Map::clamp_box`): it
    /// appears at the point nearest the door's centre where its box, facing out, lies on the map
    /// (`network::door_spot`), the door's centre itself but where a door's tuned offset would put it past the edge, and
    /// waits while not even that spot takes it (`Sim::check_unit_fits`).
    ///
    /// An entry the Tunnel can't serve leaves the queue, as on the ground lane.
    fn eject_air(&mut self, tunnel: ObjectId) {
        let Some((index, entry)) = self.lane_front(tunnel, true) else {
            return;
        };
        let (Some(target), Some(held)) = (self.objects.get(&tunnel), self.held.get(&entry.unit)) else {
            return;
        };
        let (Some(paths), Some(state)) = (Paths::of_object(target), target.tunnel.as_ref()) else {
            return;
        };
        let (unit, kind) = (entry.unit, held.object.kind);
        if !TunnelState::door_free(state.air_out, self.tick) {
            return;
        }
        let Some(half) = exit_half(kind, paths.outward).filter(|_| network::admits(target, kind).is_ok()) else {
            self.remove_eject(tunnel, index);
            return;
        };
        let spot = network::door_spot(&self.map, paths.air_exit, half);
        if self
            .check_unit_fits_facing(kind, spot, math::vector_angle(paths.outward), None)
            .is_err()
        {
            return;
        }
        self.remove_eject(tunnel, index);
        if !self.leave_network(unit, spot, paths.outward) {
            return;
        }
        if let Some(state) = self.objects.get_mut(&tunnel).and_then(|o| o.tunnel.as_mut()) {
            state.air_out = Some(self.tick);
        }
        // Out of ammo with no Vault to rearm it, it stays out rather than flying straight back in
        // (`factions/syndicate/units/specter.md > Attack`, `Sim::step_unarmed`).
        let stays_out = (self.objects.get(&unit)).is_some_and(|o| {
            aircraft::unarmed_in_network(o)
                && o.owner
                    .is_none_or(|owner| !services::has_vault(self.objects.values(), owner))
        });
        if let Some(o) = self.objects.get_mut(&unit) {
            if let Some(state) = o.aircraft.as_mut() {
                state.stays_out = stays_out;
            }
            let def = o.def().unit.as_ref();
            let (ticks, unfold) = def.map_or((0, 0), |unit| (unit.air_door_ticks, unit.unfold_ticks));
            if let Some(mover) = o.mover.as_mut() {
                if ticks > 0 {
                    mover.rise = Some(Progress::new(ticks));
                }
                if unfold > 0 {
                    mover.unfold = Some(Progress::new(unfold));
                }
            }
        }
        self.events.push(SimEvent::LeftNetwork { unit, tunnel });
        if let Some(order) = self.exit_order(tunnel, entry) {
            self.give_order(&[unit], order, false);
        }
    }

    /// The order the unit of `entry`, just out of `tunnel`, gets (module docs): a produced unit's, the one its
    /// expansion's rally point gave it ([`Eject::order`]), or none once that was dropped; a player's Eject's, its
    /// default order on the Tunnel's rally point as it is now ([`Sim::rally_order`]), or none with no rally point.
    fn exit_order(&self, tunnel: ObjectId, entry: Eject) -> Option<OrderKind> {
        if entry.order.is_some() || entry.order_dropped {
            return entry.order;
        }
        let rally = self.objects.get(&tunnel)?.rally()?;
        self.rally_order(entry.unit, rally)
    }

    /// Held unit `unit` comes out of the network at `pos`, facing along `facing` ([`Sim::put_on_map`]), and
    /// holds the Null Chamber exit buff from this tick if it leaves buffed (`network::services::leaves_buffed`: its
    /// turn done, whether or not its owner still owns a chamber). Returns whether it was held.
    fn leave_network(&mut self, unit: ObjectId, pos: Vec2, facing: Vec2) -> bool {
        let buffed = (self.held.get(&unit)).is_some_and(services::leaves_buffed);
        if !self.put_on_map(unit, pos, facing) {
            return false;
        }
        if buffed && let Some(o) = self.objects.get_mut(&unit) {
            services::buff(o, self.tick);
        }
        true
    }

    /// The entry at `index` of `tunnel`'s eject queue leaves it.
    fn remove_eject(&mut self, tunnel: ObjectId, index: usize) {
        if let Some(state) = self.objects.get_mut(&tunnel).and_then(|o| o.tunnel.as_mut())
            && index < state.eject.len()
        {
            state.eject.remove(index);
        }
    }
}

/// Where a unit comes out of a Tunnel's exit path ([`Sim::eject_next`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum ExitSpot {
    /// On one of the path's two halves, beside another unit or a free half.
    Half,
    /// On the path's own spot, in its middle.
    Alone,
}

/// Whether a unit of `kind` ejected with no order drives clear of the exit path (`factions/syndicate/tunnels.md >
/// SymmetryType`): a wheeled or tracked vehicle.
fn drives_clear(kind: ObjectKind) -> bool {
    let base = kind.def().unit.as_ref().map(|unit| unit.base);
    matches!(base, Some(UnitBase::WheeledVehicle | UnitBase::TrackedVehicle))
}

/// The half extents, world axes, of the box of a unit of `kind` that comes out of a Tunnel facing `outward`,
/// out of Side A (the side doorways' rule: `sim/producers/release.rs`'s `exit_half`): its
/// Silhouette's bounding box turned to that direction (`Shape::bound_half`). A Bike out of a Side A that
/// faces north or south is 32 su across the side and 56 su deep out of it; a square Silhouette's is its own. `None`
/// for a type with no Silhouette.
pub(in crate::sim) fn exit_half(kind: ObjectKind, outward: Vec2) -> Option<Vec2> {
    kind.def().silhouette()?;
    Some(Shape::silhouette(kind, Vec2::ZERO, math::vector_angle(outward)).bound_half())
}
