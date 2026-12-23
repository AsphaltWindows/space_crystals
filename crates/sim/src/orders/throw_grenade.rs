//! A grenade's throw as an order (`OrderKind::ThrowGrenade`; `factions/syndicate/units/guard.md > Sonic Grenade
//! (ability)`, `factions/syndicate/units/grenadier.md > EMP Grenade (ability)`,
//! `systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted area cast`), given to every caster with a
//! grenade by a `Command::Cast` of it, or Shift-queued (`systems/mechanics/energy_and_effects.md >
//! Queueing`): `crate::grenades`.
//!
//! - **The approach** ([`Behaviour::Approach`]): a thrower out of range walks toward the point until it is within its
//!   ground weapon's Range, measured from its edge with the ElevationModifier, as Attack Ground's
//!   (`combat::reaches_point`). A thrower in range doesn't move.
//! - **The throw**: once in range, or its move failed, the order stands in the plain state, and the step right after
//!   phase 5a (`Sim::step_throws`, `sim/throws.rs`) ends it and throws, if the thrower still carries its grenade and
//!   the point is within range, else drops it with a `SimEvent::OrderDropped`. Its queued orders go on from the next
//!   tick.

use glam::Vec2;

use super::state::{Approach, Behaviour};
use super::steps::{OrderGate, Run, Steps};
use super::world::{Unit, World};
use super::{Order, OrderKind, kinds};
use crate::combat::reaches_point;
use crate::elevation::Elevation;
use crate::ids::ObjectId;
use crate::mover::{MoveGoal, MoveStatus};
use crate::object::Object;
use crate::sim::Reject;

/// The gate: every unit that may throw one now takes it (`Sim::check_throw`), Shift or not.
impl Steps for kinds::ThrowGrenade {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, at: Vec2) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_throw(gate.player, &units, None, at)
    }

    fn start(&self, _order: &Order, _: Vec2, unit: &mut Unit, _world: &World) -> Behaviour {
        unit.mover.stop();
        Behaviour::Approach(Approach::default())
    }

    /// The approach, then the plain state, in which the step after phase 5a throws it (module docs).
    fn run(&self, _order: &mut Order, at: Vec2, state: &mut Behaviour, cx: &mut Run) -> bool {
        match state {
            Behaviour::Approach(approach) => {
                if approach_done(cx.unit, at, approach, cx.world) {
                    *state = Behaviour::Plain;
                }
                false
            }
            Behaviour::Plain => false,
            _ => true,
        }
    }
}

/// Whether `unit` reaches `at` with its ground weapon (module docs).
fn in_range(unit: &Unit, at: Vec2, world: &World) -> bool {
    let Some(attrs) = unit.weapons().ground() else {
        return false;
    };
    reaches_point(
        attrs,
        &unit.shape(),
        world.elevation(unit),
        at,
        Elevation::ground(world.map, at),
    )
}

/// One tick of the approach to `at` (module docs): whether it is over, the thrower standing.
fn approach_done(unit: &mut Unit, at: Vec2, state: &mut Approach, world: &World) -> bool {
    if in_range(unit, at, world) {
        unit.halt();
        return true;
    }
    if state.moving {
        match unit.mover.status {
            MoveStatus::Moving => return false,
            MoveStatus::Arrived | MoveStatus::Failed | MoveStatus::TargetLost | MoveStatus::Idle => {
                unit.halt();
                return true;
            }
        }
    }
    unit.mover
        .go_to(MoveGoal::Point(world.map.clamp_point(at)), None, world.tick);
    state.moving = true;
    false
}

/// Whether `o`'s current order is a throw that phase 5a has brought to its throw (module docs): its point.
pub(crate) fn throwing(o: &Object) -> Option<Vec2> {
    let active = o.orders.as_ref()?.current.as_ref()?;
    match (active.order.kind, &active.state) {
        (OrderKind::ThrowGrenade { at }, Behaviour::Plain) => Some(at),
        _ => None,
    }
}
