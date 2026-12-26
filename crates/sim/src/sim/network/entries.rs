//! Entering the Tunnel Network (`crate::network`), or a building that holds units (`crate::holding`):
//! the gate's rule for an Enter order, and the step right after phase 5a that takes units in. One rule for
//! both, by the one entry path (`network::EntryPath`). And boarding a carrier, from any side
//! ([`Sim::board`], `crate::carry`).
//!
//! **Entering** ([`Sim::step_entries`], `factions/syndicate/tunnels.md > Tunnel Network > Walking in`): right after 5a,
//! in id order, each unit whose Enter order's walk brought it into the entry path leaves the map. A unit goes in in the
//! tick it gets there, however many went before it. An order whose target is gone or no longer suits the unit ends, and
//! so does one whose walk ended short of the path (the normal Failure rule applies), or that got to a building's path
//! with its pool full (`factions/cults/structures/README.md > Entering pool buildings`: its Enter ends and the unit
//! idles beside the building, by the normal Failure rule), with a `SimEvent::EnterFailed`.
//!
//! **Descending** ([`Sim::fly_in`]): an air unit goes in by a Tier 3 Tunnel's air entry
//! door instead, once its centre is over the door (`orders::enter`): it descends into it for its
//! type's `UnitDef::air_door_ticks` (an air target), on the map
//! meanwhile, and leaves the map once the descent is over. The door lets one aircraft begin its descent every
//! `Tunnel::air_door_interval_ticks` (one aircraft per 8 frames, the same rate as the exit door), the first in id
//! order of those over it, so that two may be descending at once, as two may be rising out of the exit door.

use glam::Vec2;

use crate::economy::RATIO_ONE;
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::network::{self, EntryPath, Paths, Place};
use crate::orders::ActiveOrder;
use crate::orders::OrderKind;
use crate::orders::state::{AttackOrder, Behaviour, Enter};
use crate::progress::Progress;
use crate::ruleset::rules;
use crate::shape::Shape;
use crate::sim::{Reject, Sim};
use crate::tunnel::TunnelState;
use crate::{carry, holding, math, mirage, toggle};

impl Sim {
    /// The gate for `OrderKind::Enter(target)` (`systems/controls/commands.md > Enter`), given `units`, the player's
    /// units that take orders. The target is the player's ([`Reject::NotOwned`]), and a Tunnel in operation
    /// ([`Reject::NotATunnel`]: only a Syndicate unit whose base category the Tunnel's tier allows), or a building that
    /// holds units and isn't under construction ([`Reject::UnderConstruction`]: it can't be entered while it is). The
    /// units it lets in take the order ([`network::lets_in`]), the others ignore it; none is [`Reject::NoTransit`] at a
    /// Tunnel and [`Reject::NotAccepted`] at a building. A building's room is judged as a unit gets there, not here.
    /// Any unit of the target's owner may enter, whatever faction its type belongs to: only a debug game has others. An
    /// illusion doesn't go into a building that augments (`mirage::admitted`). Or the target is a carrier that loads
    /// now ([`Reject::NotATunnel`] otherwise: `carry::loads`, the Subterranean Transport above ground, it must be above
    /// ground), which the units of a base it takes board, the carrier itself ignoring it; none is
    /// [`Reject::NotAccepted`]. Its room is judged as a unit gets to it, as a building's is. A unit whose type is one
    /// way ignores it at a Tunnel (`network::one_way`; `factions/syndicate/units/prism.md > One way only`), and an
    /// order whose units are all one way is [`Reject::OneWay`] there.
    pub(crate) fn check_enter(
        &self,
        player: PlayerId,
        units: Vec<ObjectId>,
        target: ObjectId,
    ) -> Result<Vec<ObjectId>, Reject> {
        let object = self.referenced(target, Some(player))?;
        let building = holding::holds(object).is_some();
        let carrier = carry::def_of(object).is_some();
        if building && !object.is_operational() {
            return Err(Reject::UnderConstruction(target));
        }
        if (carrier && !carry::enterable(object)) || (!building && !carrier && !network::is_exit(object)) {
            return Err(Reject::NotATunnel(target));
        }
        // A Docked carrier only while it is docked (`carry::docked`): `systems/mechanics/carrying.md > Docked carrier`.
        if carry::def_of(object).is_some_and(carry::docks) && !self.loads_now(object) {
            return Err(Reject::NotDocked(target));
        }
        let lets_in = |id: &ObjectId| {
            (self.objects.get(id)).is_some_and(|o| {
                o.id != target && network::lets_in(object, o.kind).is_ok() && mirage::admitted(object, o)
            })
        };
        let one_way = |id: &ObjectId| (self.objects.get(id)).is_some_and(|o| network::one_way(o.kind));
        let all_one_way = !units.is_empty() && units.iter().all(one_way);
        let admitted: Vec<ObjectId> = units.into_iter().filter(lets_in).collect();
        if admitted.is_empty() {
            return Err(match (building || carrier, all_one_way) {
                (true, _) => Reject::NotAccepted(target),
                (false, true) => Reject::OneWay(target),
                (false, false) => Reject::NoTransit {
                    tunnel: target,
                    kind: None,
                },
            });
        }
        Ok(admitted)
    }

