//! Phase 5c (`docs/movement.md > 4`, `docs/movement.md > 5.5`): the staggered path checks, then the tick's path
//! requests. Every unit plans on what its owner knows (`systems/controls/behaviors.md > PathKnowledge`,
//! [`super::knowledge`]).

use std::collections::BTreeMap;

use glam::Vec2;

use super::NavState;
use super::checks::{Deviation, WayBack, chase_check, deviation_check, staggered_check};
use super::knowledge::PathKnowledge;
use crate::augmentation::Research;
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::map::Map;
use crate::movement::Deviations;
use crate::mover::{MoveGoal, MoveStatus, PathState};
use crate::nav::{self, NavGrid, PathFail, PathRequest, Search};
use crate::object::Object;
use crate::production::ExitDoor;
use crate::ruleset::rules;
use crate::shape::Shape;
use crate::units::Tick;

/// Where the object a unit heads for was when its path was planned, else `goal`.
fn planned_goal_of_direct(aimed_at: &[(ObjectId, Vec2)], id: ObjectId, goal: Vec2) -> Vec2 {
    aimed_at
        .binary_search_by_key(&id, |&(chaser, _)| chaser)
        .map_or(goal, |i| aimed_at[i].1)
}

/// `core/entities.md > Structure Type > Exit Doorway`: where the path of unit `o` starts if it
/// is still in the exit doorway of the building that released it (`Mover::exit`): the first of the doorway's ways
/// out (`Doorway::ways_out`: straight out, then in front of each tile of the exit side) where its box is clear on
/// the grid it plans on. Out of a portal's energy doorway, the one way out: where its
/// walk along its heading (`Mover::exit_heading`) comes clear of the footprint (`EnergyDoorway::outside`). `None`
/// for any other unit, and for one with no way out that its owner knows of: its request then fails like any from a
/// blocked tile, and the unit waits in the doorway (`movement::doorway::leave`, `movement::doorway::emerge`).
fn doorway_start(
    state: &NavState,
    objects: &BTreeMap<ObjectId, Object>,
    o: &Object,
    class: nav::NavClass,
    size: u8,
    half: Vec2,
) -> Option<Vec2> {
    let mover = o.mover.as_ref()?;
    let building = objects.get(&mover.exit?)?;
    let clear = |way: Vec2| {
        state
            .plan_grid(o.owner, class, size, way)
            .is_some_and(|(_, grid)| nav::box_clear(grid, half, way))
    };
    match ExitDoor::of(building).filter(|door| door.holds(o.pos, half))? {
        ExitDoor::Side(door) => door.ways_out(o.pos, half).into_iter().find(|&way| clear(way)),
        ExitDoor::Centre(portal) => {
            let heading = portal.heading_of(o.pos, mover.exit_heading);
            Some(portal.outside(o.pos, heading, half)).filter(|&way| clear(way))
        }
    }
}

/// How a wanted path turned out without a search.
enum Direct {
    /// Nothing to plan: the goal is gone.
    NoGoal,
    /// The goal object no longer exists.
    TargetLost,
    /// Air units fly straight.
    Straight { path: Vec<Vec2>, goal: Vec2 },
}

/// `systems/units.md > SpeedTurnRadiusMovement` (Tracked pathfinding approach): at most this many corners a path
/// search closes to a tracked unit before it stops short (a technical bound on its searches).
const MAX_CLOSED: usize = 8;

