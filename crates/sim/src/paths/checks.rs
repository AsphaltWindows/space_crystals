//! The staggered path checks of phase 5c (`docs/movement.md > 5.6`, `> 6.2`): what keeps a unit's path good while
//! it walks. They run on the grid the unit plans on, its owner's knowledge (`paths::knowledge`).

use glam::Vec2;

use crate::mover::Mover;
use crate::nav::{self, NavGrid, Search};
use crate::ruleset::rules;
use crate::units::{Tick, TilePos, gu};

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
    // the arc, its own turning would take it off the leg it cut (`Mover::turn_end`, `movement::turns`). Nor the last of
    // a turn begun from a stop backing up, on which it gathers speed (`Mover::turn_speed`): heading on from short of
    // it, its corner choice for the rest of the turn may be faster, onto a wider circle than the arc. Nor the stops of
    // a tracked unit's manoeuvre, where it comes to rest and spins (`Mover::STOP`): they were planned to touch nothing.
    let turn_end = usize::from(mover.turn_end) + usize::from(mover.turn_speed > 0.0);
    while rejoin.is_none_or(|point| at < point)
        && at + 1 < mover.path.len()
        && at >= usize::from(mover.detour_end)
        && at + 1 >= turn_end
        && !mover.stops_at(at)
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
    /// No way back to its rejoin point close by ([`WayBack::plan`]), or terrain or a structure across the line from
    /// its centre to its next waypoint past a rejoin point it passed over: a new path.
    LineCut,
}

/// What a unit plans its way back to its route with ([`deviation_check`]), as it plans its paths: the search scratch,
/// and the half extents its paths are planned with, its Silhouette's. Every unit on a grid plans so, walkers and
/// vehicles alike (`systems/controls/command_behaviors.md > MovingToLocation > Algorithm`, step 4).
pub(super) struct WayBack<'a> {
    pub search: &'a mut Search,
    pub half: Vec2,
}

