//! The queued Mirage's behaviour (`OrderKind::Mirage`; `factions/cults/units/disciple.md > Spells > Mirage`,
//! Shift-queueing): a step that takes no time. Phase 5a starts it in the plain state, the unit standing, and the step
//! right after the phase casts it (`Sim::step_mirages`, since behaviours bring no object into the game): the order
//! ends, and the unit casts Mirage if it has the energy (`Sim::cast_mirage`), else drops it with a
//! `SimEvent::OrderDropped`; its queued orders go on from the next tick.

use super::kinds;
use super::steps::{OrderGate, Run, Steps};
use super::{Order, OrderKind, state::Behaviour};
use crate::defs::SpellDef;
use crate::ids::ObjectId;
use crate::object::Object;
use crate::sim::Reject;

/// The gate: the units whose type casts Mirage take it, but not illusions; their energy is checked when its turn
/// comes, not at the press (module docs).
impl Steps for kinds::Mirage {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, _: ()) -> Result<Vec<ObjectId>, Reject> {
        gate.sim
            .check_caster(units, |spell| matches!(spell, SpellDef::Mirage(_)))
    }

    /// It stands, in the plain state, until the step after phase 5a ends it (module docs).
    fn run(&self, _order: &mut Order, _: (), _state: &mut Behaviour, _cx: &mut Run) -> bool {
        false
    }
}

/// Whether `o`'s current order is a queued Mirage that phase 5a has started (module docs).
pub(crate) fn casting(o: &Object) -> bool {
    (o.orders.as_ref())
        .and_then(|orders| orders.current.as_ref())
        .is_some_and(|active| active.order.kind == OrderKind::Mirage && matches!(active.state, Behaviour::Plain))
}
