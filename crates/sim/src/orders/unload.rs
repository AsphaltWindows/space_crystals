//! The Unload All order's behaviour (`OrderKind::UnloadAll`),
//! `factions/syndicate/units/subterranean_transport.md > Placeholder stats`: Unload All happens above
//! ground only, and the units come out around the transport (`crate::carry`).
//!
//! - **It stops**: the order's start stops the carrier, as every order's but a Move to a point does
//!   (`super::run::start`).
//! - **The unload** is a step of the economy phase (`Sim::step_unloads`, beside the buildings' that let units out),
//!   since behaviours bring no object onto the map: it waits for the carrier to come to rest (`Mover::momentum`: a
//!   tracked vehicle brakes off its speed over a few ticks), then puts its passengers on the map round it and ends the
//!   order; its queued orders go on from the next tick, as after any order that completed
//!   (`systems/controls/commands.md > Unit Command`). So the behaviour itself never completes ([`run`]).
//!   `systems/mechanics/carrying.md > Unloading`: **On the move, it stops first**: the passengers come out once the
//!   carrier is at rest.
//! - **A queued Unload All** that starts with no one aboard, or with the carrier no longer one that loads, ends with no
//!   unload: the gate judged it as it was given.
//!
//! **A Landing carrier's orders** (`systems/mechanics/carrying.md > Landing carrier`, `crate::carry`): its
//! targeted Unload All (`OrderKind::UnloadAllAt`, [`run_at`]) and its Load (`OrderKind::Load`, [`run_load`]) fly it
//! to land by Field landing, asking for it in each tick until it is on its spot (`Mover::land_at`;
//! `systems/mechanics/aircraft_landing.md > Field landing`: a blocked spot means the nearest free spot). Down, the
//! economy phase's steps do the rest and end the order (`Sim::step_unloads`, `Sim::step_loads`); a transport on the
//! move stops first, which is its landing. Neither behaviour completes by itself.

use glam::Vec2;

use super::OrderKind;
use super::state::Behaviour;
use super::steps::{OrderGate, Run, Steps};
use super::world::{Unit, World};
use super::{Order, kinds};
use crate::ids::ObjectId;
use crate::mover::{MoveGoal, MoveStatus};
use crate::object::Object;
use crate::sim::Reject;
use crate::units::Tick;

/// One tick of an Unload All (module docs): never complete, the economy phase's step ending it.
pub(super) fn run() -> bool {
    false
}

/// One tick of a targeted Unload All at `at` (module docs): until the carrier is on a spot, it asks to land at
/// the free one nearest `at`. Never complete.
pub(super) fn run_at(at: Vec2, unit: &mut Unit) -> bool {
    if unit.landing().is_none() {
        unit.mover.land_at(at);
    }
    false
}

/// One tick of a Load of unit `target` (module docs): until the carrier is on a spot, it asks to land at the
/// free one nearest the unit, beside it, the unit itself in the way (`Sim::field_spot`). Never complete: with the
/// unit gone from the map (aboard, or out of the game), the economy phase's step ends it.
pub(super) fn run_load(target: ObjectId, unit: &mut Unit, world: &World) -> bool {
    if unit.landing().is_none()
        && let Some(target) = world.get(target)
    {
        unit.mover.land_at(target.pos);
    }
    false
}

/// Whether `o`'s current order is an Unload All, untargeted or targeted, for the economy phase's step (module
/// docs).
pub(crate) fn unloading(o: &Object) -> bool {
    (o.orders.as_ref())
        .and_then(|orders| orders.current.as_ref())
        .is_some_and(|active| matches!(active.order.kind, OrderKind::UnloadAll | OrderKind::UnloadAllAt(_)))
}

/// One tick of a Drop at `at` (`crate::paradrop`): once the carrier is off any spot and not on a take-off run
/// (`Mover::holds_orders`: no one jumps during it), its flight to the point, `sent` once; there (its glide arrived), the
/// drop is due from this tick (`next`), for the economy phase's step, which ends the order (`Sim::step_drops`). Never
/// complete.
pub(super) fn run_drop(at: Vec2, sent: &mut bool, next: &mut Option<Tick>, unit: &mut Unit, world: &World) -> bool {
    if next.is_some() || unit.mover.holds_orders() || unit.landing().is_some() {
        return false;
    }
    if !*sent {
        unit.mover.go_to(MoveGoal::Point(at), None, world.tick);
        *sent = true;
    } else if unit.mover.status != MoveStatus::Moving {
        *next = Some(world.tick);
    }
    false
}

/// `factions/syndicate/units/subterranean_transport.md > Placeholder stats` (`crate::carry`): the carriers with a
/// passenger aboard take it, the others ignore it. It stands for the unload, which the step right after phase 5a makes
/// once the carrier is at rest, ending the order.
impl Steps for kinds::UnloadAll {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, _: ()) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_unload(units, None, gate.queue)
    }

    fn run(&self, _order: &mut Order, _: (), _state: &mut Behaviour, _cx: &mut Run) -> bool {
        run()
    }
}

/// `systems/mechanics/carrying.md > Landing carrier`: the carriers whose Unload All is targeted, with a passenger
/// aboard, take it. Its flight to land at the point, which its run asks for tick by tick; the economy phase's step ends
/// the order.
impl Steps for kinds::UnloadAllAt {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, at: Vec2) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_unload(units, Some(at), gate.queue)
    }

    fn run(&self, _order: &mut Order, at: Vec2, _state: &mut Behaviour, cx: &mut Run) -> bool {
        run_at(at, cx.unit)
    }
}

/// `systems/mechanics/carrying.md > Landing carrier`: the carriers that take a Load, on an own unit their hold takes,
/// take it. Its flight to land beside the unit, its unit not sent yet.
impl Steps for kinds::Load {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, unit: ObjectId) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_load(gate.player, units, unit)
    }

    fn start(&self, _order: &Order, _unit: ObjectId, unit: &mut Unit, _world: &World) -> Behaviour {
        unit.mover.stop();
        Behaviour::Load { called: false }
    }

    fn run(&self, _order: &mut Order, target: ObjectId, _state: &mut Behaviour, cx: &mut Run) -> bool {
        run_load(target, cx.unit, cx.world)
    }
}

/// `systems/mechanics/carrying.md > Paradrop (an addition to an aircraft carrier)` (`crate::paradrop`): the carriers
/// with a Paradrop take it, with passengers or without. The flight to its point, not sent, not there yet, no one
/// skipped; there, the economy phase's step lets its passengers out and ends it.
impl Steps for kinds::Drop {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, _at: Vec2) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_drop(units)
    }

    fn start(&self, _order: &Order, _at: Vec2, unit: &mut Unit, _world: &World) -> Behaviour {
        unit.mover.stop();
        Behaviour::Drop {
            sent: false,
            next: None,
            skipped: 0,
        }
    }

    fn run(&self, _order: &mut Order, at: Vec2, state: &mut Behaviour, cx: &mut Run) -> bool {
        let Behaviour::Drop { sent, next, .. } = state else {
            return true;
        };
        run_drop(at, sent, next, cx.unit, cx.world)
    }
}