/// The path `path`, just planned on `grid` for the request `request` of unit `o`, its corners checked where `o` is a
/// tracked unit (`movement::tight_route`; `systems/units.md > SpeedTurnRadiusMovement`, Tracked pathfinding approach):
/// a corner closed to it has the tile it is anchored on there avoided (`NavGrid::tile_of`), as the request's own avoid
/// tiles are, and its route is searched again, at most [`MAX_CLOSED`] times. With no route left, or none that avoids
/// each corner closed but the start's or the goal's tile, the first path stops short of its first closed corner: it
/// ends a Silhouette's length short of it, measured back along the path, or where it began. A corner is never the
/// path's end: a unit is sent where it can't turn out forwards when that is where it was told to go.
fn tight_checked(
    o: &Object,
    research: Research,
    grid: &NavGrid,
    search: &mut Search,
    request: &PathRequest,
    path: Vec<Vec2>,
) -> Vec<Vec2> {
    let Some(first) = crate::movement::tight_route(o, research, grid, &path) else {
        return path;
    };
    let mut avoid = request.avoid.clone();
    let anchor = |at: Vec2| grid.tile_of(at);
    let (mut corner, mut ends) = (path[first], [request.start, path[path.len() - 1]].map(anchor));
    for _ in 0..MAX_CLOSED {
        let tile = anchor(corner);
        if ends.contains(&tile) || avoid.contains(&tile) {
            break;
        }
        avoid.push(tile);
        let Ok(found) = nav::find_path(grid, search, request.half, request.start, request.goal, &avoid) else {
            break;
        };
        match crate::movement::tight_route(o, research, grid, &found.waypoints) {
            None => return found.waypoints,
            Some(closed) => {
                corner = found.waypoints[closed];
                ends[1] = anchor(found.waypoints[found.waypoints.len() - 1]);
            }
        }
    }
    // No route left: it stops a Silhouette's length short of the closed corner, measured back along its path.
    let mut left = o.def().silhouette().map_or(0.0, |silhouette| silhouette.max_element());
    let mut short = path[..=first].to_vec();
    while let [.., before, end] = short[..] {
        let leg = end.distance(before);
        if leg > left {
            short.pop();
            short.push(end + (before - end) * (left / leg));
            break;
        }
        left -= leg;
        short.pop();
    }
    short
}

/// Whether `count` is a multiple of `period` (`count % period == 0`; with a `period` of 0, whether `count` is 0): by a
/// mask when `period` is a power of two, as the built-in rules' are, rather than a division for every unit.
#[inline]
fn one_in(count: Tick, period: Tick) -> bool {
    match period.is_power_of_two() {
        true => count & (period - 1) == 0,
        false => count.is_multiple_of(period),
    }
}

