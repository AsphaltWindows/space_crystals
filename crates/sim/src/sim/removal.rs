//! The one way objects leave the game: destroyed in combat (phase 5e) or removed by a debug command. Whatever the
//! cause, every reference other objects hold to them goes too, so no state ever names an object that is gone, but
//! for the orders that outlive their targets (`orders::Order::outlives_target`, the one rule of design changes 0134
//! and 0139): an order on an object its holder's owner remembers out of its sight goes on as if the object stood,
//! until the owner sees its place ([`Sim::follow_targets`], at the end of the tick), and so does a rally point on it;
//! a Gather on its way to its patch's spot goes on there.

use glam::Vec2;

use super::{Sim, builds};
use crate::combat;
use crate::economy;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::movement;
use crate::mover::{MoveGoal, MoveStatus};
use crate::object::Object;
use crate::orders::{Behaviour, Order};
use crate::production;

impl Sim {
    /// Removes the objects `ids` (those that exist), each with a `SimEvent::Removed`, in id order. Then, for every
    /// other object: an order naming one of them completes if it is the current order and is dropped if queued
    /// (`systems/controls/command_behaviors.md > AttackingObject` 5: the target destroyed, the behaviour is complete;
    /// `systems/controls/command_behaviors.md > MovingToObject > Completion`: a Follow ends when its target dies); a
    /// behaviour that engaged one by itself drops it (`Orders::forget`); a move towards one ends as
    /// `MoveStatus::TargetLost`; an attack on one stops (`combat::AttackState::forget`).
    ///
    /// A plate takes its patch along if that is depleted, in the same tick (`factions/gdo/economy.md >
    /// ExtractionPlate > On destruction`: "the patch is removed from the map"; a debug removal stands for a
    /// destruction), which opens its tile (design change 0038); a patch with crystals left stays, uncovered. A plate
    /// whose patch is removed from under it (a debug command) mines nothing from then on. (M6-GD) An operator takes its
    /// drone along, which falls without exploding (`factions/gdo/units/drone_operator.md > Drone limits — how a drone
    /// ends`: "Its **operator dies**"; `Sim::drones_of`), and an operator whose drone goes is free. (M6-GH1) An
    /// Airfield's aircraft are unassigned as it goes (`crate::aircraft`), and (M6-GH2) those landed on it, landing or
    /// down, die with it (design change 0428 point 3: "**Aircraft landed on it are destroyed with it**";
    /// `Sim::landed_on`, `crate::landing`), one taking off from it escaping, unassigned. (M6-CM) A Disciple takes its
    /// illusions along, which vanish with no death, those held in a building too (`factions/cults/units/disciple.md >
    /// Spells > Mirage`: "an illusion lasts until it **dies**, its **parent dies**, or the parent **casts Mirage
    /// again** [...]. An illusion inside a Garrison when it ends simply vanishes"; `Sim::illusions_of`).
    ///
    /// A producer's whole queue is refunded as if cancelled, a finished unit waiting inside for the doorway included
    /// (design changes 0084 and 0085, `Sim::refund_production`); of the army cap it frees what its unit in production
    /// took, the only one of the queue that took any (design change 0143). But a building that trains the units inside
    /// it lets its finished one out trained, unrefunded (design change 0349 point 3: "comes out as the trained unit,
    /// with no refund"; `Sim::evacuations`, before the refunds).
    /// A rally point on a removed object resets to None, and a unit in the doorway of a removed building is an
    /// ordinary unit from then on.
    ///
    /// A constructor refunds its construction or its ready building to its owner as if cancelled (design change 0084,
    /// `Sim::refund_constructors`).
    ///
    /// A worker's pending Build orders are refunded at the current top price once it has gone (`sim/builds.rs`;
    /// design change 0289 point 1), and a site's worker comes out at the centre of its footprint, the Supplies paid for
    /// it lost (`sim/sites.rs`, design change 0234).
    ///
    /// A worker gathering at a patch that goes keeps its Gather, and heads for where the patch was
    /// (`Sim::keep_gatherers_on_spots`, design change 0134). A worker on its way back to a drop-off that goes takes
    /// the nearest other at once (`Sim::reassign_drop_offs`, design change 0170); any other forgets it
    /// (`Worker::forget`).
    ///
    /// Design change 0139 (`core/vision.md > Explored > Targeting remembered objects`: "Nothing about the real state
    /// leaks"): the orders that outlive their targets stay (`orders::Order::outlives_target`): an Attack, a Move to an
    /// object and a Gather, current or queued, on an object their holder's owner remembers out of its sight
    /// (`PlayerVision::remembered_record`, by the vision the last tick left), and a Gather on its way to its spot.
    /// The behaviours go on to the last-known position, and end once the owner sees the place
    /// ([`Sim::follow_targets`]). A rally point on a remembered object stays too. Everything else lets go of the
    /// object, the move and the attack included, which never name a remembered object
    /// (`orders::travel::walk_to_remembered`, the Gather's legs).
    ///
    /// A Tunnel leaves its expansions neutral, destroys its unfinished ones and strands the network units no remaining
    /// Tunnel can let out (`factions/syndicate/tunnels.md > Losing Tunnels`, slice M4-H: `sim/tunnels.rs`), once it
    /// and everything else of `ids` has gone.
    ///
    /// Everyone inside a building that holds units comes out alive inside its former footprint, all at once, once it
    /// and everything else of `ids` has gone, in the same call, so always before the defeat check
    /// (`factions/cults/economy.md > Cults Building Mechanics > Evacuation on Destruction`; slice M5-F1, design change
    /// 0349; `sim/holding/evacuation.rs`).
    ///
    /// The grids aren't touched: phase 5b catches up with a footprint that went away, and a removal after it must
    /// sync them (`paths::sync`).
    pub(super) fn remove_objects(&mut self, ids: &[ObjectId]) {
        let mut gone: Vec<ObjectId> = ids.to_vec();
        gone.extend(
            ids.iter()
                .filter_map(|&id| economy::mining::depleted_patch(&self.objects, id)),
        );
        // (M6-GD) An operator takes its drone along, which falls (`Sim::drones_of`, `crate::tether`).
        gone.extend(self.drones_of(ids));
        // (M6-GH2) An Airfield takes along the aircraft landed on it, landing or down (`Sim::landed_on`,
        // `crate::landing`).
        gone.extend(self.landed_on(ids));
        // (M6-CM) A Disciple takes its illusions along, which vanish (`Sim::illusions_of`, `crate::mirage`): those on
        // the map with it, those held in a building once everything else has gone.
        let (illusions, held_illusions) = self.illusions_of(ids);
        gone.extend(illusions);
        gone.sort_unstable();
        gone.dedup();
        // (M6-ST1) A carrier takes its passengers along, who die with it (`Sim::passengers_of`, `crate::carry`): their
        // deaths told now, while it is there to say where, and they leave the game once everything else has gone.
        let passengers = self.passengers_of(&gone);
        self.passengers_die(&passengers);
        // The units inside the buildings that go (`sim/holding/evacuation.rs`): first, with a finished training taken
        // off its queue unrefunded (design change 0349 point 3), before the refunds below.
        let evacuations = self.evacuations(&gone);
        // The workers gathering at a patch that goes, while it is still there to say where it was
        // (`Sim::keep_gatherers_on_spots`), and those on their way back to a drop-off that goes
        // (`Sim::reassign_drop_offs`).
        self.keep_gatherers_on_spots(&gone);
        self.reassign_drop_offs(&gone);
        for &id in &gone {
            self.refund_production(id);
        }
        self.refund_constructors(&gone);
        let builds: Vec<_> = (gone.iter().filter_map(|id| self.objects.get(id)))
            .flat_map(builds::dropped_of)
            .collect();
        let builders = self.site_builders(&gone);
        // The Tunnels among them, as they are before they go (slice M4-H, `sim/tunnels.rs`).
        let tunnels = self.lost_tunnels(&gone);
        gone.retain(|id| self.objects.remove(id).is_some());
        self.refund_builds(&builds);
        self.release_builders(&builders);
        if gone.is_empty() {
            return;
        }
        self.events.extend(gone.iter().map(|&id| SimEvent::Removed(id)));
        self.forget_references(&gone);
        // Everyone inside comes out alive inside the footprints, which have gone (slice M5-F1, design change 0349).
        self.evacuate(&evacuations);
        // What the Tunnels leave behind (`factions/syndicate/tunnels.md > Losing Tunnels`, `sim/tunnels.rs`): their
        // expansions neutral, their unfinished ones destroyed, and the network units stranded.
        self.lose_tunnels(&tunnels);
        // (M6-CM) "An illusion inside a Garrison when it ends simply vanishes" (`crate::mirage`).
        self.remove_held(&held_illusions);
        // (M6-ST1) `factions/syndicate/units/subterranean_transport.md > Destroyed with passengers`: "If it is
        // destroyed, **all infantry inside die** with it" (`crate::carry`).
        self.remove_held(&passengers);
    }