    /// The entries' step, right after phase 5a and before 5b (module docs; `docs/architecture/tick-pipeline.md > Tick pipeline`): each
    /// unit from before this tick (`first_new`) whose current order is an Enter, in id order, goes in if it has walked
    /// into its target's entry path, and loses the order if it can't go on; an air unit descends by its air
    /// entry door ([`Sim::fly_in`]); a unit boards the carrier on the map that it is on its way to
    /// ([`Sim::board`]).
    pub(in crate::sim) fn step_entries(&mut self, first_new: ObjectId) {
        let entering: Vec<(ObjectId, ObjectId, Enter, bool)> = self
            .objects
            .range(..first_new)
            // One in stasis or disabled goes in nowhere, its order kept (`crate::acts::held`).
            .filter(|(_, o)| !crate::acts::held(o))
            .filter_map(|(&id, o)| {
                let active = o.orders.as_ref()?.current.as_ref()?;
                match (active.order.kind, &active.state) {
                    (OrderKind::Enter(target), Behaviour::Enter(state)) => {
                        Some((id, target, *state, network::uses_air_doors(o.kind)))
                    }
                    // An unarmed aircraft's flight home with its Attack standing (`AttackOrder::home`).
                    (OrderKind::Attack(_), Behaviour::Attack(AttackOrder { home: Some(home), .. })) if home.flying => {
                        Some((id, home.tunnel, home.entry, true))
                    }
                    _ => None,
                }
            })
            .collect();
        let mut carriers: Vec<(ObjectId, ObjectId)> = Vec::new();
        for (unit, target, state, flies) in entering {
            if self.objects.get(&target).is_some_and(|o| carry::def_of(o).is_some()) {
                self.board(unit, target, state.walked);
                carriers.push((unit, target));
            } else if flies {
                self.fly_in(unit, target, state);
            } else {
                self.arrive_at_entry(unit, target, state.walked);
            }
        }
        self.land_carriers(&carriers);
    }

    /// The Landing carriers before `first_new` (`crate::carry`; `systems/mechanics/carrying.md > Landing carrier`), as
    /// the boardings of `entries` (each a unit and the carrier its Enter was onto) leave them, in id order: one with a
    /// unit of its owner's still on its way to board it that it has room for ([`Sim::room`]) drops its orders
    /// ([`interrupt`]) and lands where it is (Field landing, `Mover::land_at`), unless it is on a spot or still rising
    /// from one; one landed in the field with no order, whose last such unit boarded or was turned away in this step,
    /// takes off by itself (`landing::lift_off`). A unit landed in the field for any other reason stays down. Here,
    /// before the landing step, which takes the call in this tick.
    fn land_carriers(&mut self, entries: &[(ObjectId, ObjectId)]) {
        let mut wanted: Vec<ObjectId> = Vec::new();
        for &(unit, carrier) in entries {
            let (Some(o), Some(c)) = (self.objects.get(&unit), self.objects.get(&carrier)) else {
                continue;
            };
            let Some(def) = carry::def_of(c).filter(|def| carry::lands(def)) else {
                continue;
            };
            let places = carry::places_in(def, o.kind, self.extra_places(c));
            let fits = places.is_some_and(|places| places <= self.room(carrier));
            if fits && o.owner == c.owner && carry::boarding(o, carrier) {
                wanted.push(carrier);
            }
        }
        let mut carriers: Vec<ObjectId> = entries.iter().map(|&(_, carrier)| carrier).collect();
        carriers.sort_unstable();
        carriers.dedup();
        for carrier in carriers {
            let Some(o) = self.objects.get_mut(&carrier) else {
                continue;
            };
            if !carry::def_of(o).is_some_and(carry::lands) {
                continue;
            }
            if wanted.contains(&carrier) {
                interrupt(o);
            }
            let idle = o.orders.as_ref().is_some_and(|orders| orders.is_idle());
            if !idle {
                continue;
            }
            let Some(mover) = o.mover.as_mut() else {
                continue;
            };
            match (wanted.contains(&carrier), o.landing) {
                // Once it has braked off its momentum: a busy one just stopped ([`interrupt`]) lands where it stops.
                (true, None) if mover.rise.is_none() && mover.momentum == Vec2::ZERO => mover.land_at(o.pos),
                (false, Some(on)) if on.at.field().is_some() => {
                    crate::landing::lift_off(o.kind, &mut o.landing, &mut mover.rise);
                }
                _ => {}
            }
        }
    }

