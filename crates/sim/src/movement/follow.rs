//! One unit's tick along its path — `docs/movement.md > 6.2`, `> 6.3`: the steering waypoint, the turn, the step by the
//! shared rules (`super::collide`), arrival (on its goal, or for a vehicle whose Silhouette turns, beside it against a
//! wall), and the stuck clock (`super::stuck`). Shared by every movement model; the
//! model decides how fast the unit approaches and what becomes of the step: a unit that stops within the tick takes it
//! as it is, a DragMovement unit thrusts towards it (`super::drag`), a FixedTurnRadiusMovement unit turns to head
//! along it and drives (`super::wheeled`), and a SpeedTurnRadiusMovement unit does so by the tread law, at the speed
//! its corner choice gives each turn (`super::tracked`).

use glam::Vec2;

use super::collide::{Moved, World, turned_90};
use super::drag::Terms;
use super::model::Model;
use super::{Chased, creep, stand, stride, stuck, turn_rate, turns, wait, yielding};
use crate::defs::MovementAttrs;
use crate::ids::ObjectId;
use crate::math;
use crate::mover::{Locomotion, MoveGoal, MoveStatus, Mover, Orientation, PathState, Side};
use crate::shape::Shape;
use crate::units::{SU_PER_GU, Tick};

/// How near its goal a unit that no step lands on has arrived, in su: rounding only. Placeholder (not in the design:
/// arrivals land on the goal; this is float noise).
const ARRIVED_WITHIN: f32 = 0.001;

/// How near its goal a vehicle whose Silhouette turns, its step sliding along tiles, has arrived, in su. Placeholder
/// (not in the design: a path ends where the unit's Silhouette, unturned, fits; turned a few degrees off square
/// against a wall, it stays short by a fraction of a su).
const BESIDE_GOAL_WITHIN: f32 = 1.0;

/// One unit's tick (`docs/movement.md > 6.2`, `> 6.3`) on open ground: [`step_unit_on`] off Rugged terrain, braking
/// with its thrust.
/// Returns whether its move failed this tick. For the unit tests of one unit's tick.
#[cfg(test)]
#[expect(
    clippy::too_many_arguments,
    reason = "the unit's state, split into the borrows the step holds"
)]
pub(super) fn step_unit(
    pos: &mut Vec2,
    facing: &mut f32,
    turned: &mut f32,
    mover: &mut Mover,
    movement: &MovementAttrs,
    world: &mut World,
    touched: &mut Vec<usize>,
    requests: &mut Vec<yielding::Request>,
    chased: Option<&Chased>,
    engaged: &[Option<ObjectId>],
    tick: Tick,
) -> bool {
    step_unit_on(
        pos,
        facing,
        turned,
        mover,
        movement,
        Terms::default(),
        world,
        touched,
        requests,
        chased,
        engaged,
        tick,
    )
}

/// One unit's tick (`docs/movement.md > 6.2`, `> 6.3`). Returns whether its move failed this tick. `terms` are what
/// only a DragMovement unit's model asks (`super::drag::Terms`): whether the tile under its centre is Rugged terrain
/// (`systems/units.md > HoverVehicle > RuggedTerrain`), and whether its base brakes by drag alone.
///
/// A unit with momentum that didn't steer in this tick (no goal, no path yet, its move ended before it stepped)
/// brakes off the momentum it still has ([`Model::coast`]); every other unit then stands.
#[expect(
    clippy::too_many_arguments,
    reason = "the unit's state, split into the borrows the step holds"
)]
pub(super) fn step_unit_on(
    pos: &mut Vec2,
    facing: &mut f32,
    turned: &mut f32,
    mover: &mut Mover,
    movement: &MovementAttrs,
    terms: Terms,
    world: &mut World,
    touched: &mut Vec<usize>,
    requests: &mut Vec<yielding::Request>,
    chased: Option<&Chased>,
    engaged: &[Option<ObjectId>],
    tick: Tick,
) -> bool {
    let model = Model::of(movement, mover, terms);
    // Braking for this tick (`Terms::brakes`): the speed a tick's braking leaves it, which its step along its way
    // keeps within.
    let brake_to = (model.filter(|_| terms.brakes)).map(|model| model.braked(mover.momentum, *facing).length());
    let mut steered = false;
    let failed = follow(
        pos,
        facing,
        turned,
        mover,
        movement,
        model.as_ref(),
        brake_to,
        &mut steered,
        world,
        touched,
        requests,
        chased,
        engaged,
        terms.pressed,
        tick,
    );
    if let Some(model) = model.filter(|_| !steered) {
        model.coast(pos, *facing, mover, world, touched);
    }
    failed
}

/// Whether a unit of shape `shape` heading for `goal` is still short of `chased`, its object: farther from it, edge to
/// edge, than the goal's reach.
fn short_of(goal: MoveGoal, shape: &Shape, chased: &Chased) -> bool {
    matches!(goal, MoveGoal::Object { reach, .. } if shape.gap(&chased.shape) > reach)
}