    /// The reference cleanup of a removal, without its effects of a death (plan decision T30): every object, and
    /// every unit held off the map (`crate::network`), drops its references to the objects `gone` (sorted by id),
    /// which have left the map: removed from the game ([`Sim::remove_objects`]) or taken into a Tunnel Network
    /// (`Sim::take_off_map`, where "orders, attacks and follows on it end, and rallies on it reset", as for a
    /// death). The orders that outlive their targets stay ([`forget`]). So do the projectiles aimed at them, which fly
    /// on to where they were locked (`combat::projectiles::forget`).
    pub(super) fn forget_references(&mut self, gone: &[ObjectId]) {
        let vision = &self.vision;
        let held = self.held.values_mut().map(|held| &mut held.object);
        for o in self.objects.values_mut().chain(held) {
            let owner_vision = o.owner.and_then(|owner| vision.player(owner));
            let remembered = |id: ObjectId| owner_vision.is_some_and(|v| v.remembered_record(id).is_some());
            forget(o, gone, remembered);
        }
        combat::projectiles::forget(&mut self.projectiles, gone);
    }

    /// The end of the tick, on the vision it leaves (`Sim::step`, after `Vision::remember`): the orders and rally
    /// points that name an object follow what their owner knows of it.
    /// - Design change 0139: an object a player remembered, and whose place it now sees without it
    ///   (`PlayerVision::seen_gone`), is gone to that player: its orders that name it end "the way it would for a
    ///   vanished target" ("the unit stops there and takes its next queued order or idles": the current one completes
    ///   where the unit is, a queued one is dropped), and its rally points on it reset to None. A current Gather goes
    ///   on to its spot instead, and looks round there ("Gather: the redirect rules", `orders::Order::outlives_target`).
    ///   An object that still exists elsewhere (its footprint changed) is left to the view of it (`TargetView`).
    /// - Design change 0088: a rally point on an enemy unit turns into a ground rally point once the unit leaves its
    ///   owner's sight (`production::rally::follow`).
    pub(super) fn follow_targets(&mut self) {
        for vision in self.vision.players() {
            let gone: Vec<ObjectId> = vision
                .seen_gone()
                .iter()
                .copied()
                .filter(|id| !self.objects.contains_key(id))
                .collect();
            if gone.is_empty() {
                continue;
            }
            let player = vision.player();
            for o in self.objects.values_mut().filter(|o| o.owner == Some(player)) {
                forget_seen_gone(o, &gone);
            }
        }
        production::rally::follow(&mut self.objects, &self.vision);
    }
}

