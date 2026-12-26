//! The tight-spot check of SpeedTurnRadiusMovement (`systems/units.md > SpeedTurnRadiusMovement`, Tracked pathfinding
//! approach; `systems/units.md > UnitCollision > Collision Response (Un-sticking)`, Pathfinding): before a unit drives
//! a path, each corner is checked with its Silhouette ([`Tracked::tight`]), forwards, from the corner it heads for on
//! ([`Tracked::tight_spots`]).
//!
//! - **The spin**: where the corner choice is a stop and spin (`Tracked::corner_speed`), its Silhouette turned where it
//!   stops, at every [`SPIN_STEP`] of the turn, is clear of the nav grid's blocked tiles ([`Tracked::spin_fits`]): at
//!   the corner and a step short of it, as the unit comes to rest anywhere between where it passes the corner
//!   (`Tracked::ahead`). Where it fits at the corner alone, the unit stops there, as at a manoeuvre's waypoint (below).
//! - **The manoeuvre**: where neither an arc nor the spin fits, a search over where the unit stands at rest and the way
//!   it faces ([`Tracked::manoeuvre`]), from the point on the leg into the corner a Silhouette's length short of it, or
//!   the leg's start. Each step spins it by up to [`SPINS`] times [`SPIN_STEP`] either way, every [`SPIN_STEP`] of the
//!   spin clear, then drives it straight on by one of [`DRIVES`] (none after a spin), clear where it ends: driven along
//!   its length, a rectangle sweeps nothing beyond where it starts and ends. It never backs up
//!   (`systems/controls/commands.md > Reverse`), and it makes no arc: every waypoint of a manoeuvre is reached at rest,
//!   where a spin is the law's quickest turn. It ends where the rest of the turn, a spin onto the way to the waypoint
//!   after the corner, fits and its Silhouette driven along that way is clear until its front reaches the waypoint.
//!   Best first, by the time its steps take (spins at the law's rate at rest, drives at the top speed, each stop the
//!   time to brake from the top speed and gain it again) and the least time left (the rest of the turn and the way to
//!   that waypoint); ties in the order the steps were found, so the same corner gives the same manoeuvre. A pose found
//!   already (within half the shortest drive and the same facing) is not searched again, and a search tries at most
//!   [`NODE_BUDGET`] poses.
//!   Its waypoints are where the unit stops: where each spin is made, and the last pose, where it spins onto its way.
//! - **Closed**: no manoeuvre. Where the unit's path is planned (`paths::serve`), that corner's tile is avoided and the
//!   route searched again ([`tight_route`]); a waypoint that is the path's end has no corner to check, so a unit is
//!   sent where it can't turn out forwards when that is where it was told to go.
//!
//! **Driven** as any waypoints, each marked in the speed plan as a stop (`Mover::STOP`, `super::plan`): the unit
//! brakes to rest at it (`Tracked::stop_ahead`), begins no arc there (`movement::turns`), and the staggered check
//! steers across none of them (`paths::checks`). From rest it spins onto the next and drives on: these planned turns
//! touch nothing, and the push of a blocked turn stays the safety net for what the plan didn't foresee. So too the turn
//! onto a leg from rest whose spin doesn't fit, where the creep of a unit that starts pressed against what cuts it has
//! none (`movement::creep`): a manoeuvre from where it stands.
//!
//! Deterministic: a fixed order of steps, an ordered set of poses, ties by the order found; `+ − × ÷` and `sqrt`, but
//! the angles, their sines and cosines and the facing's unit vector, which go through `sc_sim::math`.

use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap};

use glam::Vec2;

use super::Tracked;
use crate::augmentation::Research;
use crate::math::{self, PI};
use crate::movement::MoveCounters;
use crate::movement::collide::World;
use crate::movement::scratch;
use crate::movement::turns::STRAIGHT_RAD;
use crate::mover::Mover;
use crate::nav::NavGrid;
use crate::object::Object;
use crate::shape::Shape;

/// The turn of one spin step of the search, radians: the Silhouette is tested at each (a technical choice).
pub const SPIN_STEP: f32 = PI / 16.0;
/// The most spin steps one step of the search turns either way (a technical choice).
pub const SPINS: i32 = 3;
/// The drives of one step of the search, space units (a technical choice).
pub const DRIVES: [f32; 3] = [8.0, 16.0, 32.0];
/// The most poses one search tries (a technical bound on its cost).
pub const NODE_BUDGET: u32 = 1200;

