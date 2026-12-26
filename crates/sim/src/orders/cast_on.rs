//! A targeted unit cast as an order (`OrderKind::CastOn`; `systems/mechanics/energy_and_effects.md > Cast archetypes >
//! Targeted unit cast`, `> Queueing`), given by a cast out of range or replacing a cast approach
//! (`Ability::CastOn`, `Sim::casts_at_once`), or queued with Shift.
//!
//! - **The approach** ([`Behaviour::Approach`]): a cast with a range closes in on its target until the target, from
//!   the caster's centre, is within it (`defs::OnUnitDef::range`), as an Attack closes in to its weapon's Range
//!   (`orders::engage::close_in`), following a target that moves (`MoveGoal::Object`, whose path phase 5c keeps aimed
//!   at it). A cast without a range doesn't move.
//! - **The cast**: once in range, or at once without a range, or when its target is out of its owner's sight or gone,
//!   or its move failed, the order stands in the plain state, and the step right after phase 5a (`Sim::step_casts`,
//!   `sim/cast_on.rs`) ends it and casts, if the caster has the energy and the target is still one the cast takes,
//!   within range, else drops it with a `SimEvent::OrderDropped`, the refusal feedback. Its queued orders go on from
//!   the next tick. The order outlives its target (`Order::outlives_target`), so that it is judged at its turn.
//! - **A cast source with a turn rate** (`crate::cast_source`): the order stands in the plain state until the source
//!   faces its target, which it turns toward from the order's start ([`target`]); a target that leaves the range
//!   meanwhile is closed in on again.

use super::state::{Approach, Behaviour};
use super::steps::{OrderGate, Run, Steps};
use super::world::{Known, Unit, World};
use super::{Order, OrderKind, kinds};
use crate::defs::OnUnitEffect;
use crate::ids::ObjectId;
use crate::mover::{MoveGoal, MoveStatus};
use crate::object::Object;
use crate::sim::Reject;
use crate::units::SU_PER_GU;

/// The gate: the first unit in id order that may cast it on `target` takes it, one cast a press
/// (`Sim::check_cast_on`); its energy is judged at the press unless the order is queued, and then at its turn. A cast
/// that may not be queued (`OnUnitDef::queueable`) is refused Shift-queued, [`Reject::NotQueueable`].
impl Steps for kinds::CastOn {
    fn check(
        &self,
        gate: &OrderGate,
        units: Vec<ObjectId>,
        (spell, target): (OnUnitEffect, ObjectId),
    ) -> Result<Vec<ObjectId>, Reject> {
        let caster = gate.sim.check_cast_on(&units, spell, target, !gate.queue)?;
        let queueable = (gate.sim.object(caster)).and_then(|o| crate::sim::cast_on::def_of(o.kind, spell));
        if gate.queue && queueable.is_some_and(|def| !def.queueable) {
            return Err(Reject::NotQueueable);
        }
        Ok(vec![caster])
    }

    fn start(&self, _order: &Order, _: (OnUnitEffect, ObjectId), unit: &mut Unit, _world: &World) -> Behaviour {
        unit.mover.stop();
        Behaviour::Approach(Approach::default())
    }

    /// The approach, then the plain state, in which the step after phase 5a casts it (module docs).
    fn run(
        &self,
        _order: &mut Order,
        (spell, target): (OnUnitEffect, ObjectId),
        state: &mut Behaviour,
        cx: &mut Run,
    ) -> bool {
        match state {
            Behaviour::Approach(approach) => {
                if approach_done(cx.unit, spell, target, approach, cx.world) {
                    *state = Behaviour::Plain;
                }
                false
            }
            // Only a cast that waits for its cast source stands here past the step after 5a (module docs).
            Behaviour::Plain => {
                let mut approach = Approach::default();
                if !approach_done(cx.unit, spell, target, &mut approach, cx.world) {
                    *state = Behaviour::Approach(approach);
                }
                false
            }
            _ => true,
        }
    }
}

/// One tick of the approach to `target` (module docs): whether it is over, the caster standing.
fn approach_done(unit: &mut Unit, spell: OnUnitEffect, target: ObjectId, state: &mut Approach, world: &World) -> bool {
    let range = crate::sim::cast_on::def_of(unit.kind, spell).and_then(|def| def.range);
    let (Some(range), Known::Seen(view)) = (range, world.known(unit.owner, target)) else {
        unit.halt();
        return true;
    };
    if unit.shape().range_to(&view.shape) <= range * SU_PER_GU {
        unit.halt();
        return true;
    }
    if state.moving {
        match unit.mover.status {
            MoveStatus::Moving => return false,
            // At the end of its path, the target having moved on: after it again.
            MoveStatus::Arrived => {}
            MoveStatus::Failed | MoveStatus::TargetLost | MoveStatus::Idle => {
                unit.halt();
                return true;
            }
        }
    }
    let goal = MoveGoal::Object { id: target, reach: 0.0 };
    unit.mover.go_to(goal, None, world.tick);
    state.moving = true;
    false
}

/// The target of `o`'s current order if it is a targeted unit cast, approaching or brought to its cast: what a cast
/// source with a turn rate aims at (module docs).
pub(crate) fn target(o: &Object) -> Option<ObjectId> {
    match o.orders.as_ref()?.current.as_ref()?.order.kind {
        OrderKind::CastOn { target, .. } => Some(target),
        _ => None,
    }
}

/// Whether `o`'s current order is a targeted unit cast that phase 5a has brought to its cast (module docs): its spell
/// and its target.
pub(crate) fn casting(o: &Object) -> Option<(OnUnitEffect, ObjectId)> {
    let active = o.orders.as_ref()?.current.as_ref()?;
    match (active.order.kind, &active.state) {
        (OrderKind::CastOn { spell, target }, Behaviour::Plain) => Some((spell, target)),
        _ => None,
    }
}