/// [`step_unit_on`] for a unit of movement model `model` (`None`: one that stops within the tick). `steered` is
/// set once the model has integrated the unit's velocity for this tick. `brake_to`, for a unit its behaviour brakes in
/// this tick (`Terms::brakes`), is the speed a tick's braking leaves it: its step is at most that long, its steering
/// the same.
///
/// - Without a goal, or while waiting for its path, the unit stands still (`> 5.5`). Only its own sidestep moves
///   an idle unit (`yielding`); nothing pushes it.
/// - **Steering target**: the path's waypoint `Mover::next`. A waypoint within one step is passed without being
///   touched; the staggered check in phase 5c moves on to the farthest waypoint in sight. A unit pressed against what
///   blocks it (`Mover::pressed`, its last move's) passes a waypoint on its way that its Silhouette covers.
/// - **Facing** (`systems/combat.md > LocomotionOrientationConstraints[TurnRateMovement]`): the unit turns towards the
///   steering target, at most TurnRate per tick, and moves only once it faces it. The facing follows the path, not a
///   sidestep. The angle turned goes to `turned`: the aim in phase 5e has only the rest of the tick's TurnRate
///   ([`super::Turns`]). A StrideMovement unit (`systems/units.md > StrideMovement > Rules`, Turning only between
///   strides) never turns in the middle of a stride: each step goes along the facing the stride set off with, round
///   nothing ([`World::straight_on`]), to the cycle's end or a stop: the stop chosen as it set off (the end of a
///   contact step aside, its goal, or a corner if stopping on it is quicker, [`stride::corner`]), or a step cut to
///   nothing. At a joint, standing or between two strides, it turns towards the step the steering rules give it (the
///   lane a whole stride ahead, the contact step's end), standing until that is within one tick's turn; in the tick
///   it is, it turns onto it and takes the stride's first step. A DragMovement unit (`systems/combat.md >
///   LocomotionOrientationConstraints[DragMovement]`) turns as it moves and never stands to turn. A Silhouette that
///   turns with the facing turns only as far as it stays free (`World::turn`), and then moves in its turned shape; a
///   turn cut short is a blocked move, and the unit creeps on ([`creep_on`]). A FixedTurnRadiusMovement unit turns by
///   its speed as it drives (`super::wheeled`), and steers straight on while its waypoint lies inside its turning
///   circle: the forward loop. A SpeedTurnRadiusMovement unit turns by the tread law as it drives (`super::tracked`),
///   slowing for each turn to the speed of its corner choice, and for the turn at its steering waypoint in time
///   (`Tracked::ahead`). A unit that spins in place stands to turn, as a TurnRate unit does, and the stuck rules see it
///   as they see a blocked unit.
/// - **Arrival**: when the goal is within one step and the way is free, the unit stands exactly on it and stops
///   with `status = Arrived`. The arrival radius is one tick of travel, so it never overshoots. A DragMovement
///   unit's step is its approach speed ([`Drag::approach`]), which brings it onto the goal at a speed it stops
///   from within the tick. A leg driven through its end ([`Mover::through`]) isn't braked for it: the unit drives on
///   at speed, past it, and once past it (beyond the line through it square to its last leg) it has `Arrived` and
///   coasts to rest, as on the end of a way its behaviour handed it.
/// - **An object goal** (`chased`; `systems/controls/command_behaviors.md > MovingToObject`): the unit has `Arrived` as
///   soon as the gap between its shape and the object's is within the goal's `reach`. Its path leads to where the
///   object was when it was planned (phase 5c keeps it up to date, `paths::chase_check`): at its end the unit has
///   `Arrived` too if the object is still there, and plans again if the object has moved on. An object that is gone
///   ends the move `TargetLost`.
/// - **A contact step under way** comes before everything below: the unit takes its next part ([`World::step_aside`])
///   and nothing else.
/// - Otherwise it moves `step = MaxSpeed × speed_factor` towards the target: a step towards a lane clear of the
///   units it has to pass, if there are some ahead ([`World::lane_step`]), else by the rules of
///   [`World::resolve`]. It asks the idle units of its owner in its way to step aside ([`yielding::ask`], and
///   [`yielding::ask_ahead`] for a group it walks through), then its progress is measured ([`stuck`]). For a
///   DragMovement unit that step is what it thrusts towards (`Drag::drive`); for a FixedTurnRadiusMovement unit,
///   what it heads along (`Wheeled::drive`), and a unit its own move meets is asked to step aside as well.
#[expect(
    clippy::too_many_arguments,
    reason = "the unit's state, split into the borrows the step holds"
)]
fn follow(
    pos: &mut Vec2,
    facing: &mut f32,
    turned: &mut f32,
    mover: &mut Mover,
    movement: &MovementAttrs,
    model: Option<&Model>,
    brake_to: Option<f32>,
    steered: &mut bool,
    world: &mut World,
    touched: &mut Vec<usize>,
    requests: &mut Vec<yielding::Request>,
    chased: Option<&Chased>,
    engaged: &[Option<ObjectId>],
    pressed: bool,
    tick: Tick,
) -> bool {
    if let MoveGoal::Object { reach, .. } = mover.goal {
        let Some(chased) = chased else {
            mover.finish(MoveStatus::TargetLost);
            return false;
        };
        if world.body().shape_at(*pos).gap(&chased.shape) <= reach {
            mover.finish(MoveStatus::Arrived);
            return false;
        }
    }
    if mover.goal == MoveGoal::None || mover.path_state != PathState::Ready {
        wait(mover, tick);
        return false;
    }
    world.counters.steered += 1;
    // A vehicle whose Silhouette turns scrapes along walls pressed against them (below).
    let scrapes = matches!(model, Some(Model::Wheeled(_) | Model::Tracked(_)));
    // Its creep round what it is pressed against: the step, and the turn a tick, its plan expects of it on a creeping
    // turn (`super::creep`).
    let creep = model.and_then(|model| creep::pace(model, creep::reach(world)));
    // A StrideMovement unit's step is its stride's for this tick; the step it makes moves it on in its cycle, whatever
    // of the step it gets to take: the rhythm runs on (`super::stride`). A unit that only turns doesn't move it on.
    let walker = matches!(movement, MovementAttrs::Stride { .. });
    let mut step = stride::upcoming(movement, mover);
    // Past the waypoints along the arc of its turn at a corner, or past a corner whose arc was blocked: the turn is
    // made (`super::turns`).
    let turn_end = mover.turn_end;
    let turn_passed = turn_end != 0 && turn_end <= mover.next;
    if turn_end <= mover.next {
        mover.end_turn();
    }
    // Where a leg handed it begins, a new path's, a detour's or a rejoin's, a vehicle turns from the way it faces onto
    // it on waypoints along the arc it drives (`super::turns`); so too where its steering cut its leg short, from where
    // it stands, a turn counted apart (`turns::handed`). Not where the cut skipped the last waypoint of a turn under
    // way and no farther: that turn turns it onto the leg already, and one begun again here would end where the one
    // cut short did, its waypoint skipped in turn, over and over.
    if *pos == mover.leg_start {
        // At rest, with no turn under way, a wheeled unit passes the waypoints inside its turning circle (below) before
        // its turn is planned: its plan turns it onto the leg it drives.
        if let Some(Model::Wheeled(wheeled)) = model
            && mover.momentum == Vec2::ZERO
            && mover.turn_end == 0
            && !mover.way
        {
            while usize::from(mover.next) + 1 < mover.path.len()
                && wheeled.inside(*facing, mover.path[usize::from(mover.next)] - *pos, 0.0)
            {
                mover.next += 1;
            }
        }
        let handed = turns::handed(mover, turn_passed);
        if handed || !turn_passed || mover.next != turn_end {
            turns::first(*pos, *facing, mover, model, movement, world, handed);
        }
    }
    // On the creeping turn of its plan it passes the creep's waypoints, and where the creep ends the rest of its turn
    // is planned from where it stands (`super::creep`).
    let creeping = mover.next < mover.creep_end
        && creep.is_some_and(|(creep, _)| creep::follow(*pos, *facing, mover, model, world, creep));
    if creeping {
        // It steers for the waypoint its turn ends heading for, as its plan's creep did (below).
    } else if mover.way {
        // A way its behaviour handed it, planned for the turns the unit makes (`Mover::way`): it passes each waypoint
        // in turn ([`passed`]), none skipped for its turning circle, and each one passed is progress (`stuck`). A
        // vehicle begins its turn at a corner where it passes it, on waypoints along its arc in place of the corner's
        // (`super::turns`), which it passes in turn as well; with that arc blocked, the corner passes as it is.
        let once = turns::Due {
            first: true,
            last: true,
        };
        while usize::from(mover.next) + 1 < mover.path.len()
            && passed(*pos, &mover.path, usize::from(mover.next), |turn| turn_in(model, turn))
        {
            if turns::begin(*pos, *facing, mover, model, movement, world, once) != turns::Tried::Given {
                mover.next += 1;
                mover.leg_start = *pos;
            }
            mover.last_progress = tick;
        }
    } else {
        // A vehicle begins its turn at the corner it heads for where its steering would, on waypoints along the arc it
        // drives in place of the corner's, or later along the leg while that arc is blocked (`super::turns`).
        if let Some(due) = turns::due(model, *pos, mover, step) {
            turns::begin(*pos, *facing, mover, model, movement, world, due);
        }
        let last_index = mover.path.len().saturating_sub(1);
        // It passes a waypoint within its step; one along the arc of a turn within two: heading straight for it from
        // nearer, it would turn by less than its tick's turn and fall behind the arc, onto a wider circle. On a turn
        // begun from a stop backing up, its step there is the speed it gathers (`Mover::turn_speed`). A stop of a
        // manoeuvre within `Movement::tracked_miss_su`: it spins there, where its plan has it spin (`Mover::STOP`).
        let arc_step = if mover.turn_speed > 0.0 { mover.turn_speed } else { step };
        while usize::from(mover.next) < last_index
            && pos.distance(mover.path[usize::from(mover.next)])
                <= if mover.next < mover.turn_end {
                    2.0 * arc_step
                } else if mover.stops_at(usize::from(mover.next)) {
                    crate::ruleset::rules().tuning.movement.tracked_miss_su
                } else {
                    step
                }
        {
            mover.next += 1;
            mover.leg_start = *pos;
        }
        // A unit pressed against what blocks it passes a waypoint on its way, not its goal, that its Silhouette covers:
        // its body is there. A long unit's centre may never get there: the waypoint lies where its Silhouette fits only
        // turned another way (a path's line of sight takes the Silhouette unturned, `nav::los`). Not a waypoint of a
        // way back to its route short of the rejoin point (`Mover::rejoin_ahead`), its turn's aside: planned
        // from where it stands, by its width, the way leads its centre out of what it is pressed against
        // (`paths::checks::WayBack`). Its next leg begins where it stands, as at any waypoint passed
        // (`docs/movement.md > 5.6`, Deviation from the leg): measured from where the leg it passed began, a unit
        // that drove off that leg to get there would be off the new one too, by a leg it never drove, and rejoin.
        if pressed {
            let body = world.body().shape_at(*pos);
            let (turn_end, back) = (usize::from(mover.turn_end), mover.rejoin_ahead());
            while usize::from(mover.next) < last_index
                && !back.is_some_and(|at| (turn_end..at).contains(&usize::from(mover.next)))
                && body.covers(mover.path[usize::from(mover.next)])
            {
                mover.next += 1;
                mover.leg_start = *pos;
            }
        }
        // A wheeled unit passes a waypoint on its way, not its goal, that lies inside its turning circle: no turn
        // reaches it from where the unit is, and its path goes on from there (`Wheeled::inside`). Only its goal is
        // reached by a forward loop.
        if let Some(Model::Wheeled(wheeled)) = model {
            while usize::from(mover.next) < last_index
                && wheeled.inside(*facing, mover.path[usize::from(mover.next)] - *pos, turn_margin(mover))
            {
                mover.next += 1;
                mover.leg_start = *pos;
            }
        }
    }
    let last_index = mover.path.len().saturating_sub(1);
    // Past its end, beyond the line through it square to its last leg, as a wheeled unit that turned short of the end
    // of a way its behaviour handed it passes it (no forward loop, below), and as a unit driving through its end
    // passes it ([`Mover::through`]): the way is driven, and the unit coasts to rest.
    if (mover.way || mover.through)
        && let [.., before, end] = mover.path[..]
        && usize::from(mover.next) == last_index
        && (*pos - end).dot(end - before) > 0.0
    {
        mover.finish(MoveStatus::Arrived);
        return false;
    }
    // Past the last waypoint of a detour round standing units: the rest is the path as it was planned.
    if mover.detour_end <= mover.next {
        mover.detour_end = 0;
    }
    let steering = if creeping { mover.turn_end } else { mover.next };
    let Some(&target) = mover.path.get(usize::from(steering)) else {
        // An empty path: the unit is where it ends.
        mover.finish(MoveStatus::Arrived);
        return false;
    };
    let to = target - *pos;
    let dist = to.length();
    // `systems/units.md > StrideMovement > Rules` (Turning only between strides): in the middle of a stride a walker's
    // step goes along its facing, trimmed to the stride's stop, and to its goal within the step. On its stop or past
    // it, the stride stops, which takes no time: the walker stands at a joint, and may turn and set off in this tick.
    let mut stride_end = None;
    if walker && mover.stride != 0.0 {
        let ahead = math::facing_vector(*facing);
        let mut end = mover
            .stride_stop
            .and_then(|stop| stride::trimmed(*pos, ahead, step, stop));
        if usize::from(mover.next) == last_index
            && dist <= step
            && let Some(at) = stride::trimmed(*pos, ahead, step, target)
            && end.is_none_or(|end| pos.distance(at) < pos.distance(end))
        {
            end = Some(at);
        }
        if end.is_some_and(|end| end.distance(*pos) <= 1e-3) {
            mover.end_stride();
            step = stride::upcoming(movement, mover);
        } else {
            stride_end = end;
        }
    }
    let mid_stride = walker && mover.stride != 0.0;
    // How far the unit would go this tick: a whole step, or the speed a unit with momentum still stops from at
    // the end of its path, unless it drives through its end ([`Mover::through`]): then it doesn't land on it either.
    let reach = match model {
        Some(model) if !mover.through => model.approach(stuck::remaining(*pos, &mover.path, usize::from(mover.next))),
        _ => step,
    };
    // Braking for this tick, it steers as ever, at no more than the speed braking leaves it
    // (`systems/controls/command_behaviors.md > AttackingObject`, Pursuit braking).
    let reach = brake_to.map_or(reach, |speed| reach.min(speed));
    // On a creeping turn, no faster than the creep its plan expects of it, as its plan's creep went (`super::creep`).
    let reach = creep.filter(|_| creeping).map_or(reach, |(creep, _)| reach.min(creep));
    // Its goal, which this tick's step reaches.
    let at_goal = !mover.through && usize::from(mover.next) == last_index && dist <= reach;
    // The forward loop: a wheeled unit steers straight on while its waypoint lies inside its turning circle. Not on a
    // way its behaviour handed it (`Mover::way`): it turns at full lock for a waypoint on the way, its end too, which
    // lies on the circle the way was planned for or just inside, and passes it close by ([`passed`]); a loop to its
    // end would carry it off and back for the heading that turn gives it. Nor for its goal within this tick's step: it
    // arrives, as it would anywhere else; the loop is for a goal farther off (`systems/units.md > Ground Collision`).
    // Nor on a creeping turn, whose plan turns it towards the waypoint its turn ends heading for.
    let loops = !mover.way && !at_goal && !creeping;
    let aim = to;
    let (to, looping) = match model {
        Some(Model::Wheeled(wheeled)) if dist > 0.0 && loops => wheeled.steer(*facing, to, turn_margin(mover)),
        _ => (to, false),
    };
    let mut turning = false;
    // The locomotion a model drove by, where it isn't Moving.
    let mut locomotion = None;
    // A unit with momentum turns towards the step it takes, once the rules have given it (`Drag::drive`). A walker
    // turns at a joint only, towards the step the rules give it (below).
    if dist > 0.0 && model.is_none() && !walker {
        let wanted = math::wrap_angle(math::vector_angle(to));
        // Phase 5d turns a unit first in the tick: the whole budget is left.
        let from = *facing;
        let rate = turn_rate(movement);
        let turn = math::turn_toward(facing, wanted, rate);
        *turned = turn.angle;
        // A Silhouette that turns with the facing turns only as far as it stays free (`World::turn`).
        let turn_made = world.turn(*pos, from, *facing);
        if turn_made.cut {
            *facing = turn_made.facing;
            *turned = math::wrap_angle(turn_made.facing - from).abs();
            creep_on(*pos, to, turn_made.blocker, mover, world, requests, chased);
            turning = true;
        } else if !turn.done {
            // Turning in place for the whole tick.
            stand(mover);
            mover.orientation = Orientation::Turning(target);
            return false;
        } else {
            turning = turn.angle != 0.0;
        }
    }
    let arriving = !looping && at_goal;
    // A tracked unit slows in time for the turn at its steering waypoint, onto the path's next leg. On the waypoints
    // along the arc of a turn it keeps the speed of that arc: faster, it would turn wider (`super::turns`,
    // `Tracked::keeps`). For its goal, no faster than leaves the goal outside its turning circle: it turns to a goal
    // it would circle, on the spot if need be (`Tracked::reaching`). Not the end of a way or of a leg driven through,
    // which it passes.
    // Its speed plan, built with its path (`Tracked::plan`), and no faster than that lets it go for the corners after
    // its steering waypoint (`Tracked::planned`).
    // Out of a stop of a manoeuvre its plan has (`Mover::STOP`) it stands until it heads for its steering waypoint: it
    // spins there at rest, where its plan has it spin (`Tracked::spins_out`).
    let planned = match model {
        Some(Model::Tracked(tracked)) => {
            tracked.plan(world, *pos, *facing, mover);
            let next = usize::from(mover.next);
            if next > 0 && mover.stops_at(next - 1) && tracked.spins_out(*facing, target - *pos) {
                0.0
            } else {
                tracked.planned(*pos, mover, step)
            }
        }
        _ => f32::INFINITY,
    };
    let ahead = match model {
        Some(Model::Tracked(tracked)) if usize::from(mover.next) < usize::from(mover.turn_end) => {
            let after = mover.path[usize::from(mover.turn_end)];
            tracked.keeps(world, *pos, *facing, mover.momentum, after, mover.turn_speed)
        }
        // At a stop of a manoeuvre its plan has (`Mover::STOP`) it comes to rest, whatever the corner choice there.
        Some(Model::Tracked(tracked)) if mover.stops_at(usize::from(mover.next)) => tracked.stop_ahead(*pos, target),
        Some(Model::Tracked(tracked)) if usize::from(mover.next) < last_index => {
            let beyond = mover.path[usize::from(mover.next) + 1];
            tracked.ahead(world, *pos, target, beyond, step)
        }
        Some(Model::Tracked(tracked)) if !mover.way && !mover.through => tracked.reaching(*facing, target - *pos),
        _ => f32::INFINITY,
    }
    .min(planned);
    // It spins in place this tick: it stands to turn.
    let mut spinning = false;
    let d = if dist > reach || (mover.through && dist > 0.0) {
        to * (reach / dist)
    } else {
        to
    };
    touched.clear();
    // The end of its way, if it is steering at it.
    let to_goal = if usize::from(mover.next) == last_index {
        dist
    } else {
        f32::INFINITY
    };
    let aim_id = chased.map(|chased| chased.id);
    let (d, shift, laned, mut moved) = if mid_stride {
        // `systems/units.md > UnitCollision > Collision Response`, `> Ground Collision`: straight on, round nothing;
        // a unit or a tile in the way drops the blocked part of the step. The idle units ahead are asked to part.
        let ahead = math::facing_vector(*facing);
        let d = stride_end.map_or(ahead * step, |end| end - *pos);
        let shift = world.lane(*pos, ahead, to_goal, aim_id, mover.group, mover.avoid_side);
        if let Some(shift) = shift {
            yielding::ask_ahead(world, d, shift, mover, requests);
        }
        let moved = world.straight_on(*pos, d, stride_end, touched);
        stride::take(movement, mover);
        (d, shift, false, moved)
    } else {
        // (G) First a step towards a lane clear of the units it has to pass, if there are some ahead; else the rules
        // after the sweep (`docs/movement.md > 6.3`). The idle units it is about to walk into are asked to part.
        // A unit taking a contact step takes its next part, and nothing else, until the step is made.
        let stepping = world.step_aside(*pos, d, reach, mover, touched);
        let (shift, lane) = if arriving || stepping.is_some() {
            (None, None)
        } else {
            world.lane_step(*pos, d, to_goal, aim_id, mover, touched)
        };
        if let Some(shift) = shift {
            yielding::ask_ahead(world, d, shift, mover, requests);
        }
        let laned = lane.is_some();
        let moved = stepping.or(lane).unwrap_or_else(|| {
            touched.clear();
            // A unit with momentum goes round a standing unit on the near side (`World::around`).
            let near_side = model.is_some();
            let snap = arriving.then_some(target);
            // A walker closes to contact before it goes round (`World::resolve_for`).
            world.resolve_for(*pos, d, reach, snap, mover, tick, touched, near_side, walker)
        });
        (d, shift, laned, moved)
    };
    // `systems/units.md > StrideMovement > Rules` (Turning only between strides): at a joint a walker turns towards the
    // step the rules give it, by its TurnRate a tick, and stands until it faces it; then it sets off along its facing
    // in the same tick. A contact step aside is aimed at its end, a stop; a lane a whole stride ahead, if the step
    // forward and sideways at once is free, else straight across to it, as the lane's step goes then, and the lane is
    // that stride's stop, as a contact step's end is (`systems/units.md > Ground Collision`: it shifts to a clear lane;
    // `docs/movement.md > 6.3`, lane seeking): a stride towards the lane ahead runs into what blocked that step, and a
    // stride across walked out would carry it past the lane.
    let mut waits = false;
    if walker && !mid_stride {
        let went = moved.pos - *pos;
        let contact_end = mover.step_aside.map(|aside| {
            aside.end.unwrap_or_else(|| {
                let mut end = *pos;
                end[aside.axis()] = aside.to;
                end
            })
        });
        let lane_end = (shift.filter(|_| laned && !moved.forward))
            .map(|shift| *pos + turned_90(d.normalize_or_zero(), Side::Right) * shift);
        let step_end = contact_end.or(lane_end);
        let straight = went == Vec2::ZERO
            || (went.dot(to) > 0.0 && went.normalize().perp_dot(to.normalize_or_zero()).abs() <= 1e-3);
        let aim = match (step_end, shift) {
            (Some(end), _) => end - *pos,
            (None, Some(shift)) if laned && moved.forward => {
                let ahead = d.normalize_or_zero();
                ahead * stride::length(movement) + turned_90(ahead, Side::Right) * shift
            }
            _ if straight => to,
            _ => went,
        };
        if aim != Vec2::ZERO {
            let turn = math::turn_toward(facing, math::wrap_angle(math::vector_angle(aim)), turn_rate(movement));
            *turned = turn.angle;
            turning = turn.angle != 0.0;
            waits = !turn.done;
        }
        if !waits {
            // The stride's stop, chosen as it sets off: the contact step's end, its goal, or the corner it heads for if
            // stopping on it is quicker than walking the stride out.
            let next = usize::from(mover.next);
            let stop = if step_end.is_some() {
                step_end
            } else if next == last_index {
                Some(target)
            } else {
                stride::corner(movement, mover, world, *pos, *facing, target, mover.path[next + 1])
            };
            stride::take(movement, mover);
            if laned {
                touched.clear();
                let ahead = math::facing_vector(*facing);
                let snap = lane_end.and_then(|end| stride::trimmed(*pos, ahead, step, end));
                moved = world.straight_on(*pos, ahead * step, snap, touched);
            }
            if mover.stride != 0.0 {
                mover.stride_stop = stop;
            }
            stride_end = stop;
        }
    }
    let from = *pos;
    // The unit it heads for isn't in its way: it is where the unit is going.
    let blocked_by_goal = chased
        .zip(moved.blocker)
        .is_some_and(|(chased, blocker)| world.bodies[blocker].id == chased.id);
    if !blocked_by_goal {
        yielding::ask(world, from, d, &moved, shift.is_some(), mover, requests);
    }
    if waits {
        // Turning in place for the whole tick, its stride at its start.
        stand(mover);
        mover.orientation = Orientation::Turning(target);
        return false;
    }
    // A unit with momentum thrusts towards that step and goes where its velocity takes it.
    let moved = match model {
        Some(Model::Drag(drag)) => {
            *steered = true;
            let turn = drag.drive(from, facing, turn_rate(movement), d, moved, mover, world, touched);
            *turned = turn.1;
            turning = turn.1 != 0.0;
            turn.0
        }
        // A wheeled unit heads along that step and drives at its speed.
        Some(Model::Wheeled(wheeled)) => {
            *steered = true;
            let lands = arriving && moved.pos == target;
            // A loop the way ahead blocks can't be driven: the unit turns towards its waypoint as it presses on, its
            // turns' blocked parts dropped, rather than into what blocks it.
            let asked = if looping { aim * (d.length() / dist) } else { d };
            let driven = wheeled.drive(from, facing, asked, moved, lands, mover, world, touched);
            *turned = driven.turned;
            turning = driven.turned != 0.0;
            locomotion = Some(driven.locomotion);
            if let Some(blocker) = driven.cut {
                creep_on(from, to, blocker, mover, world, requests, chased);
            }
            // The unit its own move met, where the step it heads along didn't (it turns round, or loops), is asked to
            // step aside as well.
            if driven.moved.blocker != moved.blocker {
                yielding::ask(world, from, driven.velocity, &driven.moved, false, mover, requests);
            }
            driven.moved
        }
        // A tracked unit takes a contact step as it is, sideways, its facing kept and no speed carried; else it
        // heads along that step by the tread law, at the speed of the corner choice.
        Some(Model::Tracked(_)) if mover.step_aside.is_some() => {
            *steered = true;
            mover.momentum = Vec2::ZERO;
            moved
        }
        Some(Model::Tracked(tracked)) => {
            *steered = true;
            let lands = arriving && moved.pos == target;
            let driven = tracked.drive(from, facing, d, moved, lands, ahead, dist, mover, world, touched);
            *turned = driven.turned;
            turning = driven.turned != 0.0;
            locomotion = Some(driven.locomotion);
            spinning = driven.velocity == Vec2::ZERO && turning && driven.cut.is_none();
            if let Some(blocker) = driven.cut {
                creep_on(from, to, blocker, mover, world, requests, chased);
            }
            if driven.moved.blocker != moved.blocker {
                yielding::ask(world, from, driven.velocity, &driven.moved, false, mover, requests);
            }
            driven.moved
        }
        None => moved,
    };
    if spinning {
        // Turning in place for the whole tick, as a TurnRate unit stands to turn: it doesn't get on, so its stuck clock
        // runs, and the stuck rules see it, as they see a blocked unit (a spin that never ended would be a unit that
        // never got on).
        mover.momentum = Vec2::ZERO;
        stand(mover);
        mover.orientation = Orientation::Turning(target);
        // A spin at rest on its path is a planned turn in place: its heading coming round toward its waypoint is
        // progress (`stuck::after_move`).
        let turn = match model {
            Some(Model::Tracked(tracked)) => Some(stuck::PlannedTurn {
                toward: steering,
                heading: math::vector_angle(target - *pos),
                facing: *facing,
                rate: tracked.rate(0.0),
            }),
            _ => None,
        };
        return stuck::after_move(*pos, mover, step, &moved, turn, world, chased, engaged, tick);
    }
    *pos = moved.pos;
    // A stride stops on its stop, and when its step is cut to nothing (`systems/units.md > UnitCollision > Collision
    // Response`): standing, the walker may turn in the next tick. A step cut only in part goes on.
    if walker && (stride_end == Some(moved.pos) || moved.pos == from) {
        mover.end_stride();
    }
    // The contact step is made once the unit is on its end, or past it.
    if let Some(aside) = mover.step_aside
        && aside.is_done(from, *pos, matches!(model, Some(Model::Drag(_))))
    {
        mover.step_aside = None;
    }
    if arriving && moved.pos == target {
        // It landed at a speed that one tick of braking takes away (`Drag::approach`): it is at rest.
        mover.momentum = Vec2::ZERO;
        match chased {
            // The object moved on while the unit walked to where it was: plan again (not a counted repath).
            Some(chased) if chased.pos != mover.planned_target => {
                stand(mover);
                mover.repath(tick);
            }
            // Its path ends short of the object it must touch, or have in reach: the move isn't over there, and it goes
            // on straight at the object's nearest point until it is (`systems/controls/command_behaviors.md >
            // MovingToObject > Proximity`), whatever its size class.
            Some(chased)
                if short_of(mover.goal, &world.body().shape_at(*pos), chased)
                    && chased.shape.nearest_point(*pos) != *pos =>
            {
                mover.path.push(chased.shape.nearest_point(*pos));
                mover.plan.clear();
                mover.next += 1;
            }
            _ => mover.finish(MoveStatus::Arrived),
        }
        return false;
    }
    // A goal a rounding error away: no step lands on it, and a wheeled unit takes it for a point inside its turning
    // circle and stands, looping round it for good. It is there.
    // A vehicle whose Silhouette turns, pressed against tiles beside its goal: turned as it is, it can't get onto it,
    // and creeps along the wall for good, or stands until it gives up. It is at the reachable point nearest its goal
    // (`systems/controls/command_behaviors.md > MovingToLocation`): it is there.
    let beside = scrapes && moved.slid && pos.distance(target) <= BESIDE_GOAL_WITHIN;
    if chased.is_none() && usize::from(mover.next) == last_index && (pos.distance(target) <= ARRIVED_WITHIN || beside) {
        // Driving through its end ([`Mover::through`]), it coasts on from there.
        if !mover.through {
            mover.momentum = Vec2::ZERO;
        }
        mover.finish(MoveStatus::Arrived);
        return false;
    }
    mover.velocity = *pos - from;
    mover.locomotion = if mover.velocity == Vec2::ZERO {
        Locomotion::Stationary
    } else {
        locomotion.unwrap_or(Locomotion::Moving)
    };
    mover.orientation = if turning {
        Orientation::Turning(target)
    } else {
        Orientation::Maintaining
    };
    // A unit with momentum takes a dozen ticks over a step aside that the others make in a few: while
    // it moves, it is getting round its blocker, not standing behind it.
    let getting_round = model.is_some() && moved.aside && moved.pos != from;
    mover.blocked_ticks = if moved.forward || getting_round {
        0
    } else {
        mover.blocked_ticks.saturating_add(1)
    };
    // On a creeping turn its plan expects the creep's step of it, and its turn round toward the waypoint its turn ends
    // heading for at the creep's turn a tick (`stuck::after_move`).
    let (step, turn) = match creep.filter(|_| creeping) {
        Some((creep, rate)) => {
            let turn = stuck::PlannedTurn {
                toward: steering,
                heading: math::vector_angle(target - *pos),
                facing: *facing,
                rate,
            };
            (creep, Some(turn))
        }
        None => (step, None),
    };
    stuck::after_move(*pos, mover, step, &moved, turn, world, chased, engaged, tick)
}