/// `o` drops every reference to the objects `gone` (sorted by id), but for its orders that outlive their targets
/// (`orders::Order::outlives_target`; `remembered` says whether its owner remembers an object out of its sight) and
/// its rally point on a remembered object (design change 0139).
fn forget(o: &mut Object, gone: &[ObjectId], remembered: impl Fn(ObjectId) -> bool) {
    let is_gone = |id: ObjectId| gone.binary_search(&id).is_ok();
    let ends = |order: &Order, state: Option<&Behaviour>| {
        (order.target()).is_some_and(|id| is_gone(id) && !order.outlives_target(state, remembered(id)))
    };
    if let Some(orders) = &mut o.orders {
        if (orders.current.as_ref()).is_some_and(|active| ends(&active.order, Some(&active.state))) {
            orders.current = None;
        }
        orders.queue.retain(|order| !ends(order, None));
        // The enemies its behaviours engaged by themselves (`orders::state`).
        orders.forget(&is_gone);
    }
    // (M3-L3) Slice M3-G2 also stopped a walk to a point here when it ended the order: the walk to where the target
    // was last seen, which went on there without an order (`behaviours_soak`'s seed 17). Design change 0200 removed
    // that walk, and a walk to a remembered target (0139) outlives the target, as its order does. A back-off from a
    // target inside the unit's MinRange, the one walk to a point left, ends at the unit's next turn in 5a, as any
    // move left over from an order (`orders::engage::idle`, or the start of its next order).
    if let Some(mover) = &mut o.mover
        && let MoveGoal::Object { id, .. } = mover.goal
        && is_gone(id)
    {
        mover.finish(MoveStatus::TargetLost);
    }
    if let Some(attack) = &mut o.attack {
        attack.forget(gone);
    }
    // (M6-GD) An operator whose drone has gone is free (`crate::tether`). A drone goes with its operator
    // (`Sim::drones_of`); one whose operator has left the map some other way falls in the tether's next step.
    if o.drone.is_some_and(is_gone) {
        o.drone = None;
    }
    // (M6-GH1) An aircraft whose Airfield has gone is unassigned (`crate::aircraft`;
    // `systems/mechanics/aircraft_landing.md > Assigned base`: "**Airfield destroyed**: its aircraft become
    // **unassigned** [...] **There is no automatic reassignment**, even if another Airfield has room"). A Rebase to it
    // ends with it, and a Return to Base where the unit is, in its next tick (`orders::air_base`).
    if let Some(aircraft) = &mut o.aircraft
        && aircraft.base.is_some_and(is_gone)
    {
        aircraft.base = None;
    }
    // A chopper whose tower has gone is unattached, and a tower whose station has gone has no schedule
    // (`crate::supply_run`); one landed on a tower that goes goes with it (`Sim::landed_on`).
    crate::supply_run::forget(o, &is_gone);
    // An attacker that is gone, which an idle unit no longer answers (`Object::attacked_by`).
    if o.attacked_by.is_some_and(is_gone) {
        o.attacked_by = None;
    }
    // A relay through an object that is gone (`crate::relay`).
    crate::relay::forget(o, &is_gone);
    if o.extractor.is_some_and(|extractor| is_gone(extractor.patch)) {
        o.extractor = None;
    }
    // A rally point on an object that is gone resets to None (`factions/gdo/structures/barracks.md > RallyPoint
    // behavior`; for an enemy unit only while its owner saw it, `production::rally::follow`), but for one on a
    // remembered object (design change 0139: "A rally point on an enemy structure stays on it after it leaves sight").
    if let Some(production) = &mut o.production {
        production.forget(|id| is_gone(id) && !remembered(id));
    }
    if let Some(worker) = &mut o.worker {
        worker.forget(&is_gone);
    }
    // A Tunnel's eject queue (`crate::network`): a queued unit that is gone leaves it, and a rally order on an object
    // that is gone goes, so that the unit walks straight out and idles.
    if let Some(tunnel) = &mut o.tunnel {
        tunnel.eject.retain(|entry| !is_gone(entry.unit));
        for entry in &mut tunnel.eject {
            if entry.order.and_then(|order| order.target()).is_some_and(is_gone) {
                entry.order = None;
            }
        }
        // The expansion it was building is gone, cancelled or destroyed: its operation ends (slice M4-F,
        // `sim/expansions.rs`).
        if (tunnel.operation).is_some_and(|operation| operation.site().is_some_and(is_gone)) {
            tunnel.operation = None;
        }
    }
    // The building whose doorway a unit stood in: nothing is left to overlap, nor to leave along (design change
    // 0145). `core/entities.md > Structure Type > Exit Doorway` (point 2: "the unit then walks out toward its
    // RallyPoint (or straight out of the exit side if there is none)") doesn't say what happens when the building
    // goes meanwhile. The Director's reading (slice A2a): one walking out without a goal stands where it is, as one
    // that has walked out does (`movement`), and one walking out toward its rally point goes on there.
    if let Some(mover) = &mut o.mover
        && mover.exit.is_some_and(is_gone)
    {
        mover.exit = None;
        mover.exit_heading = None;
        if mover.goal == MoveGoal::None && mover.sidestep.is_none() && mover.momentum == Vec2::ZERO {
            movement::stand(mover);
        }
    }
}