    /// Unit `unit`, an air unit (`network::uses_air_doors`), is on an Enter order to `target` in `state`
    /// (module docs, `orders::enter`):
    /// - **The target doesn't suit it** (it stands, is its owner's and lets the unit in, [`network::lets_in`]: a Tunnel
    ///   in operation at Tier 3, the tier it had before an upgrade under way): the order fails
    ///   (`SimEvent::EnterFailed`), the unit staying where it is, descending or not.
    /// - **It descends**: one more tick of its descent; the descent over, it goes into the network
    ///   (`SimEvent::EnteredNetwork`).
    /// - **Its centre is over the air entry door** (`network::at_air_door`, at its `network::door_spot`: a Glider
    ///   stopped over it at its approach's end) **and the door is free**
    ///   ([`TunnelState::door_free`]): its descent begins, and the door is taken for its interval
    ///   (`TunnelState::air_in`). A type that takes no time at the doors (`UnitDef::air_door_ticks` 0) goes in at
    ///   once.
    /// - Otherwise it flies on to the door, or waits over it for its turn.
    fn fly_in(&mut self, unit: ObjectId, target: ObjectId, state: Enter) {
        let Some(o) = self.objects.get(&unit) else {
            return;
        };
        let suits = self.objects.get(&target).filter(|target| {
            target.owner.is_some() && target.owner == o.owner && network::lets_in(target, o.kind).is_ok()
        });
        let (Some(paths), Some(tunnel)) = (
            suits.and_then(Paths::of_object),
            suits.and_then(|target| target.tunnel.as_ref()),
        ) else {
            self.end_entry(unit, target, false);
            return;
        };
        if let Some(mut descent) = state.descent {
            if descent.step(RATIO_ONE) {
                self.go_in(unit, target);
            } else {
                self.descend(unit, descent);
            }
            return;
        }
        let half = o.def().half_extents().unwrap_or(Vec2::ZERO);
        let door = network::door_spot(&self.map, paths.air_entry, half);
        let at_door = network::at_air_door(o.kind, o.pos, o.mover.as_ref(), door);
        if !at_door || !TunnelState::door_free(tunnel.air_in, self.tick) {
            return;
        }
        let ticks = o.def().unit.as_ref().map_or(0, |unit| unit.air_door_ticks);
        if let Some(tunnel) = self.objects.get_mut(&target).and_then(|o| o.tunnel.as_mut()) {
            tunnel.air_in = Some(self.tick);
        }
        if ticks == 0 {
            self.go_in(unit, target);
        } else {
            self.descend(unit, Progress::new(ticks));
        }
    }

    /// Air unit `unit`'s Enter descends, `descent` of it done (`Enter::descent`).
    fn descend(&mut self, unit: ObjectId, descent: Progress) {
        let active = (self.objects.get_mut(&unit))
            .and_then(|o| o.orders.as_mut())
            .and_then(|orders| orders.current.as_mut());
        match active.map(|active| &mut active.state) {
            Some(Behaviour::Enter(state)) => state.descent = Some(descent),
            Some(Behaviour::Attack(AttackOrder { home: Some(home), .. })) => home.entry.descent = Some(descent),
            _ => {}
        }
    }

    /// Unit `unit` goes into the network by `tunnel` (`SimEvent::EnteredNetwork`).
    fn go_in(&mut self, unit: ObjectId, tunnel: ObjectId) {
        if self.take_off_map(unit, Place::Network, true) {
            self.events.push(SimEvent::EnteredNetwork { unit, tunnel });
        }
    }

