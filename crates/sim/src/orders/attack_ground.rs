//! Attack Ground (`systems/controls/commands.md > AttackGround`, `systems/controls/command_behaviors.md >
//! AttackingLocation`): a unit attacks a location as it attacks an object, with the location for its target. Phase 5e
//! aims at the location and fires (`combat::phases`).
//!
//! - **Engaged** (`AttackState::location`): from the order's start (`orders::run::start`) for as long as it runs, but
//!   while the unit backs off from it.
//! - **In range** (`combat::reaches_point`), and for a unit with a turret within its arc (`combat::turret::in_arc`):
//!   the unit stops, and phase 5e aims and fires. Its turret's LockedTarget stays as it was: the turret aims at the
//!   location while the order runs (`combat::turret::step`). A unit that can't turn in place stops only where the
//!   location will be in its arc at rest (`engage::rests_in_arc`).
//! - **Approach to a firing position** (`systems/controls/command_behaviors.md > AttackingLocation > Algorithm`): a
//!   unit that plans its way to one (`approach::plans`: a turret whose arc is less than a full turn, a Glider apart),
//!   unable to fire on the location from where it stands, near it, goes the way it plans there as an Attack's unit
//!   does (`engage::close_in`), the location a target standing still (`approach::Target`: `Shape::point`, no motion),
//!   with no leash: turning where it stands to its plan's heading, driving to the tile it fires from, or chasing the
//!   location, its move to the point itself as out of range ([`follow`]). Farther out, or with no way within the
//!   planner's bound, as below.
//! - **Out of range**: MovingToLocation, to the point itself, once the attack sequence lets the unit move
//!   (`combat::may_move`). A walk that ends out of range gives up, and the order completes
//!   (`systems/controls/command_behaviors.md > Failure`).
//! - **Can't aim from where it stands** (`systems/controls/command_behaviors.md > AttackingLocation > Algorithm`): as
//!   for an explicit Attack (`engage::close_in`), the unit moves to a spot from which it can (`aim::spot`, the location
//!   its mark, `aim::Mark::point`, with no leash; `AttackGround::repositioning`), and fires from there. On its way it
//!   goes on though its way pass inside MinRange, since the spot lies beyond it. A move to its spot that fails gives
//!   the order up.
//! - **Inside its MinRange** (`systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`): code
//!   in `engage::too_close`. The unit lets go of the location while it backs off, and one that can't move, or whose
//!   back-off ended with the location still inside, gives the order up with the `Target too close` feedback
//!   (`AttackGround::too_close`, then `Sim::step_too_close`'s `SimEvent::LocationTooClose`).
//! - **It never completes by itself**: queued orders after it never start on their own. It ends by the Failure rules,
//!   or once the unit can't attack the location any more: no attack in hand (a Riot Shield up), or a weapon that can't
//!   target the ground, whose location phase 5e lets go of. A projectile already launched lands whatever becomes of
//!   the order (`combat::projectiles`). A Specter's Attack Ground follows its ammo rules
//!   (`factions/syndicate/units/specter.md`).
//! - The point is the one clicked, with no snapping and no group destinations.
//! - **A Glider strafes it** (`systems/controls/command_behaviors.md > AttackingLocation`, GliderMovement exception):
//!   its move is a strafing run at the point (`Mover::strafe`, `movement::glider`), and phase 5e fires while the point
//!   is within Range and its turret's arc.

use glam::Vec2;

use super::aim::{self, Leash, Mark};
use super::approach::{self, Target, Way};
use super::engage::{TooNear, drive, rests_in_arc, too_close};
use super::state::{AttackGround, Behaviour};
use super::steps::{OrderGate, Run, Steps};
use super::world::{Unit, World};
use super::{Order, kinds};
use crate::combat::{max_range, reaches_point};
use crate::defs::AttackAttrs;
use crate::elevation::Elevation;
use crate::ids::ObjectId;
use crate::mover::{MoveGoal, MoveStatus};
use crate::shape::Shape;
use crate::sim::Reject;