/// What the tight-spot check makes of one corner ([`Tracked::tight`]).
#[derive(Clone, Debug, PartialEq)]
pub(in crate::movement) enum Tight {
    /// Its arc or its spin fits, or it is no corner the unit slows for: driven as the corner choice has it.
    Fits,
    /// Its spin fits at the corner but not a step short of it, where the unit may come to rest for it: a stop there.
    Stop,
    /// Neither fits: the waypoints of the manoeuvre that takes the unit round, in place of the corner.
    Manoeuvre(Vec<Vec2>),
    /// Neither fits and the search finds no manoeuvre: the corner is closed to the unit.
    Closed,
}

/// A manoeuvre search ([`Tracked::manoeuvre`]): its waypoints if it found one, and the poses it tried.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::movement) struct Searched {
    pub waypoints: Option<Vec<Vec2>>,
    pub nodes: u32,
}

/// One pose of the search: where the unit stands at rest, facing the root's facing turned by `steps` [`SPIN_STEP`]s,
/// the pose it came from, whether it spun there first, and the time its steps took, ticks.
#[derive(Copy, Clone, Debug)]
struct Pose {
    pos: Vec2,
    steps: i32,
    from: usize,
    spun: bool,
    time: f32,
}

/// The shape of the unit whose World is `world` at `pos`, facing `facing`: its Silhouette turned to it, else its box.
fn shape(world: &World, pos: Vec2, facing: f32) -> Shape {
    let body = world.body();
    match body.oriented {
        Some(oriented) => oriented.at(facing).shape_at(pos),
        None => Shape::rect(pos, body.half),
    }
}

/// The length of the unit's Silhouette along its facing, space units.
fn length(world: &World) -> f32 {
    let body = world.body();
    body.oriented
        .map_or(body.half.max_element(), |oriented| oriented.half.x)
        * 2.0
}

impl Tracked {
    /// Whether the unit whose World is `world`, at rest at `at` and facing `facing`, spins by `turn` (signed, radians)
    /// clear of the blocked tiles of its nav grid: its Silhouette turned at every [`SPIN_STEP`] of the turn and at its
    /// end (module docs).
    pub(in crate::movement) fn spin_fits(&self, world: &World, at: Vec2, facing: f32, turn: f32) -> bool {
        let Some(grid) = world.grid else {
            return true;
        };
        let parts = (turn.abs() / SPIN_STEP).ceil() as u32;
        (1..=parts).all(|part| shape(world, at, facing + turn * part as f32 / parts as f32).clear_on(grid))
    }

    /// Whether the unit, facing along the way from `from` to `to`, drives it clear of the blocked tiles of its nav
    /// grid until its front reaches `to`: its Silhouette at least every half of its shorter side along it. Where its
    /// centre gets to `to` is that waypoint's to check: its own corner's, or its goal's, planned for its box.
    fn line_clear(&self, world: &World, from: Vec2, to: Vec2) -> bool {
        let Some(grid) = world.grid else {
            return true;
        };
        let (way, half_length) = (to - from, length(world) * 0.5);
        if way.length() <= half_length {
            return true;
        }
        let way = way * (1.0 - half_length / way.length());
        let body = world.body();
        let spacing = body
            .oriented
            .map_or(body.half, |oriented| oriented.half)
            .min_element()
            .max(1.0);
        let parts = (way.length() / spacing).ceil() as u32;
        let facing = math::vector_angle(way);
        (1..=parts).all(|part| shape(world, from + way * (part as f32 / parts as f32), facing).clear_on(grid))
    }

    /// The tight-spot check (module docs) of the corner `corner` of a unit that comes to it from `from` and heads on
    /// for `target`, and the poses its manoeuvre search tried. Every corner fits backing up, a leg of the Reverse
    /// order's alone (`systems/controls/commands.md > Reverse`).
    pub(in crate::movement) fn tight(&self, world: &World, from: Vec2, corner: Vec2, target: Vec2) -> (Tight, u32) {
        let into = corner - from;
        if self.reverses || world.grid.is_none() || into == Vec2::ZERO {
            return (Tight::Fits, 0);
        }
        if self.corner_at(world, corner, into, target - corner) != Some(0.0) {
            return (Tight::Fits, 0);
        }
        // It comes to rest for its spin within a step of the corner, where it passes it (`Tracked::ahead`).
        let facing = math::vector_angle(into);
        let short_of = |by: f32| corner - into * (by.min(into.length()) / into.length());
        let spins = |at: Vec2| {
            let turn = math::wrap_angle(math::vector_angle(target - at) - facing);
            self.spin_fits(world, at, facing, turn)
        };
        if spins(corner) {
            return (
                if spins(short_of(self.top)) {
                    Tight::Fits
                } else {
                    Tight::Stop
                },
                0,
            );
        }
        let root = short_of(length(world));
        let searched = self.manoeuvre(world, root, facing, target);
        let tight = searched.waypoints.map_or(Tight::Closed, Tight::Manoeuvre);
        (tight, searched.nodes)
    }

