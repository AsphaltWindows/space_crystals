//! The staggered path checks of phase 5c (`docs/movement.md > 5.6`, `> 6.2`): what keeps a unit's path good while
//! it walks. They run on the grid the unit plans on, its owner's knowledge (`paths::knowledge`).

use glam::Vec2;

use crate::mover::Mover;
use crate::nav::{self, NavGrid};
use crate::ruleset::rules;
use crate::units::{Tick, gu};

/// At most this many waypoints are passed in one staggered check (a technical bound on its line-of-sight tests).
const MAX_WAYPOINTS_PER_CHECK: usize = 8;

/// The staggered path checks of one unit with a path (`docs/movement.md > 5.6`, `> 6.2`), run in the ticks where
/// `(tick + id) % STAGGER == 0`, on the grid the unit plans on (its owner's knowledge):
///
/// 1. **What its owner knows of the ground changed** (`version`, `PlayerKnowledge::version`; for a unit without an
///    owner the true map's `nav_version`): line of sight along the remaining path. If every leg is still clear the
///    path stays, else the unit plans again. Not counted against the repath cap. This is the re-route of
///    `systems/controls/behaviors.md > PathKnowledge`: a unit that walks towards an obstacle it didn't know about
///    plans again once its owner has seen it.
/// 2. **Steering target**: the unit heads for the farthest waypoint it sees, one after another from the current
///    one, so it need not touch any of them. Not on a way its behaviour handed it (`Mover::way`) while it gets on,
///    each waypoint passed counting: that way's turns were planned for the unit. Nor past the rejoin point it heads
///    for (`Mover::rejoin`): the unit heads back to its planned route there ([`deviation_check`]).
/// 3. **Lost sight** of the steering waypoint (pushed off the path by sidesteps) **and stuck**: another route, a repath
///    that counts against the cap, on the schedule of `Mover::recovery_due` (never before the unit is stuck and has
///    waited). A unit that is still getting on finds its own way back by sliding, which saves the leg's few repaths for
///    when it needs them.
pub(super) fn staggered_check(grid: &NavGrid, pos: Vec2, half: Vec2, mover: &mut Mover, version: u32, tick: Tick) {
    let sees = |from: Vec2, to: Vec2| nav::los(grid, half, from, to);
    let next = usize::from(mover.next);
    let Some(&target) = mover.path.get(next) else {
        return;
    };
    if mover.nav_version != version {
        let ahead = &mover.path[next..];
        if sees(pos, target) && ahead.windows(2).all(|leg| sees(leg[0], leg[1])) {
            mover.nav_version = version;
        } else {
            mover.repath(tick);
            return;
        }
    }
    // A way its behaviour handed it is driven waypoint by waypoint while the unit gets on, each one passed counting
    // (`Mover::way`, `movement::follow`): steering across it would cut the turns it was planned with.
    if mover.way && !mover.is_stuck(tick) {
        return;
    }
    // The steering also stays out of the unit's avoid tiles, as its path does.
    let mut at = next;
    // Nor past the rejoin point it heads for, wherever that lies in its path (`Mover::rejoin_ahead`).
    let rejoin = mover.rejoin_ahead();
    // Nor does it skip the waypoints of a detour round standing units: no grid shows what they lead round. Nor those
    // along the arc of a vehicle's turn but the last, from which it heads for the waypoint after them: steering across
    // the arc, its own turning would take it off the leg it cut (`Mover::turn_end`, `movement::turns`).
    while rejoin.is_none_or(|point| at < point)
        && at + 1 < mover.path.len()
        && at >= usize::from(mover.detour_end)
        && at + 1 >= usize::from(mover.turn_end)
        && at - next < MAX_WAYPOINTS_PER_CHECK
        && sees(pos, mover.path[at + 1])
        && nav::segment_avoids(pos, mover.path[at + 1], &mover.avoid_tiles)
    {
        at += 1;
    }
    if at != next {
        mover.next = at as u16;
        mover.leg_start = pos;
    } else if mover.is_stuck(tick) && tick >= mover.recovery_due() && !sees(pos, target) {
        mover.counted_repath(tick);
    }
}

/// How far a unit at `pos` is from the leg it is on, from `leg_start` to `waypoint` (`Mover::leg_start`), in space
/// units: its distance from the line through the two, square to it, so that a unit on that line, ahead or behind, is
/// none off it; for a leg of no length, its distance from `waypoint`
/// (`systems/controls/command_behaviors.md > MovingToLocation > Algorithm`, step 4).
pub(super) fn deviation(leg_start: Vec2, waypoint: Vec2, pos: Vec2) -> f32 {
    let leg = waypoint - leg_start;
    let length = leg.length();
    if length > 0.0 {
        leg.perp_dot(pos - leg_start).abs() / length
    } else {
        pos.distance(waypoint)
    }
}

