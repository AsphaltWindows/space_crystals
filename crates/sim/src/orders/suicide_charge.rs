//! The suicide charge as an order (`OrderKind::SuicideCharge`; `crate::suicide_charge`, its module docs the rules):
//! the approach to the target, following it as it moves (`systems/controls/command_behaviors.md > MovingToObject`).
//! The detonation is the step right after phase 5d's (`Sim::step_charges`), which reads [`charging`].

use super::state::{Approach, Behaviour};
use super::steps::{OrderGate, Run, Steps};
use super::travel::walk_to_remembered;
use super::world::{Known, Unit, World};
use super::{Order, OrderKind, kinds};
use crate::ids::ObjectId;
use crate::mover::{MoveGoal, MoveStatus};
use crate::object::Object;
use crate::sim::Reject;
use crate::suicide_charge::CONTACT_SU;

/// The gate (`Sim::check_suicide_charge`): every unit that may charge the target takes it, as an Attack.
impl Steps for kinds::SuicideCharge {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, target: ObjectId) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_suicide_charge(gate.player, units, target)
    }

    fn start(&self, _order: &Order, _target: ObjectId, unit: &mut Unit, _world: &World) -> Behaviour {
        unit.mover.stop();
        Behaviour::Approach(Approach::default())
    }

    fn run(&self, _order: &mut Order, target: ObjectId, state: &mut Behaviour, cx: &mut Run) -> bool {
        let Behaviour::Approach(approach) = state else {
            return true;
        };
        charge(cx.unit, target, approach, cx.world)
    }
}

/// One tick of the charge at `target` (`crate::suicide_charge`, module docs): whether the order is over, the target
/// lost from sight or the approach failed, the unit standing.
fn charge(unit: &mut Unit, target: ObjectId, state: &mut Approach, world: &World) -> bool {
    match world.known(unit.owner, target) {
        Known::Seen(_) => {}
        // A remembered structure: to where its owner last saw it, and on to it once it is seen.
        Known::Remembered { position } => {
            if !std::mem::replace(&mut state.remembered, true) {
                state.moving = false;
            }
            let over = walk_to_remembered(unit, &mut state.moving, position, world);
            if over {
                unit.halt();
            }
            return over;
        }
        Known::Gone => {
            unit.halt();
            return true;
        }
    }
    // A unit that can't move now (disabled, held still) waits, its charge standing.
    if !unit.may_move() {
        return false;
    }
    if std::mem::take(&mut state.remembered) {
        state.moving = false;
    }
    let goal = MoveGoal::Object {
        id: target,
        reach: CONTACT_SU,
    };
    if state.moving && unit.mover.goal == goal {
        match unit.mover.status {
            MoveStatus::Moving => return false,
            // At the end of its path, its target having moved on, or within reach: after it again.
            MoveStatus::Arrived | MoveStatus::Idle => {}
            MoveStatus::Failed | MoveStatus::TargetLost => {
                unit.halt();
                return true;
            }
        }
    }
    unit.mover.go_to(goal, None, world.tick);
    state.moving = true;
    false
}

/// The target of `o`'s current order, if it is a suicide charge (`Sim::step_charges`).
pub(crate) fn charging(o: &Object) -> Option<ObjectId> {
    match o.orders.as_ref()?.current.as_ref()?.order.kind {
        OrderKind::SuicideCharge(target) => Some(target),
        _ => None,
    }
}
