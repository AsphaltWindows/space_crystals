//! Carriers in a game (`crate::carry`): their passengers as the sim shows them, the places
//! they take ([`Sim::room`] counts them), the gate's rule for an Unload All, its step in the economy phase, and the
//! passengers' part of the removal path. The way aboard is the Enter order's (`Sim::board`, `sim/network/entries.rs`).
//!
//! - **Unloading** ([`Sim::step_unloads`]): a passenger comes back onto the map as every held unit does, the object it
//!   was, in the economy phase, after 5d, so that it never moves in the tick it appears, and before
//!   5f, which sees it (`sim/network.rs`, *Old ids come back*).
//! - **Death** ([`Sim::passengers_of`], [`Sim::passengers_die`]): `Sim::remove_objects` and `Sim::remove_held` take a
//!   carrier's passengers along.

use glam::Vec2;

use crate::carry;
use crate::defs::{CarrierDef, ObjectKind};
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::ids::PlayerId;
use crate::landing;
use crate::math;
use crate::network::{Held, Place};
use crate::object::Object;
use crate::orders::{Behaviour, Order, OrderGroup, OrderKind, unload};
use crate::ruleset::rules;
use crate::sim::{Reject, Sim};
use crate::vision::Hiding;

impl Sim {
    /// The passengers aboard `carrier` (`network::Place::Carrier`), longest aboard first: by `Held::since`, ties by id.
    /// None for anything but a carrier, wherever it is: on the map, or held in its owner's Tunnel Network.
    pub fn passengers(&self, carrier: ObjectId) -> Vec<&Held> {
        let mut aboard: Vec<&Held> = (self.held.values())
            .filter(|held| held.place == Place::Carrier(carrier))
            .collect();
        aboard.sort_by_key(|held| (held.since, held.object.id));
        aboard
    }

    /// The places carrier `c`'s owner's research adds to its hold (`TechEffects::places`, `carry::capacity`): 0 without
    /// any.
    pub fn extra_places(&self, c: &Object) -> u32 {
        match self.players.iter().any(|p| !p.techs.is_empty()) {
            true => self.tech_effects().places(c.owner, c.kind),
            false => 0,
        }
    }

    /// The places `carrier`'s passengers take aboard its hold `def` with `extra` places from research
    /// (`carry::places_in`): one for a passenger of a base the hold doesn't list (a ruleset that changed the hold under
    /// it).
    pub(in crate::sim) fn places_taken(&self, carrier: ObjectId, def: &CarrierDef, extra: u32) -> u32 {
        (self.held.values())
            .filter(|held| held.place == Place::Carrier(carrier))
            .map(|held| carry::places_in(def, held.object.kind, extra).unwrap_or(1))
            .fold(0, u32::saturating_add)
    }

    /// The passengers of the objects `ids`, and theirs in turn (a passenger that carries: none can yet), each once, in
    /// id order: the units that leave the game with them (`crate::carry`, *Death*). None without a carrier among
    /// `ids`, on the map or held, which is all the removal path asks of most removals.
    pub(in crate::sim) fn passengers_of(&self, ids: &[ObjectId]) -> Vec<ObjectId> {
        let carries = |id: &ObjectId| {
            let o = (self.objects.get(id)).or_else(|| self.held.get(id).map(|held| &held.object));
            o.is_some_and(|o| carry::def_of(o).is_some())
        };
        if self.held.is_empty() || !ids.iter().any(carries) {
            return Vec::new();
        }
        let mut found: Vec<ObjectId> = Vec::new();
        let mut carriers: Vec<ObjectId> = ids.to_vec();
        carriers.sort_unstable();
        while !carriers.is_empty() {
            let aboard: Vec<ObjectId> = (self.held.values())
                .filter(|held| matches!(held.place, Place::Carrier(c) if carriers.binary_search(&c).is_ok()))
                .map(|held| held.object.id)
                .filter(|id| !found.contains(id))
                .collect();
            found.extend(&aboard);
            carriers = aboard;
        }
        found.sort_unstable();
        found
    }

