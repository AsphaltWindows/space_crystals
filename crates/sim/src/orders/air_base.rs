//! An aircraft's flight to its Airfield (`OrderKind::Rebase`, `OrderKind::ReturnToBase`,
//! `crate::aircraft`): `systems/mechanics/aircraft_landing.md > Assigned base`.
//! Return to Base: fly there, land and rearm, which an aircraft out of ammo also gets by itself
//! ("**Automatic return**").
//!
//! - **Its start**: the unit flies to the centre of its base ([`destination`]): for a Rebase, the Airfield that
//!   `Sim::give_order` assigned it to as the order was given. The landing step right after this phase sends
//!   it on to its landing slot, and lands it there (`Sim::step_landings`, `crate::landing`). One on a slot of its base
//!   already stays there: the order lifts it off no more than it flies it anywhere (`crate::landing::take_off`).
//! - **Its end** ([`run`]): once it is down on its slot, as its landing's frames are all done
//!   (`systems/mechanics/aircraft_landing.md > Assigned base`):
//!   an order queued behind the flight starts in the next tick
//!   and lifts it off, its rearm cut short, as an order given during rearming does (`crate::landing::take_off`). With
//!   none, it stays landed, idle, and rearms there (`crate::landing::rearm`, whatever its order).
//! - **No base**: its Airfield destroyed on the way, which unassigns it (`Sim::remove_objects`),
//!   or a unit that got the order unassigned (a hand-edited save's:
//!   the gate refuses it the order). The order ends where the unit is, at once.

use glam::Vec2;

use super::state::Behaviour;
use super::steps::{OrderGate, Run, Steps, head_for};
use super::world::{Unit, World};
use super::{Order, kinds};
use crate::ids::ObjectId;
use crate::sim::Reject;

/// Where the unit's flight goes: the centre of its base, if it has one (`Unit::base`) and the Airfield still stands.
/// Nowhere for an aircraft on a slot of its base already, which stays there (module docs).
pub(super) fn destination(unit: &Unit, world: &World) -> Option<Vec2> {
    if unit.on_slot() {
        return None;
    }
    let base = world.get(unit.base()?)?;
    Some(base.pos)
}

/// One tick of the flight (module docs): whether it is complete. Once the aircraft is down on its slot,
/// rearmed or not; the landing step lands it, and the economy phase rearms it.
pub(super) fn run(unit: &mut Unit) -> bool {
    if unit.base().is_none() {
        unit.mover.stop();
        return true;
    }
    unit.landing().is_some_and(|landing| landing.descent.done())
}

/// `systems/mechanics/aircraft_landing.md > Assigned base` (`crate::aircraft`): the aircraft that the Airfield has room
/// for take it, the others ignore it. It flies to the centre of its Airfield; one on a slot of it already stands.
impl Steps for kinds::Rebase {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, airfield: ObjectId) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_rebase(gate.player, units, airfield)
    }

    fn start(&self, order: &Order, _airfield: ObjectId, unit: &mut Unit, world: &World) -> Behaviour {
        head_for(order, destination(unit, world), unit, world)
    }

    fn run(&self, _order: &mut Order, _airfield: ObjectId, _state: &mut Behaviour, cx: &mut Run) -> bool {
        run(cx.unit)
    }
}

/// `systems/mechanics/aircraft_landing.md > Assigned base`: the aircraft with a base take it, and fly there as a
/// Rebase does; one without a base stands, and its order ends at once.
impl Steps for kinds::ReturnToBase {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, _: ()) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_return(units)
    }

    fn start(&self, order: &Order, _: (), unit: &mut Unit, world: &World) -> Behaviour {
        head_for(order, destination(unit, world), unit, world)
    }

    fn run(&self, _order: &mut Order, _: (), _state: &mut Behaviour, cx: &mut Run) -> bool {
        run(cx.unit)
    }
}

/// `factions/cults/units/pilgrim.md > On the runway`: the aircraft that land on runways take it, the others ignore it.
/// It stands for the landing step, which flies it to the runway and lands it (`sim/landing/runway.rs`); the order ends
/// once it is down.
impl Steps for kinds::Land {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, runway: ObjectId) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_land(gate.player, units, runway)
    }

    fn run(&self, _order: &mut Order, _runway: ObjectId, _state: &mut Behaviour, cx: &mut Run) -> bool {
        cx.unit.landing().is_some_and(|landing| landing.descent.done())
    }
}