/// One tick of an Attack Ground at `at` (module docs). Returns whether the behaviour is complete.
pub(super) fn run(unit: &mut Unit, at: Vec2, state: &mut AttackGround, world: &World) -> bool {
    // The attack let go of a location its weapon can't target (`combat::phases`): the unit can't carry the order out.
    // One backing off let go of it itself.
    let engaged = unit.attack.as_deref().is_some_and(|attack| attack.location == Some(at));
    // An aircraft out of ammo that rearms in its network holds the order: it flies home to rearm first, by the
    // step right after phase 5a (`Sim::step_unarmed`; `factions/syndicate/units/specter.md > Attack`).
    let rearms = matches!(
        crate::aircraft::def_of(unit.kind).map(|def| def.rearm),
        Some(crate::defs::Rearm::Network { .. })
    );
    if rearms && unit.aircraft.as_deref().is_some_and(|state| state.ammo == 0) {
        return false;
    }
    if !engaged && state.backing_off.is_none() {
        return true;
    }
    let Some(attrs) = unit.weapons().ground() else {
        unit.engage(None);
        return true;
    };
    let shape = unit.shape();
    let ground = Elevation::ground(world.map, at);
    if unit.glides() {
        let goal = MoveGoal::Point(at);
        if !state.moving || unit.mover.goal != goal || unit.mover.strafe.is_none() {
            unit.mover.go_to(goal, None, world.tick);
            unit.mover.strafe(max_range(attrs, world.elevation(unit), ground));
            state.moving = true;
        }
        return false;
    }
    let from = TooNear {
        target: None,
        pos: at,
        distance: shape.centre().distance(at),
        elevation: ground,
    };
    // A unit on its way to a spot to aim from goes on there though its way pass inside MinRange: the spot
    // lies beyond it (`orders::aim`).
    if state.repositioning.is_none()
        && let Some(complete) = too_close(unit, attrs, state.back_off(), from, world)
    {
        return complete;
    }
    let in_range = reaches_point(attrs, &shape, world.elevation(unit), at, ground);
    let location = Shape::point(at);
    if state.repositioning.is_some() {
        match unit.mover.status {
            // On its way it stops as soon as it can fire.
            MoveStatus::Moving if !(in_range && unit.in_arc(&location) && rests_in_arc(unit, &location)) => {
                return false;
            }
            MoveStatus::Moving | MoveStatus::Arrived => state.repositioning = None,
            // The move to its spot failed (`systems/controls/command_behaviors.md > Failure`): as near as it gets.
            MoveStatus::Failed | MoveStatus::TargetLost | MoveStatus::Idle => {
                state.repositioning = None;
                unit.engage(None);
                return true;
            }
        }
    }
    if in_range && unit.in_arc(&location) && rests_in_arc(unit, &location) {
        unit.halt();
        state.moving = false;
        return false;
    }
    // The Approach to a firing position: a unit with a narrow turret, near the location, goes the way it plans.
    let aim = Target {
        id: None,
        shape: location,
        elevation: ground,
        motion: Vec2::ZERO,
    };
    if unit.may_move()
        && let Some(way) = approach::way(unit, attrs, &aim, Leash::Free, world)
    {
        return follow(unit, state, &way, attrs, at, ground, world);
    }
    if state.moving {
        if unit.mover.status == MoveStatus::Moving {
            return false;
        }
        state.moving = false;
        // As near as it gets, in range, out of its arc: it repositions.
        if in_range
            && unit.may_move()
            && let Some(spot) = spot(unit, attrs, at, ground, world)
        {
            return set_off(unit, state, spot, world);
        }
        // The walk ended out of range: the unit is as near as it gets.
        unit.engage(None);
        return true;
    }
    if unit.may_move() {
        // A location it can't come round onto from here.
        if in_range
            && aim::stuck(unit, attrs, &location, world)
            && let Some(spot) = spot(unit, attrs, at, ground, world)
        {
            return set_off(unit, state, spot, world);
        }
        unit.mover.go_to(MoveGoal::Point(at), None, world.tick);
        state.moving = true;
    }
    false
}

/// The unit, unable to fire on the location `at` (its ground at `ground`) from where it stands, follows `way`, its plan
/// to a firing position (`approach::way`), planned afresh each tick, as an Attack's unit follows its own
/// (`engage::follow`). Turning where it stands, it stops and asks phase 5d to turn its hull in place to its plan's
/// heading (`Unit::turn_hull`), unless the tiles cut that turn (`aim::stuck`): it then moves to a spot from which it
/// can aim ([`spot`]). Driving, it moves to the tile's centre the plan names (`engage::drive`). Chasing, it moves to
/// the location itself, as without a plan. Its turret locks no unit: it aims at the location while the order runs.
/// Returns whether the behaviour is complete: never.
fn follow(
    unit: &mut Unit,
    state: &mut AttackGround,
    way: &Way,
    attrs: &AttackAttrs,
    at: Vec2,
    ground: Elevation,
    world: &World,
) -> bool {
    // The move to the location, its goal set only when it changes, so that its path isn't recomputed each tick.
    if way.plan.chase {
        let goal = MoveGoal::Point(at);
        if unit.mover.goal != goal || unit.mover.status != MoveStatus::Moving {
            unit.mover.go_to(goal, None, world.tick);
        }
        state.moving = true;
        return false;
    }
    let Some(to) = way.plan.to else {
        let location = Shape::point(at);
        // A wheeled unit at speed would coast out of its arc if it stopped (`engage::rests_in_arc`): it drives on.
        if !rests_in_arc(unit, &location) {
            return false;
        }
        if aim::stuck(unit, attrs, &location, world)
            && let Some(spot) = spot(unit, attrs, at, ground, world)
        {
            return set_off(unit, state, spot, world);
        }
        unit.halt();
        unit.turn_hull(way.plan.heading, at);
        state.moving = false;
        return false;
    };
    drive(unit, way, to, world);
    state.moving = false;
    false
}

/// The spot `unit` repositions to so as to bring its weapon, `attrs`, to bear on the location `at`, its ground at
/// `ground` (`aim::spot`: an order's own mark has no leash).
fn spot(unit: &Unit, attrs: &AttackAttrs, at: Vec2, ground: Elevation, world: &World) -> Option<Vec2> {
    aim::spot(unit, attrs, Mark::point(at, ground), Leash::Free, world)
}

/// The unit sets off for `spot` (`aim::go`), its move to it now the behaviour's ([`AttackGround::repositioning`]).
fn set_off(unit: &mut Unit, state: &mut AttackGround, spot: Vec2, world: &World) -> bool {
    aim::go(unit, spot, world);
    state.repositioning = Some(spot);
    state.moving = false;
    false
}

/// `systems/controls/command_behaviors.md > AttackingLocation`: from a standstill, as an Attack, the walk into range and
/// the shots, until another order. Its start engages the point (`run::start`).
impl Steps for kinds::AttackGround {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, _at: Vec2) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_attack_ground(units, gate.queue)
    }

    fn start(&self, _order: &Order, _at: Vec2, unit: &mut Unit, _world: &World) -> Behaviour {
        unit.mover.stop();
        Behaviour::AttackGround(AttackGround::default())
    }

    fn run(&self, _order: &mut Order, at: Vec2, state: &mut Behaviour, cx: &mut Run) -> bool {
        let Behaviour::AttackGround(state) = state else {
            return true;
        };
        run(cx.unit, at, state, cx.world)
    }
}

#[cfg(test)]
mod tests;