/// Phase 5c (`docs/movement.md > 4`, `docs/movement.md > 5.5`): run the staggered path checks ([`staggered_check`]),
/// then serve the units' path requests in `(since, id)` order within `tuning::paths::Paths::path_budget`, units of one
/// order group sharing a field. Units before `first_new` only. A unit that can't get a path fails its move
/// (`SimEvent::MoveFailed`).
///
/// **Whose grids** (`systems/controls/behaviors.md > PathKnowledge`): each unit's checks and plans run on its
/// owner's known grids (`NavState::plan_grid`), and its path notes the version of that knowledge
/// (`PlayerKnowledge::version`), so the owner seeing something new on the way sends the unit's next check along
/// its path. A unit without an owner plans on the true grids, by `nav_version`.
///
/// **Object goals** (`MoveGoal::Object`): the path is planned to the point nearest the object's centre that the
/// unit can stand on (`nav::reachable_point_from`: right at the wall of a structure or map resource, which blocks its
/// own tiles; of the points equally near, the one nearest where the path starts; for a box over a tile wide, the
/// centre of the tile nearest the point of the object nearest where the path starts), and `Mover::planned_target`
/// notes where the object was. [`chase_check`] keeps the path up to date as the object moves. An object is where it
/// counts as being on `map` (`Object::map_pos`): a Glider past the map's edge at the nearest edge tile.
#[expect(
    clippy::too_many_arguments,
    reason = "phase 5c's state, in the parts of the sim it reads and writes"
)]
pub(crate) fn serve(
    state: &mut NavState,
    map: &Map,
    objects: &mut BTreeMap<ObjectId, Object>,
    first_new: ObjectId,
    knowledge: &PathKnowledge,
    nav_version: u32,
    tick: Tick,
    events: &mut Vec<SimEvent>,
    research: Research,
) {
    let tuning_movement = &rules().tuning.movement;
    let tuning_paths = &rules().tuning.paths;
    let version_of = |owner: Option<PlayerId>| {
        owner
            .and_then(|player| knowledge.version(player))
            .unwrap_or(nav_version)
    };
    let staggered = |id: ObjectId| one_in(tick.wrapping_add(id.0), tuning_movement.stagger);
    // Where the objects being chased are now, by chaser, in id order.
    let chased: Vec<(ObjectId, Vec2)> = objects
        .range(..first_new)
        .filter_map(|(_, o)| {
            let mover = o.mover.as_ref().filter(|m| m.path_state == PathState::Ready)?;
            let MoveGoal::Object { id, .. } = mover.goal else {
                return None;
            };
            Some((o.id, objects.get(&id).filter(|_| staggered(o.id))?.map_pos(map)))
        })
        .collect();
    let mut deviated = Deviations::default();
    // Out of the state while the loop reads its grids, for the units' ways back to their routes
    // (`checks::deviation_check`); back before the requests below are served.
    let mut search = std::mem::take(&mut state.search);
    for o in objects.range_mut(..first_new).map(|(_, o)| o) {
        let Some(mover) = &mut o.mover else {
            continue;
        };
        if mover.path_state != PathState::Ready {
            continue;
        }
        let def = o.kind.def();
        let grid = def.unit.as_ref().zip(def.silhouette()).and_then(|(unit, silhouette)| {
            let class = unit.nav_class()?;
            let (_, grid) = state.plan_grid(o.owner, class, nav::size_class(silhouette), o.pos)?;
            Some((grid, silhouette / 2.0))
        });
        // Every tick, before the requests below are served, so that a new path it asks for comes in this tick. Air
        // units have no grid: their path is the one leg from where they were to their goal (`Direct::Straight`), and a
        // new one would head where they head already. A unit still in an exit doorway stands on its building's tiles,
        // which no line leaves (`nav::los`): it walks out by its own rule (`movement::doorway`).
        if let (Some((grid, half)), Some(unit)) = (grid, &def.unit)
            && mover.exit.is_none()
        {
            // Every unit plans its way back to its route by its own planner, walkers and vehicles alike.
            let back = WayBack {
                search: &mut search,
                half,
            };
            let model = unit.movement.model() as usize;
            match deviation_check(grid, o.pos, mover, tick, back) {
                Deviation::Within => {}
                Deviation::Rejoins => deviated.rejoins[model] += 1,
                Deviation::Far => deviated.repaths_far[model] += 1,
                Deviation::LineCut => deviated.repaths_line_cut[model] += 1,
            }
            if mover.path_state != PathState::Ready {
                continue;
            }
        }
        if !staggered(o.id) {
            continue;
        }
        if let Ok(i) = chased.binary_search_by_key(&o.id, |&(chaser, _)| chaser) {
            let half = def.half_extents().unwrap_or(Vec2::ZERO);
            let due = one_in(tick.wrapping_add(o.id.0), tuning_paths.chase_replan_ticks);
            chase_check(grid.map(|(grid, _)| grid), o.pos, half, mover, chased[i].1, due, tick);
            if mover.path_state != PathState::Ready {
                continue;
            }
        }
        let version = version_of(o.owner);
        match grid {
            Some((grid, half)) => staggered_check(grid, o.pos, half, mover, version, tick),
            // Air units fly straight: nothing on the ground changes their path.
            None => mover.nav_version = version,
        }
    }
    state.search = search;
    state.moves.note_deviations(deviated);

    let mut requests: Vec<PathRequest> = Vec::new();
    // The set of grids each request plans on (`super::navs`).
    let mut on: Vec<usize> = Vec::new();
    let mut direct: Vec<(ObjectId, Direct)> = Vec::new();
    // For the units heading for an object: where it is now, in id order.
    let mut aimed_at: Vec<(ObjectId, Vec2)> = Vec::new();
    for o in objects.range(..first_new).map(|(_, o)| o) {
        let Some(mover) = &o.mover else {
            continue;
        };
        let PathState::Wanted { since, group } = mover.path_state else {
            continue;
        };
        let def = o.def();
        let (Some(unit), Some(silhouette)) = (&def.unit, def.silhouette()) else {
            continue;
        };
        let class = unit.nav_class();
        let size = nav::size_class(silhouette);
        // A unit still in the exit doorway of the building that released it stands on that building's tiles, which no
        // path starts from: its path starts where it comes out.
        let start = class
            .and_then(|class| doorway_start(state, objects, o, class, size, silhouette / 2.0))
            .unwrap_or(o.pos);
        let plan = class.and_then(|class| state.plan_grid(o.owner, class, size, start));
        let goal = match mover.goal {
            MoveGoal::None => {
                direct.push((o.id, Direct::NoGoal));
                continue;
            }
            MoveGoal::Point(p) => p,
            MoveGoal::Object { id, .. } => match objects.get(&id) {
                Some(target) => {
                    let at = target.map_pos(map);
                    aimed_at.push((o.id, at));
                    // The point by it the unit can stand on: a structure's own tiles are blocked.
                    plan.and_then(|(_, grid)| {
                        let component = nav::plan_start(grid, start, &mover.avoid_tiles)?.component;
                        let aim = Shape::on_map(target, map).nearest_point(start);
                        nav::reachable_point_from(grid, component, silhouette / 2.0, at, start, aim)
                    })
                    .unwrap_or(at)
                }
                None => {
                    direct.push((o.id, Direct::TargetLost));
                    continue;
                }
            },
        };
        match class {
            Some(class) => {
                requests.push(PathRequest {
                    id: o.id,
                    since,
                    class,
                    size,
                    half: silhouette / 2.0,
                    start,
                    goal,
                    group,
                    avoid: mover.avoid_tiles.clone(),
                });
                // Without a grid of its class the request fails on any set (`PathFail::NoGrid`).
                on.push(plan.map_or(0, |(index, _)| index));
            }
            // A HoverCraft's path ends at the nearest point at which its box lies on the map (`Map::clamp_box`), as a
            // ground unit's ends at the nearest point it can reach: its own move is held there, so it lands on that end
            // and arrives. A Glider may fly past the edge.
            None => {
                let end = match unit.glides() {
                    true => goal,
                    false => map.clamp_box(goal, silhouette / 2.0),
                };
                direct.push((
                    o.id,
                    Direct::Straight {
                        path: vec![o.pos, end],
                        goal,
                    },
                ))
            }
        }
    }

    let navs = super::navs(&state.nav, &state.known);
    let output = nav::serve_on(&navs, &on, &mut state.search, &requests, tuning_paths.path_budget);
    state.counters = output.counters;
    // `requests` is in id order. A path to an object notes where the object was, not the point beside it.
    let planned_goal = |id: ObjectId| {
        if let Ok(i) = aimed_at.binary_search_by_key(&id, |&(chaser, _)| chaser) {
            return aimed_at[i].1;
        }
        let i = requests
            .binary_search_by_key(&id, |r| r.id)
            .expect("served ids were requested");
        requests[i].goal
    };
    for served in output.served {
        let Some(o) = objects.get_mut(&served.id) else {
            continue;
        };
        let version = version_of(o.owner);
        // A tracked unit's corners checked with its Silhouette, a closed one searched round.
        let checked = served.result.map(|path| {
            let at = requests
                .binary_search_by_key(&served.id, |r| r.id)
                .expect("served ids were requested");
            let request = &requests[at];
            match super::grids::grid_of(navs[on[at]], request.class, request.size) {
                Some(grid) => tight_checked(o, research, grid, &mut state.search, request, path.waypoints),
                None => path.waypoints,
            }
        });
        let Some(mover) = o.mover.as_mut() else {
            continue;
        };
        match checked {
            Ok(waypoints) => {
                mover.follow(waypoints, planned_goal(served.id), version);
                // The path of a unit in a doorway starts outside it: the unit heads for that start first.
                if mover.exit.is_some() {
                    mover.next = 0;
                    mover.leg_start = o.pos;
                }
            }
            // `docs/movement.md > 5.3`: the avoid tiles cut every route. Tiles are coarse next to units, so that
            // doesn't prove there is no way: the unit drops them and plans again in the next tick.
            Err(PathFail::Avoided) if !mover.avoid_tiles.is_empty() => {
                mover.avoid_tiles.clear();
                mover.repath(tick);
            }
            // No path at all: the unit stands on a blocked tile, or has no grid.
            // `systems/controls/command_behaviors.md > MovingToLocation > Failure`.
            Err(_) => {
                mover.finish(MoveStatus::Failed);
                events.push(SimEvent::MoveFailed { unit: served.id });
            }
        }
    }
    for (id, outcome) in direct {
        let Some(o) = objects.get_mut(&id) else {
            continue;
        };
        let version = version_of(o.owner);
        let Some(mover) = o.mover.as_mut() else {
            continue;
        };
        match outcome {
            Direct::NoGoal => mover.path_state = PathState::None,
            Direct::TargetLost => mover.finish(MoveStatus::TargetLost),
            Direct::Straight { path, goal } => mover.follow(path, planned_goal_of_direct(&aimed_at, id, goal), version),
        }
    }
}