    /// Unit `unit` is on an Enter order to `target`, its walk over or not (`walked`).
    /// - **The target suits it** (it stands, is its owner's and lets the unit in, [`network::lets_in`]) **and the unit
    ///   has walked into the entry path** ([`EntryPath::reached_by`], by its box as it lies, a vehicle's Silhouette
    ///   turned with its facing, `Shape::bound_half`, or by the box it has facing the wall, the one its walk ends
    ///   against the wall with (`orders::enter`), where that one reaches deeper: so a vehicle that drove up along the
    ///   side and stopped there, its width to the wall, is in as one that drove up facing it): it goes into the network
    ///   (`SimEvent::EnteredNetwork`), or into the building's pool (`SimEvent::EnteredBuilding`) if the pool has room
    ///   ([`Sim::room`]), on its way or at the end of its walk alike, so a line never pauses. With no room, the order
    ///   ends as below, `full`.
    /// - **The target doesn't suit it** (`factions/syndicate/tunnels.md > Tunnel Network > Walking in > Target Tunnel
    ///   gone or unsuitable`), **or its walk ended short of the path** (the normal Failure rule; the occupied-target
    ///   rule's arrival behind standing units is such an end too): the order fails (`SimEvent::EnterFailed`). Its
    ///   queued orders go on from the next tick, as after any order that ends.
    /// - Otherwise it walks on.
    fn arrive_at_entry(&mut self, unit: ObjectId, target: ObjectId, walked: bool) {
        let Some(o) = self.objects.get(&unit) else {
            return;
        };
        let suits = self.objects.get(&target).filter(|target| {
            target.owner.is_some()
                && target.owner == o.owner
                && network::lets_in(target, o.kind).is_ok()
                && mirage::admitted(target, o)
        });
        let reached = (suits.and_then(EntryPath::of_object))
            .filter(|_| o.def().silhouette().is_some())
            .is_some_and(|path| {
                let facing_in = Shape::silhouette(o.kind, Vec2::ZERO, math::vector_angle(-path.outward)).bound_half();
                path.reached_by(o.kind, o.pos, Shape::of(o).bound_half().max(facing_in))
            });
        let building = suits.is_some_and(|target| holding::holds(target).is_some());
        match (reached, building) {
            (true, false) => self.go_in(unit, target),
            (true, true) if self.room(target) > 0 => {
                self.lower_shield_to_fire(unit, target);
                if self.take_off_map(unit, Place::Building(target), true) {
                    self.events.push(SimEvent::EnteredBuilding { unit, building: target });
                }
            }
            (true, true) => self.end_entry(unit, target, true),
            (false, _) if suits.is_some() && !walked => {}
            (false, _) => self.end_entry(unit, target, false),
        }
    }

    /// Unit `unit`, going into `building`, lowers its Riot Shield if the building's occupants fire
    /// (`ObjectDef::occupants_fire`) and its shield is up or on its way up: the toggle the player's Lower Shield gives
    /// (`toggle::toggled_kind`, `Sim::change_kind`), which goes on inside (`Sim::step_modes`), so that it fires once
    /// the shield is all the way down and comes out with it down (`factions/gdo/structures/bunker.md > Garrison`).
    pub(crate) fn lower_shield_to_fire(&mut self, unit: ObjectId, building: ObjectId) {
        let fires = (self.objects.get(&building)).is_some_and(|b| b.def().occupants_fire().is_some());
        let lowered = (self.objects.get(&unit)).and_then(|o| toggle::toggled_kind(o.kind, false));
        if let (true, Some(lowered)) = (fires, lowered) {
            self.change_kind(unit, lowered, None);
            if let Some(o) = self.objects.get_mut(&unit) {
                toggle::settle(o);
            }
        }
    }