/// `systems/units.md > UnitCollision > Collision Response (Un-sticking)`: the unit at `pos`, its steering target `to`
/// away, turned towards it, and its Silhouette, which turns with its facing, met an obstacle on the way
/// (`World::turn`). A turn cut short is a blocked move. The unit doesn't stand to wait for the turn: it takes its step
/// all the same, in the shape it turned to, and turns on from where that leaves it in the next tick, so it scrapes out
/// of the contact as a unit pressed against a wall creeps along it. The unit that stopped the turn, if one did
/// (`blocker`), is asked to make way (`yielding::ask`), unless it is the unit it heads for.
fn creep_on(
    pos: Vec2,
    to: Vec2,
    blocker: Option<usize>,
    mover: &mut Mover,
    world: &World,
    requests: &mut Vec<yielding::Request>,
    chased: Option<&Chased>,
) {
    mover.momentum = Vec2::ZERO;
    let stopped = Moved {
        pos,
        forward: false,
        blocker,
        aside: false,
        slid: false,
    };
    let blocked_by_goal = chased
        .zip(blocker)
        .is_some_and(|(chased, blocker)| world.bodies[blocker].id == chased.id);
    if !blocked_by_goal {
        yielding::ask(world, pos, to, &stopped, false, mover, requests);
    }
}