    /// The passengers `passengers` die with their carriers, which are leaving the game ([`Sim::passengers_of`]; the
    /// carriers' `SimEvent::Died` came before): each with a `SimEvent::Died` where the carrier it is in, on the map,
    /// was, hidden from whom the carrier was hidden from (`Hiding::of`). A passenger whose carrier is held has none: it
    /// leaves the game with it (`Sim::remove_held`).
    pub(in crate::sim) fn passengers_die(&mut self, passengers: &[ObjectId]) {
        for &id in passengers {
            let Some(held) = self.held.get(&id) else {
                continue;
            };
            let Some(carrier) = self.outermost_carrier(id) else {
                continue;
            };
            self.events.push(SimEvent::Died {
                id,
                kind: held.object.kind,
                owner: held.object.owner,
                pos: carrier.pos,
                hiding: Hiding::of(carrier, &self.vision),
            });
        }
    }

    /// The carrier on the map that held unit `id` is aboard of, directly or in a carrier aboard it: `None` for a unit
    /// held elsewhere, or aboard a carrier that is held itself.
    fn outermost_carrier(&self, id: ObjectId) -> Option<&Object> {
        let mut place = self.held.get(&id)?.place;
        // One step for each carrier, at most as many as there are held units.
        for _ in 0..=self.held.len() {
            let Place::Carrier(carrier) = place else {
                return None;
            };
            if let Some(o) = self.objects.get(&carrier) {
                return Some(o);
            }
            place = self.held.get(&carrier)?.place;
        }
        None
    }

    /// The gate for an Unload All (`crate::carry`, `orders::unload`): the carriers among `units` take it
    /// (`UnitDef::carries`) but a Hangar carrier (`carry::unloads`: its Launch is its only way out), else
    /// [`Reject::LacksAbility`]; of them those with a passenger aboard, else
    /// [`Reject::NothingInside`], as an Eject All with no one inside
    /// (`factions/cults/structures/armory.md > ObjectInterfaceState[Armory]`). Whether one unloads now, above ground (`carry::loads`), is its type's rule, checked last
    /// (`vehicle_deploy::can_take`). A queued Unload All is judged as it is given: one that starts with no one aboard
    /// ends at once. `at` is its point, for a targeted one: each carrier takes the form its archetype gives
    /// (`carry::unloads_at_a_point`: a Landing carrier's is targeted, a Ground carrier's not). A Docked
    /// carrier takes it only while it is docked ([`Sim::loads_now`]): of them, unless the order is queued, those that
    /// are, else [`Reject::NotDocked`]; a queued one is judged as it starts (`Sim::step_unloads`).
    pub(crate) fn check_unload(
        &self,
        units: Vec<ObjectId>,
        at: Option<Vec2>,
        queue: bool,
    ) -> Result<Vec<ObjectId>, Reject> {
        let takes = |o: &Object| {
            carry::def_of(o).is_some_and(|def| carry::unloads(def) && carry::unloads_at_a_point(def) == at.is_some())
        };
        let carriers: Vec<ObjectId> = (units.into_iter())
            .filter(|id| self.objects.get(id).is_some_and(takes))
            .collect();
        let Some(&first) = carriers.first() else {
            return Err(Reject::LacksAbility);
        };
        let docked = |o: &Object| queue || !carry::def_of(o).is_some_and(carry::docks) || self.loads_now(o);
        let carriers: Vec<ObjectId> = (carriers.into_iter())
            .filter(|id| self.objects.get(id).is_some_and(docked))
            .collect();
        if carriers.is_empty() {
            return Err(Reject::NotDocked(first));
        }
        let loaded: Vec<ObjectId> = (carriers.into_iter())
            .filter(|&id| self.held.values().any(|held| held.place == Place::Carrier(id)))
            .collect();
        if loaded.is_empty() {
            return Err(Reject::NothingInside);
        }
        Ok(loaded)
    }