    /// The manoeuvre search (module docs) of the unit whose World is `world`, at rest at `root` and facing `facing`,
    /// onto the way to `target`.
    pub(in crate::movement) fn manoeuvre(&self, world: &World, root: Vec2, facing: f32, target: Vec2) -> Searched {
        let (spin, top) = (self.rate(0.0), self.top);
        let none = |nodes| Searched { waypoints: None, nodes };
        let Some(grid) = world.grid else {
            return none(0);
        };
        if !(spin > 0.0 && top > 0.0) || !shape(world, root, facing).clear_on(grid) {
            return none(0);
        }
        let stop = [self.accel, self.decel]
            .iter()
            .map(|&rate| {
                if rate.is_finite() && rate > 0.0 {
                    top / rate
                } else {
                    0.0
                }
            })
            .sum::<f32>()
            * 0.5;
        let heading = |steps: i32| math::wrap_angle(facing + steps as f32 * SPIN_STEP);
        // The rest of the turn onto the way to `target`, and that way's length.
        let rest = |pos: Vec2, steps: i32| {
            let to = target - pos;
            (math::wrap_angle(math::vector_angle(to) - heading(steps)), to.length())
        };
        // The least time left: the rest of the turn, at a stop for each most a step of the search spins, and the way.
        let most = SPINS as f32 * SPIN_STEP;
        let estimate = |pos: Vec2, steps: i32| {
            let (turn, way) = rest(pos, steps);
            let stops = ((turn.abs() - STRAIGHT_RAD).max(0.0) / most).ceil();
            stops * stop + turn.abs() / spin + way / top
        };
        let key = |pos: Vec2, steps: i32| {
            let cell = DRIVES[0] * 0.5;
            let turns = (2.0 * PI / SPIN_STEP).round() as i32;
            (
                (pos.x / cell).round() as i32,
                (pos.y / cell).round() as i32,
                steps.rem_euclid(turns),
            )
        };
        let mut poses = vec![Pose {
            pos: root,
            steps: 0,
            from: 0,
            spun: false,
            time: 0.0,
        }];
        let mut seen = BTreeSet::from([key(root, 0)]);
        let mut open = BinaryHeap::from([Reverse((estimate(root, 0).to_bits(), 0_usize))]);
        while let Some(Reverse((_, at))) = open.pop() {
            let Pose { pos, steps, time, .. } = poses[at];
            let (turn, _) = rest(pos, steps);
            if (turn.abs() <= STRAIGHT_RAD || self.spin_fits(world, pos, heading(steps), turn))
                && self.line_clear(world, pos, target)
            {
                return Searched {
                    waypoints: Some(waypoints(&poses, at)),
                    nodes: poses.len() as u32,
                };
            }
            if poses.len() as u32 >= NODE_BUDGET {
                continue;
            }
            for spun in (0..=SPINS).flat_map(|spins| [spins, -spins]).skip(1) {
                // Each part of the spin is clear, so the larger spins the same way after a blocked one are skipped.
                let parts = (1..=spun.abs()).map(|part| heading(steps + part * spun.signum()));
                if !parts.into_iter().all(|turned| shape(world, pos, turned).clear_on(grid)) {
                    continue;
                }
                let (turned, ahead) = (steps + spun, math::facing_vector(heading(steps + spun)));
                let spin_time = if spun == 0 {
                    0.0
                } else {
                    spun.abs() as f32 * SPIN_STEP / spin + stop
                };
                let drives = core::iter::once(0.0)
                    .filter(|_| spun != 0)
                    .chain(DRIVES.iter().copied());
                for drive in drives {
                    let to = pos + ahead * drive;
                    if drive > 0.0 && !shape(world, to, heading(turned)).clear_on(grid) {
                        break;
                    }
                    if poses.len() as u32 >= NODE_BUDGET || !seen.insert(key(to, turned)) {
                        continue;
                    }
                    let time = time + spin_time + drive / top;
                    open.push(Reverse(((time + estimate(to, turned)).to_bits(), poses.len())));
                    poses.push(Pose {
                        pos: to,
                        steps: turned,
                        from: at,
                        spun: spun != 0,
                        time,
                    });
                }
            }
        }
        none(poses.len() as u32)
    }

