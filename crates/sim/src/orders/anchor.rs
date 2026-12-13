//! An anchor's launch and the teleport to it as steps of the queue (`OrderKind::PhaseAnchor`, `OrderKind::PhaseShift`;
//! `systems/mechanics/anchored_teleport.md > Stage 2: teleport`, both stages Shift-queueable), given with Shift behind
//! the unit's other orders: steps that take no time. Phase 5a starts one in the plain state, the unit standing where
//! its orders before it left it, and the step right after the phase (`Sim::step_casts`, `sim/cast_on.rs`) ends it and
//! launches from there toward its point if the unit may launch now (its cooldown judged then, `Sim::launch_anchor`),
//! or teleports if its anchor still flies (`Sim::phase_shift`), else drops it with a `SimEvent::OrderDropped`, the
//! refusal feedback, nothing spent or started. Its queued orders go on from the next tick.
//!
//! A teleport step is given only while the unit's anchor flies, as the press is (`Sim::check_shift`): a launch merely
//! queued doesn't make it available.

use glam::Vec2;

use super::state::Behaviour;
use super::steps::{OrderGate, Run, Steps};
use super::{Order, OrderKind, kinds};
use crate::ids::ObjectId;
use crate::object::Object;
use crate::sim::Reject;

/// The gate: the units whose type launches an anchor take it, but not illusions; queued, each is judged when its turn
/// comes, else only those that may launch now (`Sim::check_anchor`) take it.
impl Steps for kinds::PhaseAnchor {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, _at: Vec2) -> Result<Vec<ObjectId>, Reject> {
        let casters = gate.sim.check_caster(units, |s| s.anchor().is_some())?;
        match gate.queue {
            true => Ok(casters),
            false => gate.sim.check_anchor(casters),
        }
    }

    /// It stands, in the plain state, until the step after phase 5a ends it (module docs).
    fn run(&self, _order: &mut Order, _: Vec2, _state: &mut Behaviour, _cx: &mut Run) -> bool {
        false
    }
}

/// The gate: the units whose type launches an anchor and whose anchor flies now take it, Shift or not, else
/// `Reject::NoAnchor` (module docs).
impl Steps for kinds::PhaseShift {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, _: ()) -> Result<Vec<ObjectId>, Reject> {
        let casters = gate.sim.check_caster(units, |s| s.anchor().is_some())?;
        gate.sim.check_shift(casters)
    }

    /// It stands, in the plain state, until the step after phase 5a ends it (module docs).
    fn run(&self, _order: &mut Order, _: (), _state: &mut Behaviour, _cx: &mut Run) -> bool {
        false
    }
}

/// What `o`'s current order brings it to do in the step after phase 5a, if it is an anchor's step that phase 5a has
/// started (module docs): `Some(point)` to launch toward it, `None` inside to teleport.
pub(crate) fn casting(o: &Object) -> Option<Option<Vec2>> {
    let active = o.orders.as_ref()?.current.as_ref()?;
    match (active.order.kind, &active.state) {
        (OrderKind::PhaseAnchor { at }, Behaviour::Plain) => Some(Some(at)),
        (OrderKind::PhaseShift, Behaviour::Plain) => Some(None),
        _ => None,
    }
}