impl WayBack<'_> {
    /// The unit's way from `pos` back to `point`, planned on `grid` by its own planner, as its path requests are: by
    /// its width and the room it needs to turn, round its avoid tiles `avoid`, and smoothed by its box
    /// (`nav::find_path_bounded`). Its waypoints after `pos`, the last at `point` (moved clear of the tiles round it
    /// for its box if need be, as a path's goal is: the point it rejoins at). `None` if there is none close by
    /// (`systems/controls/command_behaviors.md > MovingToLocation > Algorithm`, step 4): longer than
    /// `Movement::way_back_ratio` times `expected`, the way the unit expects back along its route, and at least
    /// `Movement::way_back_slack_gu` longer, so longer than the larger of the two; or it would end elsewhere, the point
    /// out of its reach, or it starts nowhere the grid lets it. The search gives up once its tile path would cost
    /// more than that limit, in orthogonal steps of `Paths::step_cost`, and a diagonal step: the tile path runs
    /// between the centres of the tiles the unit and the point lie in, each up to half a diagonal step from them.
    fn plan(self, grid: &NavGrid, pos: Vec2, point: Vec2, expected: f32, avoid: &[TilePos]) -> Option<Vec<Vec2>> {
        let (movement, paths) = (&rules().tuning.movement, &rules().tuning.paths);
        let limit = (movement.way_back_ratio * expected).max(expected + gu(movement.way_back_slack_gu));
        let max_cost = (limit / gu(1.0) * paths.step_cost as f32).ceil() as u32 + paths.diagonal_cost;
        let path = nav::find_path_bounded(grid, self.search, self.half, pos, point, avoid, max_cost).ok()??;
        let mut way = path
            .waypoints
            .get(1..)
            .filter(|way| !way.is_empty() && !path.retargeted)?
            .to_vec();
        // A goal moved clear for its box onto its tile's centre may repeat the waypoint before it.
        way.dedup();
        let length: f32 = std::iter::once(pos)
            .chain(way.iter().copied())
            .zip(&way)
            .map(|(a, &b)| a.distance(b))
            .sum();
        (length <= limit).then_some(way)
    }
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
///    it ([`rejoin_point`]), chosen once ([`Mover::rejoin_at`]). Pushed off its way there again, it chooses again.
///    Walker or vehicle, it plans its way back to the point (`back`) by its own planner, as its path requests are: a
///    path by its width round its avoid tiles ([`WayBack::plan`]), whose waypoints go into the path, the point the
///    last, the first leg from where the unit stands; its turns get their waypoints as every path's do
///    (`movement::turns`). With no way back close by: a new path at once instead, as in 1. The way back is measured
///    against the way the unit expects back along its route: the straight line from where it stands to where it left
///    its route (`Rejoin::left_at` of [`Mover::rejoin`]: the point of its planned route nearest it when first found
///    off it, kept by a rejoin chosen again), and the route from there to the rejoin point ([`along_route`]).
///
/// A rejoin lasts until the unit reaches its point or plans a new path, wherever the point lies in its path: the
/// waypoints of its way back and of its turns, which go before the point, don't end it
/// ([`Mover::rejoin_ahead`]), nor are they its route, the one it left ([`Mover::planned_route`]). Past the point
/// (`movement::follow` moves `next` on), a unit within the tolerance of its planned route has rejoined it; one still
/// off it passed over the point (a wheeled unit's waypoint inside its turning circle, which no turn reaches) and heads
/// for its next waypoint as planned, choosing no other point on that leg: more than `Movement::deviation_repath_gu`
/// off its planned route, or terrain or a structure across the line from its centre to that waypoint, it plans a new
/// path. Placeholder (not in the design: a rejoin point the unit can't reach; choosing again would choose another it
/// can't reach, over and over, while its turn takes it off its leg).
///
/// A way its behaviour handed it (`Mover::way`) is checked the same: its new path is an ordinary one to the way's end,
/// as the stuck clock's re-route makes one for it. That re-route ([`staggered_check`], rule 3) still covers a unit
/// within the tolerance.
pub(super) fn deviation_check(grid: &NavGrid, pos: Vec2, mover: &mut Mover, tick: Tick, back: WayBack) -> Deviation {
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
    let left_at = match &mover.rejoin {
        Some(rejoin) => rejoin.left_at,
        None => nearest_on_route(route.iter().copied(), pos).1,
    };
    let expected = pos.distance(left_at) + along_route(&route, left_at, beyond, point);
    let Some(way) = back.plan(grid, pos, point, expected, &mover.avoid_tiles) else {
        mover.deviation_repath(tick);
        return Deviation::LineCut;
    };
    mover.rejoin_at(pos, &route, left_from, &way, beyond, left_at);
    Deviation::Rejoins
}

/// The route's own way from `from`, where a unit left it (`Rejoin::left_at`), to `to`, its rejoin point: the route
/// runs through the points of `route`, and `to` lies on the leg from `route[end - 1]` ([`rejoin_point`]). Its length
/// along the legs between them, from the point of the route nearest `from`, and the straight line to that point. That
/// line is nothing while `from` lies on the route; it stands for the legs a rejoin chosen again leaves behind, past
/// the point the unit left from (`Rejoin::left`).
fn along_route(route: &[Vec2], from: Vec2, end: usize, to: Vec2) -> f32 {
    // How far along the route, from its first point, its point `at` on the leg from `route[end - 1]` lies.
    let along = |end: usize, at: Vec2| {
        route[..end].windows(2).map(|leg| leg[0].distance(leg[1])).sum::<f32>() + route[end - 1].distance(at)
    };
    let (from_end, on) = nearest_on_route(route.iter().copied(), from);
    from.distance(on) + (along(end, to) - along(from_end, on)).abs()
}

/// How far a unit at `pos` is from its planned route ([`Mover::planned_route`]), or, short of the point of a rejoin
/// under way, from the waypoints still ahead of it (those of its way back and of its turns) where nearer: the legs
/// from where the one it is on began, through them, to the point.
fn from_route(mover: &Mover, pos: Vec2) -> f32 {
    let (start, path_from) = mover.planned_route();
    let route = pos.distance(nearest_on_route(start.iter().chain(&mover.path[path_from..]).copied(), pos).1);
    let next = usize::from(mover.next);
    match mover.rejoin_ahead() {
        Some(at) if at > next => {
            let way = std::iter::once(mover.leg_start).chain(mover.path[next..=at].iter().copied());
            route.min(pos.distance(nearest_on_route(way, pos).1))
        }
        _ => route,
    }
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
        mover.plan.clear();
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