    /// Unit `unit` is on an Enter order to `carrier`, a carrier on the map (`crate::carry`), its walk over or not
    /// (`walked`; `orders::enter`):
    /// - **The carrier suits it** (it is its owner's, loads now and takes the unit's base, [`network::lets_in`]) **and
    ///   the unit is within Proximity of it** (`Orders::proximity_su`, the gap between their shapes as they lie, edge
    ///   to edge, from any side): it boards (`SimEvent::Boarded`), off the map at the carrier
    ///   (`network::Place::Carrier`), if the carrier has room for it ([`Sim::room`]: as many places free as it takes,
    ///   `carry::places`), on its way or at the end of its walk alike. With no room, the order ends as below, `full`,
    ///   as at a full building: **Placeholder (not in the design: a unit that gets to a full
    ///   Transport)**.
    /// - **The carrier is in stasis or disabled** (`crate::acts::held`), and suits it, near it with room: it waits
    ///   beside it, and boards once it is released.
    /// - **The carrier doesn't suit it, or its walk ended short of it** (the normal Failure rule,
    ///   as at an entry path): the order fails (`SimEvent::EnterFailed`).
    /// - Otherwise it walks on, after the carrier.
    ///
    /// A Docked carrier suits it only while it is docked (`carry::docked`): one that took off before the unit
    /// got to it leaves it where it is, idle (`systems/mechanics/carrying.md > Docked carrier`).
    ///
    /// A Hangar carrier that suits it (`carry::hangar`; `systems/mechanics/carrying.md > Hangar carrier`) never ends
    /// the order for want of room, or by the walk's end: a unit that gets to it full, or in stasis or disabled
    /// (`factions/colonists/units/carrier.md > In stasis`), keeps its Enter and follows it (`orders::enter`), and
    /// boards as soon as it is near with room and the carrier takes it in.
    pub(in crate::sim) fn board(&mut self, unit: ObjectId, carrier: ObjectId, walked: bool) {
        let (Some(o), Some(c)) = (self.objects.get(&unit), self.objects.get(&carrier)) else {
            return;
        };
        let loads = self.loads_now(c);
        let undocked = carry::def_of(c).is_some_and(carry::docks) && !loads;
        let suits = !undocked
            && c.owner.is_some()
            && c.owner == o.owner
            && network::lets_in(c, o.kind).is_ok()
            && mirage::admitted(c, o);
        let places = carry::def_of(c).and_then(|def| carry::places_in(def, o.kind, self.extra_places(c)));
        // Through its back alone for a carrier with a rear hatch, from behind it (`carry::rear_edge`, `carry::behind`).
        let rear = carry::rear(c.kind);
        let side = if rear { carry::rear_edge(c) } else { Shape::of(c) };
        let near = Shape::of(o).gap(&side) <= rules().tuning.orders.proximity_su
            && (!rear || carry::behind(c.kind, c.pos, c.facing, o.pos));
        let room = places.is_some_and(|places| places <= self.room(carrier));
        let follows = carry::def_of(c).is_some_and(carry::hangar);
        match (suits, near) {
            // A Landing carrier not down yet, which lands for it (`carry::enterable`), or one in stasis or disabled,
            // which takes no one in (`crate::acts::held`): it waits beside it.
            (true, true) if room && (!loads || crate::acts::held(c)) => {}
            (true, true) if room => {
                if self.take_off_map(unit, Place::Carrier(carrier), true) {
                    self.events.push(SimEvent::Boarded { unit, carrier });
                }
            }
            (true, true) if follows => {}
            (true, true) => self.end_entry(unit, carrier, true),
            (true, false) if !walked || follows => {}
            _ => self.end_entry(unit, carrier, false),
        }
    }

    /// `unit`'s Enter order on `target` ends where it stands, the unit idle (`SimEvent::EnterFailed`; `full`: for want
    /// of room in a building's pool, or aboard a carrier).
    fn end_entry(&mut self, unit: ObjectId, target: ObjectId, full: bool) {
        let Some(o) = self.objects.get_mut(&unit) else {
            return;
        };
        // An unarmed aircraft's flight home with its Attack standing goes on to another Tunnel, or drops the Attack
        // without one (`Sim::step_unarmed`).
        match o.orders.as_mut().and_then(|orders| orders.current.as_mut()) {
            Some(ActiveOrder {
                state: Behaviour::Attack(state),
                ..
            }) => state.home = None,
            _ => {
                if let Some(orders) = &mut o.orders {
                    orders.current = None;
                }
            }
        }
        if let Some(mover) = &mut o.mover {
            mover.stop();
        }
        self.events.push(SimEvent::EnterFailed { unit, target, full });
    }
}

/// Landing carrier `o`, a unit of its owner's on its way to board it with room for it ([`Sim::land_carriers`]), stops
/// whatever it was doing (`systems/mechanics/carrying.md > Landing carrier`: Enter interrupts whatever it was doing
/// and its orders are dropped): its orders end, current and queued, and its move with them, so that it brakes off
/// its momentum where it is before it lands ([`Sim::land_carriers`]); a chopper leaves the
/// tower it is attached to, whose supply loop would give it orders again; and one on a structure's spot, landing or
/// down, takes off (`landing::lift_off`), to land where it is once risen, as any idle one does. One idle, or down
/// in the field already, goes on as it is.
fn interrupt(o: &mut crate::object::Object) {
    let busy = o.orders.as_ref().is_some_and(|orders| !orders.is_idle());
    if busy {
        if let Some(orders) = o.orders.as_mut() {
            orders.current = None;
            orders.queue.clear();
        }
        if let Some(mover) = o.mover.as_mut() {
            mover.stop();
        }
    }
    if let Some(chopper) = o.chopper.as_mut() {
        chopper.attached = None;
    }
    if o.landing.is_some_and(|landing| landing.at.structure().is_some())
        && let Some(mover) = o.mover.as_mut()
    {
        crate::landing::lift_off(o.kind, &mut o.landing, &mut mover.rise);
    }
}