    /// The gate for a Load of `player`'s unit `unit` (`crate::carry`, `orders::unload`): the carriers among
    /// `units` that take the Load (`carry::loads_by_order`), else [`Reject::LacksAbility`]; the unit is `player`'s, on
    /// the map ([`Reject::NotOwned`], [`Reject::UnknownObject`]), and of them those other than it that take it in
    /// (`network::lets_in`: their hold takes its base, with no Supplies aboard), else [`Reject::NotAccepted`]. Their
    /// room is judged as the unit gets there, as an Enter's is. A carrier with Supplies aboard takes none
    /// ([`Reject::CarriesSupplies`]). Nor a unit in stasis ([`Reject::TargetInStasis`]).
    pub(crate) fn check_load(
        &self,
        player: PlayerId,
        units: Vec<ObjectId>,
        unit: ObjectId,
    ) -> Result<Vec<ObjectId>, Reject> {
        let loaders: Vec<ObjectId> = (units.into_iter())
            .filter(|id| (self.objects.get(id).and_then(carry::def_of)).is_some_and(carry::loads_by_order))
            .collect();
        if loaders.is_empty() {
            return Err(Reject::LacksAbility);
        }
        // `factions/gdo/units/supply_chopper.md > Cargo` (One kind at a time): a carrier with Supplies aboard takes
        // no unit.
        let loaders: Vec<ObjectId> = (loaders.into_iter())
            .filter(|id| (self.objects.get(id)).is_some_and(|o| crate::supply_run::carried(o) == 0))
            .collect();
        if loaders.is_empty() {
            return Err(Reject::CarriesSupplies);
        }
        let target = self.referenced(unit, Some(player))?;
        // Nothing moves a unit in stasis (`crate::stasis`).
        crate::stasis::untouched(target)?;
        let kind = target.kind;
        let taking: Vec<ObjectId> = (loaders.into_iter())
            .filter(|&id| id != unit)
            .filter(|id| (self.objects.get(id)).is_some_and(|o| crate::network::lets_in(o, kind).is_ok()))
            .collect();
        if taking.is_empty() || !self.objects.contains_key(&unit) {
            return Err(Reject::NotAccepted(unit));
        }
        Ok(taking)
    }

    /// The unloads (`orders::unload`), in the economy phase (module docs): each carrier before `first_new` whose
    /// current order is an Unload All, in id order, once it is at rest (`Mover::momentum`: it brakes off its speed from
    /// the order's start, which stopped it), ends it and unloads ([`Sim::unload`]); one that doesn't load now
    /// (`carry::loads`: a hand-edited save's, or a Docked carrier not docked as a queued one starts) ends it
    /// with no unload; one in stasis or disabled does nothing, its order kept (`crate::acts::held`). A Landing carrier on a targeted
    /// one waits until it is down in the field (`landing::Spot::Field`), then ends it, unloads and takes off by itself
    /// (`systems/mechanics/carrying.md > Landing carrier`; `landing::lift_off`).
    pub(in crate::sim) fn step_unloads(&mut self, first_new: ObjectId) {
        let unloading: Vec<ObjectId> = (self.objects.range(..first_new))
            .filter(|(_, o)| unload::unloading(o) && !crate::acts::held(o))
            .map(|(&id, _)| id)
            .collect();
        for carrier in unloading {
            let loads = self.objects.get(&carrier).is_some_and(|o| self.loads_now(o));
            let Some(o) = self.objects.get_mut(&carrier) else {
                continue;
            };
            let targeted = (o.orders.as_ref().and_then(|orders| orders.current.as_ref()))
                .is_some_and(|active| matches!(active.order.kind, OrderKind::UnloadAllAt(_)));
            if targeted && carry::def_of(o).is_some_and(carry::lands) {
                if loads && carry::in_the_field(o) {
                    self.end_carrying(carrier);
                    self.unload(carrier);
                    self.take_off_carrier(carrier);
                }
                continue;
            }
            let at_rest = o.mover.as_ref().is_none_or(|mover| mover.momentum == Vec2::ZERO);
            if loads && !at_rest {
                continue;
            }
            if let Some(orders) = &mut o.orders {
                orders.current = None;
            }
            if loads {
                self.unload(carrier);
            }
        }
    }

