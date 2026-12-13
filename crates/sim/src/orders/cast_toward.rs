//! A targeted direction cast as an order (`OrderKind::CastToward`; `systems/mechanics/energy_and_effects.md > Cast
//! archetypes > Targeted direction cast`, `systems/mechanics/energy_and_effects.md > Cast source (like a turret)`),
//! given by a `Command::Cast` aimed outside its caster's CastArc, or replacing a cast order (`Sim::casts_at_once`,
//! `sim/cast_on.rs`), or Shift-queued (`systems/mechanics/energy_and_effects.md > Queueing`): a unit's area ability,
//! the Prayer-mobile's Suppress toward its point, or its Inspire, cast round it, which turns to nothing.
//!
//! - **The turn** ([`Behaviour::Approach`]): the caster turns until the direction to the point is within its CastArc
//!   (`sim::cast_on::within_cast_arc`), the point setting the direction only: it never goes to it. A unit with a fixed
//!   turn radius, which turns only while driving (`factions/cults/units/prayer_mobile.md > Abilities`, Suppress),
//!   drives round on its turning circle: a leg to the point across that circle from it ([`round_point`]), on the side
//!   of the point, or the other side for a point inside that circle (from near its centre no point of the circle sees
//!   the point within its arc), a leg after another until the point is within its arc. **Placeholder (not in the design:
//!   the circle's side)**. Any other unit turns in place toward the point, standing (`Mover::turn_to`). An ability
//!   cast round its caster (Inspire) has no turn: it starts in the plain state, where its orders before it left it.
//! - **The cast**: once the point is within its arc, or its leg failed, the caster halts and the order stands in the
//!   plain state; the step right after phase 5a (`Sim::step_casts`) ends it and casts, if the caster may cast it now
//!   (`Sim::can_cast`: its energy, judged then) and the point is within its arc (for a direction cast), else drops it
//!   with a `SimEvent::OrderDropped`, the refusal feedback. Its energy is spent at the cast, not at the order. The
//!   caster stands after it, braking to a stop (`Mover::stop`), or goes on with the orders queued behind it from the
//!   next tick.

use glam::Vec2;

use super::state::{Approach, Behaviour};
use super::steps::{OrderGate, Run, Steps};
use super::world::{Unit, World};
use super::{Order, OrderKind, kinds};
use crate::defs::{AbilityArea, AreaAbility};
use crate::ids::ObjectId;
use crate::math;
use crate::mover::{MoveGoal, MoveStatus};
use crate::object::Object;
use crate::sim::Reject;
use crate::sim::cast_on::within_cast_arc;

/// The gate: without Shift, only a `Command::Cast` gives it (module docs), so the order alone is refused; Shift-queued,
/// one caster takes it, the first operational unit whose type casts the ability, but not an illusion, at a finite
/// point, judged at its turn (`systems/mechanics/energy_and_effects.md > Queueing`).
impl Steps for kinds::CastToward {
    fn check(
        &self,
        gate: &OrderGate,
        units: Vec<ObjectId>,
        (ability, at): (AreaAbility, Vec2),
    ) -> Result<Vec<ObjectId>, Reject> {
        if !gate.queue {
            return Err(Reject::LacksAbility);
        }
        let casters = gate.sim.check_caster(units, |s| s.cast() == Some(ability))?;
        if !at.is_finite() {
            return Err(Reject::OffMap);
        }
        // One press, one caster (`systems/mechanics/energy_and_effects.md > Energy pools`): the first operational one,
        // its energy and cooldown judged at its turn.
        let operational = (casters.iter()).find(|&&id| gate.sim.object(id).is_some_and(|o| o.is_operational()));
        match operational {
            Some(&caster) => Ok(vec![caster]),
            None => Err(Reject::UnderConstruction(casters[0])),
        }
    }

    fn start(&self, _order: &Order, (ability, _): (AreaAbility, Vec2), unit: &mut Unit, _world: &World) -> Behaviour {
        if let AbilityArea::Toward { .. } = ability.def().area {
            return Behaviour::Approach(Approach::default());
        }
        unit.mover.stop();
        Behaviour::Plain
    }

    /// The turn, then the plain state, in which the step after phase 5a casts it (module docs).
    fn run(&self, _order: &mut Order, (_, at): (AreaAbility, Vec2), state: &mut Behaviour, cx: &mut Run) -> bool {
        match state {
            Behaviour::Approach(turn) => {
                if turned(cx.unit, at, turn, cx.world) {
                    *state = Behaviour::Plain;
                }
                false
            }
            Behaviour::Plain => false,
            _ => true,
        }
    }
}

/// One tick of the turn toward `at` (module docs): whether it is over, the caster halted.
fn turned(unit: &mut Unit, at: Vec2, state: &mut Approach, world: &World) -> bool {
    if within_cast_arc(unit.kind, unit.pos, unit.facing, at) {
        unit.halt();
        return true;
    }
    let Some(radius) = unit.unit_def().and_then(super::aim::turn_radius) else {
        unit.halt();
        unit.mover.turn_to = Some(at);
        return false;
    };
    if state.moving {
        match unit.mover.status {
            MoveStatus::Moving => return false,
            // Round its circle and still not facing it: round again.
            MoveStatus::Arrived => {}
            MoveStatus::Failed | MoveStatus::TargetLost | MoveStatus::Idle => {
                unit.halt();
                return true;
            }
        }
    }
    let goal = world.map.clamp_point(round_point(unit.pos, unit.facing, radius, at));
    unit.mover.go_to(MoveGoal::Point(goal), None, world.tick);
    state.moving = true;
    false
}

/// The point across the turning circle of `radius` from a unit at `pos` facing `facing`, on the side it turns to so as
/// to bring `at` within its arc (module docs): the side of `at`, unless `at` lies inside that side's circle.
pub(crate) fn round_point(pos: Vec2, facing: f32, radius: f32, at: Vec2) -> Vec2 {
    let side = math::facing_vector(facing).perp();
    let mut toward = if side.dot(at - pos) >= 0.0 { side } else { -side };
    if at.distance_squared(pos + toward * radius) < radius * radius {
        toward = -toward;
    }
    pos + toward * (2.0 * radius)
}

/// Whether `o`'s current order is a targeted direction cast that phase 5a has brought to its cast (module docs): its
/// ability and its point.
pub(crate) fn casting(o: &Object) -> Option<(AreaAbility, Vec2)> {
    let active = o.orders.as_ref()?.current.as_ref()?;
    match (active.order.kind, &active.state) {
        (OrderKind::CastToward { ability, at }, Behaviour::Plain) => Some((ability, at)),
        _ => None,
    }
}