/// What the deviation check of one unit found ([`deviation_check`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum Deviation {
    /// Within the tolerance, or no waypoint to measure from: nothing.
    Within,
    /// It rejoins its route further along it, with no new path.
    Rejoins,
    /// More than `Movement::deviation_repath_gu` off its route: a new path.
    Far,
    /// Terrain or a structure across the line from its centre to its rejoin point, or to its next waypoint past a
    /// rejoin point it passed over: a new path.
    LineCut,
}

/// The deviation check of a unit with a path (`systems/controls/command_behaviors.md > MovingToLocation > Algorithm`,
/// step 4; `docs/movement.md > 5.6`), run every tick before the path requests are served, so that a new path it asks
/// for comes in that same tick, on the grid the unit plans on (its owner's knowledge). Its route is the path it
/// planned; a rejoin leg ([`Mover::rejoin`]) is its way back to it, not a new route. In order:
///
/// 1. Off its route by more than `Movement::deviation_repath_gu`: a new path at once ([`Mover::deviation_repath`]),
///    with no wait for the stuck clock and not counted against the leg's repath cap. Measured square to the leg it is
///    on ([`deviation`]); on a rejoin leg, from its planned route, the part it left on, as near as it is to it.
/// 2. Within `Movement::deviation_tolerance_su` of the leg it is on, a rejoin leg too: nothing.
/// 3. Else it rejoins its route at the point `Movement::rejoin_ahead_gu` along it past the point of the route nearest
///    it ([`rejoin_point`]), chosen once: that point goes into the path as its next waypoint, on a leg from where the
///    unit stands ([`Mover::rejoin_at`]). Pushed off that leg again, it chooses again. Terrain or a structure across
///    the thin line from the unit's centre to the point (`nav::los` with no extent): a new path at once instead, as in
///    1.
///
/// A rejoin lasts until the unit reaches its point or plans a new path, wherever the point lies in its path: the
/// waypoints of a turn from the way it faces onto the rejoin leg, which go before the point (`movement::turns`), don't
/// end it ([`Mover::rejoin_ahead`]). Past the point (`movement::follow` moves `next` on), a unit within the tolerance
/// of its planned route has rejoined it; one still off it passed over the point (a wheeled unit's waypoint inside its
/// turning circle, which no turn reaches) and heads for its next waypoint as planned, choosing no other point on that
/// leg: more than `Movement::deviation_repath_gu` off its planned route, or terrain or a structure across the line from
/// its centre to that waypoint, it plans a new path. Placeholder (not in the design: a rejoin point the unit can't
/// reach; choosing again would choose another it can't reach, over and over, while its turn takes it off its leg).
///
/// A way its behaviour handed it (`Mover::way`) is checked the same: its new path is an ordinary one to the way's end,
/// as the stuck clock's re-route makes one for it. That re-route ([`staggered_check`], rule 3) still covers a unit
/// within the tolerance.
pub(super) fn deviation_check(grid: &NavGrid, pos: Vec2, mover: &mut Mover, tick: Tick) -> Deviation {
    let tuning = &rules().tuning.movement;
    let next = usize::from(mover.next);
    let Some(&waypoint) = mover.path.get(next) else {
        return Deviation::Within;
    };
    let off = deviation(mover.leg_start, waypoint, pos);
    let (mut off_route, mut passed_over) = (off, false);
    if let Some(rejoin) = &mover.rejoin {
        // Short of its point, wherever the point lies in its path: after the waypoints of a turn onto the rejoin leg
        // too (`Mover::rejoin_ahead`).
        let ahead = mover.rejoin_ahead().is_some();
        let just_past = next > 0 && mover.path[next - 1] == rejoin.point;
        let from = from_route(mover, pos);
        if ahead || (just_past && from > tuning.deviation_tolerance_su) {
            (off_route, passed_over) = (from, !ahead);
        } else {
            mover.rejoin = None;
        }
    }
    if off_route > gu(tuning.deviation_repath_gu) {
        mover.deviation_repath(tick);
        return Deviation::Far;
    }
    if off <= tuning.deviation_tolerance_su {
        return Deviation::Within;
    }
    if passed_over {
        if nav::los(grid, Vec2::ZERO, pos, waypoint) {
            return Deviation::Within;
        }
        mover.deviation_repath(tick);
        return Deviation::LineCut;
    }
    let (start, path_from) = mover.planned_route();
    let route: Vec<Vec2> = start.iter().chain(&mover.path[path_from..]).copied().collect();
    let (point, beyond, left_from) = rejoin_point(&route, pos, gu(tuning.rejoin_ahead_gu));
    if !nav::los(grid, Vec2::ZERO, pos, point) {
        mover.deviation_repath(tick);
        return Deviation::LineCut;
    }
    mover.rejoin_at(pos, &route, left_from, point, beyond);
    Deviation::Rejoins
}