    /// The Loads (`orders::unload`, `systems/mechanics/carrying.md > Landing carrier`), in the economy phase: each
    /// carrier before `first_new` on a Load, in id order. Down in the field (`landing::Spot::Field`), it sends its unit
    /// onto it, once: an Enter, in place of the unit's orders (`Orders::give`), which boards it as any Enter does
    /// (`Sim::board`). The order ends, the carrier taking off by itself (`landing::lift_off`), once the unit is off the
    /// map (aboard, or out of the game), or is no longer on its way after it was sent (`carry::boarding`: it got there
    /// with no room, or its owner ordered it otherwise). A Load of a unit in stasis not yet sent is dropped, with its
    /// `SimEvent::OrderDropped`: nothing moves it (`crate::stasis`); one disabled is sent for once it is released
    /// (`crate::disable`). A carrier in stasis or disabled does nothing, its order kept (`crate::acts::held`).
    pub(in crate::sim) fn step_loads(&mut self, first_new: ObjectId) {
        let loading: Vec<(ObjectId, ObjectId, bool)> = (self.objects.range(..first_new))
            .filter(|(_, o)| !crate::acts::held(o))
            .filter_map(|(&id, o)| {
                let active = o.orders.as_ref()?.current.as_ref()?;
                match (active.order.kind, &active.state) {
                    (OrderKind::Load(unit), Behaviour::Load { called }) => Some((id, unit, *called)),
                    _ => None,
                }
            })
            .collect();
        for (carrier, unit, called) in loading {
            let Some(c) = self.objects.get(&carrier) else {
                continue;
            };
            let down = self.loads_now(c) && carry::in_the_field(c);
            let done = match self.objects.get(&unit) {
                None => true,
                Some(target) if !called && crate::stasis::holds(target) => {
                    let order = OrderKind::Load(unit);
                    self.events.push(SimEvent::OrderDropped { unit: carrier, order });
                    true
                }
                Some(target) if !down || (!called && crate::disabled::holds(target)) => false,
                Some(target) => called && !carry::boarding(target, carrier),
            };
            if done {
                self.end_carrying(carrier);
                self.take_off_carrier(carrier);
                continue;
            }
            if !down || called {
                continue;
            }
            if let Some(orders) = self.objects.get_mut(&unit).and_then(|o| o.orders.as_mut()) {
                let enter = Order {
                    kind: OrderKind::Enter(carrier),
                    group: OrderGroup(0),
                    slot: None,
                };
                orders.give(enter, false);
            }
            let active = (self.objects.get_mut(&carrier))
                .and_then(|o| o.orders.as_mut())
                .and_then(|orders| orders.current.as_mut());
            if let Some(active) = active {
                active.state = Behaviour::Load { called: true };
            }
        }
    }

    /// The structure `o` is landed on, landing or down (`landing::at`): a Docked carrier's dock, if it is
    /// docked (`carry::docked`).
    pub(in crate::sim) fn dock_of(&self, o: &Object) -> Option<&Object> {
        landing::at(o).and_then(|id| self.objects.get(&id))
    }

    /// Whether carrier `o` takes units in and lets them out now (`carry::loads`), a Docked carrier by the
    /// structure it is landed on ([`Sim::dock_of`]).
    pub(in crate::sim) fn loads_now(&self, o: &Object) -> bool {
        carry::loads(o, self.dock_of(o))
    }