/// Whether a unit at `pos` has passed waypoint `i` of a way its behaviour handed it ([`Mover::way`]), one that is not
/// the way's last: within half a tile of it, or within `turn_in` of the turn the way makes there (from its leg in to
/// its leg out, radians: how far before it a wheeled unit begins that turn, [`Wheeled::turn_in`]), or past it along the
/// way, beyond the line through it square to the way there (between its legs in and out). A wheeled unit so turns into
/// each leg as it comes to it, its circle meeting the leg, rather than from the corner on, which would carry it wide by
/// its radius; on a curve planned for its turning circle it meets its waypoints on that circle or just inside, and
/// passes them one by one.
///
/// [`Wheeled::turn_in`]: super::wheeled::Wheeled::turn_in
fn passed(pos: Vec2, path: &[Vec2], i: usize, turn_in: impl Fn(f32) -> f32) -> bool {
    let at = path[i];
    let (into, out) = (
        (at - path[i.saturating_sub(1)]).normalize_or_zero(),
        (path[i + 1] - at).normalize_or_zero(),
    );
    let turn = if into == Vec2::ZERO || out == Vec2::ZERO {
        0.0
    } else {
        into.angle_to(out)
    };
    pos.distance(at) <= turn_in(turn).max(SU_PER_GU / 2.0) || (pos - at).dot(into + out) > 0.0
}

/// How far inside a wheeled unit's turning circle its steering waypoint must lie to count as inside it
/// (`Wheeled::inside`): `Movement::turn_margin_su` for a waypoint along the arc of a turn it makes, which lies on that
/// circle (`super::turns`), else none.
fn turn_margin(mover: &Mover) -> f32 {
    if mover.next < mover.turn_end {
        crate::ruleset::rules().tuning.movement.turn_margin_su
    } else {
        0.0
    }
}

/// How far before a corner of a way its behaviour handed it, one that turns by `turn` radians, a unit whose model is
/// `model` begins that turn ([`passed`]): a wheeled unit's [`Wheeled::turn_in`]; nothing for any other, which turns
/// as it comes to the corner.
///
/// [`Wheeled::turn_in`]: super::wheeled::Wheeled::turn_in
fn turn_in(model: Option<&Model>, turn: f32) -> f32 {
    match model {
        Some(Model::Wheeled(wheeled)) => wheeled.turn_in(turn),
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests;