    /// The tight-spot check (module docs) of the corners of `path` from its waypoint `next` on, the unit coming to
    /// that one from `from`: forwards, each corner from the way the unit comes to it, from a manoeuvre's last waypoint
    /// after one, up to the first closed.
    pub(in crate::movement) fn tight_spots(&self, world: &World, path: &[Vec2], next: usize, from: Vec2) -> Spots {
        let mut spots = Spots::default();
        let mut from = from;
        for k in next..path.len().saturating_sub(1) {
            let (tight, nodes) = self.tight(world, from, path[k], path[k + 1]);
            if matches!(tight, Tight::Manoeuvre(_) | Tight::Closed) {
                spots.searches.push((tight != Tight::Closed, nodes));
            }
            from = path[k];
            match tight {
                Tight::Fits => {}
                Tight::Stop => spots.manoeuvres.push((k, vec![path[k]])),
                Tight::Manoeuvre(waypoints) => {
                    from = *waypoints.last().expect("a manoeuvre stops at least once");
                    spots.manoeuvres.push((k, waypoints));
                }
                Tight::Closed => {
                    spots.closed = Some(k);
                    break;
                }
            }
        }
        spots
    }
}

/// The tight spots of a path ([`Tracked::tight_spots`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::movement) struct Spots {
    /// The manoeuvres, each with the index of the corner it stands in for, in order; a stop at the corner itself
    /// ([`Tight::Stop`]) is one of a single waypoint, the corner.
    pub manoeuvres: Vec<(usize, Vec<Vec2>)>,
    /// The index of the first corner closed, if one is; the corners after it are not checked.
    pub closed: Option<usize>,
    /// The manoeuvre searches: whether each found one, and the poses it tried.
    pub searches: Vec<(bool, u32)>,
}

/// The waypoints of the manoeuvre that ends at `poses[end]` (module docs): where it spins, each once, then that pose.
fn waypoints(poses: &[Pose], end: usize) -> Vec<Vec2> {
    let mut chain = vec![end];
    while let Some(&at) = chain.last()
        && at != 0
    {
        chain.push(poses[at].from);
    }
    chain.reverse();
    let mut waypoints: Vec<Vec2> = Vec::new();
    for &at in &chain[1..] {
        let stop = poses[poses[at].from].pos;
        if poses[at].spun && waypoints.last() != Some(&stop) {
            waypoints.push(stop);
        }
    }
    if waypoints.last() != Some(&poses[end].pos) {
        waypoints.push(poses[end].pos);
    }
    waypoints
}

/// The first corner of `path`, a path just planned for the tracked unit `o` on `grid` from its first point, that the
/// tight-spot check closes to it (module docs, [`Tracked::tight_spots`]): its index. `None` where none is, and for a
/// unit of any other movement model or on a leg of the Reverse order.
pub(crate) fn tight_route(o: &Object, research: Research, grid: &NavGrid, path: &[Vec2]) -> Option<usize> {
    let mut slot = None;
    let (unit, movement, half) = scratch::unit_of(o, research, &mut slot)?;
    let mover = o.mover.as_ref()?;
    let tracked = Tracked::of(movement, mover)?;
    let body = scratch::body_of(o, mover, movement, half);
    let (mut lanes, mut counters) = (Vec::new(), MoveCounters::default());
    let world = World {
        grid: Some(grid),
        layer: None,
        bodies: core::slice::from_ref(&body),
        me: 0,
        contact: unit.base_def().contact_step,
        door: None,
        lanes: &mut lanes,
        counters: &mut counters,
        mine: body,
    };
    let start = *path.first()?;
    tracked.tight_spots(&world, path, 1, start).closed
}

/// Splices the manoeuvres `manoeuvres` ([`Tracked::tight_spots`], by the index of the corner each stands in for, in
/// order) into `mover`'s path in place of their corners, and returns the indices of their waypoints in it.
pub(in crate::movement) fn splice(mover: &mut Mover, manoeuvres: Vec<(usize, Vec<Vec2>)>) -> Vec<usize> {
    let mut stops = Vec::new();
    let mut shift = 0;
    for (corner, waypoints) in manoeuvres {
        let (at, given) = (corner + shift, waypoints.len());
        mover.path.splice(at..=at, waypoints);
        if usize::from(mover.detour_end) > at {
            mover.detour_end += (given - 1) as u16;
        }
        stops.extend(at..at + given);
        shift += given - 1;
    }
    stops
}

#[cfg(test)]
mod tests;