    /// `carrier`'s current order ends, its queued ones going on from the next tick.
    fn end_carrying(&mut self, carrier: ObjectId) {
        if let Some(orders) = self.objects.get_mut(&carrier).and_then(|o| o.orders.as_mut()) {
            orders.current = None;
        }
    }

    /// `carrier` takes off by itself (`landing::lift_off`), if it is on a spot: a Landing carrier done loading
    /// or
    /// unloading (`crate::carry`).
    pub(in crate::sim) fn take_off_carrier(&mut self, carrier: ObjectId) {
        if let Some(o) = self.objects.get_mut(&carrier)
            && let Some(mover) = o.mover.as_mut()
        {
            landing::lift_off(o.kind, &mut o.landing, &mut mover.rise);
        }
    }

    /// `carrier` unloads (`crate::carry`, *Unload All*): its passengers, longest aboard first ([`Sim::passengers`]),
    /// each at the first free spot of the rings round it, nearest first (`carry::ring_spots`, `Holding::unload_rings`
    /// of them, spaced for the largest of them): of `n` passengers the `i`th tries a ring's spots from its
    /// `i × spots / n`th on, round the ring, so that they spread round the carrier. A spot is free where the unit fits
    /// facing as the carrier does, on the map, by the rule of every unit put on it (`Sim::check_unit_fits_facing`),
    /// those out before it included. Each comes out so, idle, with a `SimEvent::Unloaded`; one for whom no ring has a
    /// free spot stays aboard. A Docked carrier's rows along its structure's side and the rows behind one with a rear
    /// hatch (`carry::side_spots`, `carry::rear_spots`) take the place of the rings, each passenger at the nearest free
    /// spot of them.
    pub(in crate::sim) fn unload(&mut self, carrier: ObjectId) {
        let passengers: Vec<(ObjectId, ObjectKind)> = (self.passengers(carrier).into_iter())
            .map(|held| (held.object.id, held.object.kind))
            .collect();
        let Some(o) = self.objects.get(&carrier) else {
            return;
        };
        if passengers.is_empty() {
            return;
        }
        // The circle round a passenger's centre that holds its Silhouette however it lies: a round one's own, a box's
        // half-diagonal.
        let radius = (passengers.iter())
            .filter_map(|&(_, kind)| {
                let def = kind.def();
                def.radius().or_else(|| Some((def.silhouette()? / 2.0).length()))
            })
            .fold(0.0, f32::max);
        let facing = o.facing;
        // A Docked carrier's along its structure's side, and one with a rear hatch's behind it, each passenger at the
        // nearest free spot of the rows.
        let dock = self.dock_of(o).filter(|&dock| carry::docked(o, Some(dock)));
        let rear = carry::rear(o.kind);
        let rings: Vec<Vec<Vec2>> = (0..rules().tuning.holding.unload_rings)
            .map(|ring| match dock {
                Some(dock) => carry::side_spots(o, dock, radius, ring),
                None if rear => carry::rear_spots(o, radius, ring),
                None => carry::ring_spots(o, radius, ring),
            })
            .collect();
        let docked = dock.is_some() || rear;
        let count = passengers.len();
        for (i, &(unit, kind)) in passengers.iter().enumerate() {
            let fits =
                |p: Vec2| self.map.contains_point(p) && self.check_unit_fits_facing(kind, p, facing, None).is_ok();
            let spot = rings.iter().find_map(|spots| {
                let n = spots.len();
                let start = if docked { 0 } else { i * n / count };
                (0..n).map(|k| spots[(start + k) % n]).find(|&p| fits(p))
            });
            let Some(pos) = spot else {
                continue;
            };
            if !self.put_on_map(unit, pos, math::facing_vector(facing)) {
                continue;
            }
            // Its facing to the bit, as its spot was judged.
            if let Some(out) = self.objects.get_mut(&unit) {
                out.facing = facing;
                out.prev_facing = facing;
            }
            self.events.push(SimEvent::Unloaded { unit, carrier });
        }
    }
}

#[cfg(test)]
mod tests;