/// How far a unit at `pos` is from its planned route ([`Mover::planned_route`]).
fn from_route(mover: &Mover, pos: Vec2) -> f32 {
    let (start, path_from) = mover.planned_route();
    pos.distance(nearest_on_route(start.iter().chain(&mover.path[path_from..]).copied(), pos).1)
}

/// Where a unit at `pos` rejoins its route (`systems/controls/command_behaviors.md > MovingToLocation > Algorithm`,
/// step 4): the route runs through the points of `route`, and the rejoin point is `ahead` along it past the point of
/// it nearest `pos`, or its end if that is nearer. Returns the point, the index in `route` of the first point beyond
/// it (`route.len()` at the end), and the index of the point that begins the leg the unit left it on.
fn rejoin_point(route: &[Vec2], pos: Vec2, ahead: f32) -> (Vec2, usize, usize) {
    let (mut end, mut at) = nearest_on_route(route.iter().copied(), pos);
    let left_from = end - 1;
    let mut left = ahead;
    while end < route.len() {
        let to_end = at.distance(route[end]);
        if left < to_end {
            return (at + (route[end] - at) * (left / to_end), end, left_from);
        }
        left -= to_end;
        at = route[end];
        end += 1;
    }
    (at, route.len(), left_from)
}

/// The point of the route through `points` nearest `pos`, the first along it of points equally near, and the index of
/// the point that ends the leg it lies on. A route of one point has no leg: that point.
fn nearest_on_route(points: impl Iterator<Item = Vec2> + Clone, pos: Vec2) -> (usize, Vec2) {
    let first = points.clone().next().unwrap_or(pos);
    let (mut end, mut nearest, mut distance) = (1, first, pos.distance_squared(first));
    for (leg, (a, b)) in points.clone().zip(points.skip(1)).enumerate() {
        let on = nearest_on_leg(a, b, pos);
        if leg == 0 || pos.distance_squared(on) < distance {
            (end, nearest, distance) = (leg + 1, on, pos.distance_squared(on));
        }
    }
    (end, nearest)
}

/// The point of the segment from `a` to `b` nearest `pos`.
fn nearest_on_leg(a: Vec2, b: Vec2, pos: Vec2) -> Vec2 {
    let leg = b - a;
    let length_squared = leg.length_squared();
    if length_squared > 0.0 {
        a + leg * ((pos - a).dot(leg) / length_squared).clamp(0.0, 1.0)
    } else {
        a
    }
}

/// `docs/movement.md > 5.6` — the staggered check of a unit heading for an object (`MoveGoal::Object`) that is now at
/// `target`, run before [`staggered_check`]:
///
/// - **In sight** (a straight line the unit's box can walk, clear of its avoid tiles): the unit steers straight at
///   the object, with no path search: its path becomes the one leg from where it is to the object.
/// - **Out of sight**: it keeps the path it has while the object stays near where the path leads (within
///   `Paths::chase_replan_gu` or `Paths::chase_replan_share` of the distance), and plans again once it has moved
///   farther, at most every `Paths::chase_replan_ticks`. These repaths don't count against the cap: the rate limit
///   bounds them.
///
/// `grid` is `None` for air units, which always fly straight.
pub(super) fn chase_check(
    grid: Option<&NavGrid>,
    pos: Vec2,
    half: Vec2,
    mover: &mut Mover,
    target: Vec2,
    due: bool,
    tick: Tick,
) {
    let tuning = &rules().tuning.paths;
    if mover.planned_target == target {
        return;
    }
    let in_sight = grid.is_none_or(|grid| nav::los(grid, half, pos, target))
        && nav::segment_avoids(pos, target, &mover.avoid_tiles);
    if in_sight {
        mover.path.clear();
        mover.path.extend([pos, target]);
        mover.next = 1;
        mover.leg_start = pos;
        mover.rejoin = None;
        mover.detour_end = 0;
        mover.end_turn();
        mover.planned_target = target;
        return;
    }
    let moved = target.distance(mover.planned_target);
    if due && moved > gu(tuning.chase_replan_gu).max(tuning.chase_replan_share * pos.distance(target)) {
        mover.repath(tick);
    }
}

#[cfg(test)]
mod tests;