/// [`Sim::follow_targets`]: `o`'s owner has seen the objects `gone` (sorted by id) gone, which it remembered until
/// now: its orders that name one end, the current one where the unit is, but for a Gather on its way to its spot
/// (`orders::Order::outlives_target`); and its rally point on one resets.
fn forget_seen_gone(o: &mut Object, gone: &[ObjectId]) {
    let is_gone = |id: ObjectId| gone.binary_search(&id).is_ok();
    let ends = |order: &Order, state: Option<&Behaviour>| {
        (order.target()).is_some_and(|id| is_gone(id) && !order.outlives_target(state, false))
    };
    if let Some(orders) = &mut o.orders {
        if (orders.current.as_ref()).is_some_and(|active| ends(&active.order, Some(&active.state))) {
            orders.current = None;
            // The walk to the last-known position, a move to a point, stops there.
            if let Some(mover) = &mut o.mover
                && mover.goal != MoveGoal::None
            {
                mover.stop();
            }
        }
        orders.queue.retain(|order| !ends(order, None));
    }
    if let Some(production) = &mut o.production {
        production.forget(is_gone);
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::combat::{AttackPhase, AttackState};
    use crate::defs::ObjectKind;
    use crate::ids::PlayerId;
    use crate::orders::state::Pursuit;
    use crate::orders::{ActiveOrder, Auto, Behaviour, OrderGroup, OrderKind, Target};
    use crate::scenarios;

    /// Every kind of reference: orders, a move towards an object, an attack, and what the behaviours engaged by
    /// themselves.
    #[test]
    fn removal_clears_every_reference_to_the_removed() {
        let mut sim = Sim::new(&scenarios::empty(8, 6));
        let mut unit = |x| {
            sim.insert_object(
                ObjectKind::Peacekeeper,
                Some(PlayerId(1)),
                Vec2::new(x, 100.0),
                None,
                None,
            )
        };
        let (a, b, c) = (unit(100.0), unit(200.0), unit(300.0));
        let order = |kind| Order {
            kind,
            group: OrderGroup(0),
            slot: None,
        };
        let o = sim.objects.get_mut(&a).unwrap();
        let orders = o.orders.as_mut().unwrap();
        orders.current = Some(ActiveOrder {
            order: order(OrderKind::Move(Target::Object(b))),
            since: 1,
            state: Behaviour::default(),
        });
        let point = order(OrderKind::Move(Target::Point(Vec2::ONE)));
        orders
            .queue
            .extend([order(OrderKind::Attack(b)), order(OrderKind::Attack(c)), point.clone()]);
        let mover = o.mover.as_mut().unwrap();
        mover.go_to(MoveGoal::Object { id: b, reach: 10.0 }, None, 1);
        o.attack = Some(AttackState {
            target: Some(b),
            phase: Some(AttackPhase::Aiming { target: b }),
            elapsed: 1,
            location: None,
            turret: None,
            target_lock: None,
            power_carry: 0,
        });
        // Unit c holds its position and engaged b by itself; the idle unit d went for b on its own.
        let d = sim.insert_object(
            ObjectKind::Peacekeeper,
            Some(PlayerId(1)),
            Vec2::new(400.0, 100.0),
            None,
            None,
        );
        sim.objects.get_mut(&c).unwrap().orders.as_mut().unwrap().current = Some(ActiveOrder {
            order: order(OrderKind::Hold),
            since: 1,
            state: Behaviour::Hold { target: Some(b) },
        });
        sim.objects.get_mut(&d).unwrap().orders.as_mut().unwrap().auto = Auto::Engaging {
            pursuit: Pursuit {
                chasing: true,
                ..Pursuit::new(b)
            },
            origin: Vec2::ZERO,
            answering: false,
        };
        assert_eq!(crate::testing::referenced_ids(&sim.objects[&c]), [b]);
        assert_eq!(crate::testing::referenced_ids(&sim.objects[&d]), [b]);
        sim.events.clear();

        sim.remove_objects(&[b, ObjectId(99), b]);
        // (No player has a record of a unit, so nothing here outlives it.)
        assert_eq!(sim.events, [SimEvent::Removed(b)], "once, and only what existed");
        assert!(!sim.objects.contains_key(&b));
        let o = &sim.objects[&a];
        let orders = o.orders.as_ref().unwrap();
        assert_eq!(orders.current, None, "the current order completed");
        assert_eq!(orders.queue, [order(OrderKind::Attack(c)), point]);
        let mover = o.mover.as_ref().unwrap();
        assert_eq!((mover.goal, mover.status), (MoveGoal::None, MoveStatus::TargetLost));
        assert_eq!(o.attack, Some(AttackState::default()));
        let held = sim.objects[&c].orders.as_ref().unwrap();
        assert!(matches!(
            held.current.as_ref().map(|active| &active.state),
            Some(Behaviour::Hold { target: None })
        ));
        assert_eq!(sim.objects[&d].orders.as_ref().unwrap().auto, Auto::default());
        assert_eq!(crate::testing::dangling_references(&sim), []);
    }
}
