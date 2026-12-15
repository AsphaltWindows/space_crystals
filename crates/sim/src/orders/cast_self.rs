//! A cast on itself as a step of the queue (`OrderKind::CastSelf`; `systems/mechanics/energy_and_effects.md >
//! Queueing`, `systems/mechanics/ability_cooldowns.md`), given with Shift behind the unit's other orders: a step that
//! takes no time. Phase 5a starts it in the plain state, the unit standing where its orders before it left it, and the
//! step right after the phase (`Sim::step_casts`, `sim/cast_on.rs`) ends it and casts, if the unit may now (its
//! cooldown and its energy judged then, `Sim::cast_self`), else drops it with a `SimEvent::OrderDropped`, the refusal
//! feedback, nothing spent or started. A Stasis that goes off drops every order queued behind it, each with its
//! `SimEvent::OrderDropped`, so that the unit is idle when its stasis ends (`factions/colonists/units/psion.md >
//! Preservation`). Else its queued orders go on from the next tick.

use super::state::Behaviour;
use super::steps::{OrderGate, Run, Steps};
use super::{Order, OrderKind, kinds};
use crate::defs::OnSelfEffect;
use crate::ids::ObjectId;
use crate::object::Object;
use crate::sim::Reject;

/// The gate: the units whose type has the cast take it, but not illusions; queued, those whose owner has its technology
/// (`Sim::check_cast_self_gate`), each judged when its turn comes, else only those that may cast it now
/// (`Sim::check_cast_self`) take it.
impl Steps for kinds::CastSelf {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, spell: OnSelfEffect) -> Result<Vec<ObjectId>, Reject> {
        let casters = gate.sim.check_caster(units, |s| s.on_self(spell).is_some())?;
        match gate.queue {
            true => gate.sim.check_cast_self_gate(casters, spell),
            false => gate.sim.check_cast_self(casters, spell),
        }
    }

    /// It stands, in the plain state, until the step after phase 5a ends it (module docs).
    fn run(&self, _order: &mut Order, _: OnSelfEffect, _state: &mut Behaviour, _cx: &mut Run) -> bool {
        false
    }
}

/// Whether `o`'s current order is a cast on itself that phase 5a has started (module docs): its effect.
pub(crate) fn casting(o: &Object) -> Option<OnSelfEffect> {
    let active = o.orders.as_ref()?.current.as_ref()?;
    match (active.order.kind, &active.state) {
        (OrderKind::CastSelf { spell }, Behaviour::Plain) => Some(spell),
        _ => None,
    }
}
