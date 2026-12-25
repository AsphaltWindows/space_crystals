//! The creeping turn in a vehicle's plan — `systems/controls/command_behaviors.md > MovingToLocation > Failure`
//! (Stuck), `systems/units.md > UnitCollision > Collision Response (Un-sticking)`; `docs/movement.md > 6.11`,
//! `docs/movement.md > 6.12`.
//!
//! A wheeled or tracked unit at rest whose leg starts pressed against terrain or a structure, so that its turn onto the
//! leg isn't clear (`super::turns::first`), gets its slow turn along what it is pressed against in its plan ([`plan`]),
//! rather than meeting it as a reaction: the waypoints the creep takes it along, the first of its turn's
//! (`Mover::creep_end`), then the rest of its turn and its leg, planned as any are. Following them is progress, at the
//! creep's pace (`super::stuck`).
//!
//! - **The creep** ([`tick`]) is the collision response's, run tick by tick through the code that makes it, on the
//!   tiles alone (units are the collision's to meet, as for every arc: `super::turns::arc_clear`). A wheeled unit
//!   goes at the un-sticking creep's speed (`super::creep_speed`; in its first tick, at the speed it sets off at from
//!   rest), restarting at it while pressed and held to it while free, as on the creep it drives no faster
//!   (`super::follow`); it turns towards the waypoint its turn ends heading for by that speed over its turning radius,
//!   and steps along its heading. A tracked unit spins towards it. A turn cut short is made as far as a push clear
//!   frees it, the least push in any direction, back off what it is pressed against too (`World::push_clear_turn`: a
//!   few su at most, the turn's correction, not travel; `systems/units.md > UnitCollision > Collision Response
//!   (Un-sticking)`), as the models make it (`super::wheeled`, `super::tracked`): the creep counts on the push, so
//!   a vehicle whose nose is on a wall turns until it faces away from it. A step's blocked part is dropped
//!   (`World::shuffle`). A forward leg's creep never drives
//!   backwards, its step's part against its leg's travel dropped (`super::scraped`): no vehicle drives backwards by
//!   itself (`systems/controls/commands.md > Reverse`). A leg of the Reverse order creeps backwards, by its law in
//!   reverse (`systems/controls/command_behaviors.md > ReversingToLocation`): its back turns towards that waypoint, a
//!   wheeled unit steps against its heading, and its push may go forwards.
//! - **Its waypoints** are where the creep takes it, one each time it has gone the creep's step from the last, and
//!   one where it ends.
//! - **Its end** is the first place from which the rest of its turn is clear of the tiles ([`rest`]). Short of what
//!   cuts its turn, its first ticks take it there at its pace. A creep that gets nowhere in a tick, or would turn the
//!   unit round once without an end, is none: the unit meets what it is pressed against as any unit does, falls behind
//!   its plan, and its repaths plan again from where it stands.
//!
//! On the creep the unit steers for the waypoint its turn ends heading for, as the planning pass does, no faster than
//! the creep's step (`super::follow`): it passes the creep's waypoints as it reaches them, and where the creep ends,
//! from where it stands, the rest of its turn is planned again from there ([`follow`]), the same waypoints for a unit
//! that followed its plan.

use glam::Vec2;

use super::MoveCounters;
use super::collide::World;
use super::model::Model;
use super::turns::{self, Tried};
use crate::math::{self, PI, TAU};
use crate::mover::Mover;

/// The creep of a unit whose model is `model` and whose Silhouette's corners lie `reach` from its centre: its step,
/// space units a tick, and the turn it makes in a tick, radians: a wheeled unit's speed over its turning radius
/// (`systems/units.md > UnitCollision > Collision Response (Un-sticking)`), a tracked unit's spin as far as a push
/// clear by its step frees it, that step over `reach` where a corner sweeps square to what it meets
/// (`docs/movement.md > 6.12`). `None` for DragMovement.
pub(super) fn pace(model: &Model, reach: f32) -> Option<(f32, f32)> {
    match model {
        Model::Wheeled(wheeled) => {
            let (_, step) = wheeled.restarts();
            let (_, radius) = wheeled.arc(0.0);
            Some((step, step / radius))
        }
        Model::Tracked(tracked) => {
            let step = tracked.creep();
            Some((step, step / reach))
        }
        Model::Drag(_) => None,
    }
}

/// The half diagonal of the Silhouette of the unit whose World is `world`: how far its corners lie from its centre.
pub(super) fn reach(world: &World) -> f32 {
    let body = world.body();
    body.oriented.map_or(body.half, |oriented| oriented.half).length()
}

/// The rest of the turn of a unit whose model is `model`, at rest at `pos` and facing `facing`, onto the way to
/// `target`, where it is clear from there: the waypoints along a wheeled unit's arc (`super::turns`; none where it
/// heads for `target` already, or `target` lies inside its turning circle); none for a tracked unit whose spin at rest
/// sweeps no blocked tile of its nav grid (`turns::arc_clear`, on no radius), or whose corner choice drives off on an
/// arc (`Tracked::corner_speed`). `None` where it isn't clear.
pub(super) fn rest(model: &Model, world: &World, pos: Vec2, facing: f32, target: Vec2) -> Option<Vec<Vec2>> {
    match model {
        Model::Wheeled(_) => match turns::arc_towards(model, world, pos, facing, Vec2::ZERO, target) {
            Ok(arc) => Some(arc.waypoints(target)),
            Err(Tried::Blocked) => None,
            Err(_) => Some(Vec::new()),
        },
        Model::Tracked(tracked) => {
            let travel = tracked.travel(facing);
            // From the way it drives: behind it, backing up.
            let heading = if tracked.reverses() { facing + PI } else { facing };
            let turn = math::wrap_angle(math::vector_angle(target - pos) - heading);
            let clear = turn.abs() <= turns::STRAIGHT_RAD
                || tracked.corner_speed(world, pos, facing, travel, turn, 0.0) > 0.0
                || turns::arc_clear(world, pos, facing, travel, turn, 0.0);
            clear.then(Vec::new)
        }
        Model::Drag(_) => Some(Vec::new()),
    }
}

/// One tick of the creep (module docs) of a unit whose model is `model`, at `pos` and facing `facing`, towards
/// `target`, at `speed`: where it ends and the heading it reached. `touched` is scratch.
fn tick(
    model: &Model,
    world: &mut World,
    (pos, facing): (Vec2, f32),
    target: Vec2,
    speed: f32,
    touched: &mut Vec<usize>,
) -> (Vec2, f32) {
    let start = facing;
    let mut facing = facing;
    // It heads for `target`, its back towards it on a leg driven backwards.
    let toward = if model.reverses() { pos - target } else { target - pos };
    let wanted = math::wrap_angle(math::vector_angle(toward));
    match model {
        Model::Wheeled(wheeled) => {
            let (travel, radius) = wheeled.arc(start);
            math::turn_toward(&mut facing, wanted, speed / radius);
            let turned = world.turn(pos, start, facing);
            let mut set_off = pos;
            if turned.cut {
                match world.push_clear_turn(pos, start, facing, travel, f32::INFINITY, speed) {
                    Some((reached, at)) => (facing, set_off) = (reached, at),
                    None => facing = turned.facing,
                }
            }
            let angle = math::wrap_angle(facing - start);
            let (along, _) = wheeled.arc(start + angle * 0.5);
            let velocity = along * speed;
            touched.clear();
            let at = world.shuffle(set_off, velocity, touched);
            (at, facing)
        }
        Model::Tracked(tracked) => {
            math::turn_toward(&mut facing, wanted, tracked.rate(0.0));
            let turned = world.turn(pos, start, facing);
            if !turned.cut {
                return (pos, facing);
            }
            let (most, travel) = (tracked.creep(), tracked.travel(start));
            if let Some((reached, at)) = world.push_clear_turn(pos, start, facing, travel, most, most) {
                return (at, reached);
            }
            // As `Tracked::spin`: the creep's step towards its way, its part against its travel dropped, as far as its
            // Silhouette lies free where the spin stopped, never sliding backwards (`super::scrape`).
            let step = super::scraped((target - pos).normalize_or_zero(), travel) * most;
            (super::scrape(world, pos, step, travel, touched), turned.facing)
        }
        Model::Drag(_) => (pos, facing),
    }
}

/// The creep of a unit's plan ([`plan`]).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Planned {
    /// The waypoints along what it is pressed against, the last where the creep ends.
    pub waypoints: Vec<Vec2>,
    /// The waypoints of the rest of its turn from there ([`rest`]): none where it heads for its waypoint already, the
    /// waypoint lies inside its turning circle, or a tracked unit's spin is clear.
    pub rest: Vec<Vec2>,
}

/// The creeping turn (module docs) of a unit whose model is `model`, at rest at `pos` and facing `facing`, whose turn
/// onto the way to `target` isn't clear from there: its waypoints and the rest of its turn. `None` where its turn is
/// clear of the tiles (units alone in its way are the steering's to meet), a tick gets nowhere, or no end comes within
/// a whole turn at the creep's pace.
pub(super) fn plan(model: &Model, world: &World, pos: Vec2, facing: f32, target: Vec2) -> Option<Planned> {
    let (step, turn) = pace(model, reach(world))?;
    if !(step > 0.0 && turn > 0.0) {
        return None;
    }
    on_tiles(world, |tiles| {
        if rest(model, tiles, pos, facing, target).is_some() {
            return None;
        }
        let mut speed = match model {
            Model::Wheeled(wheeled) => wheeled.restarts().0,
            _ => step,
        };
        let touched = &mut Vec::new();
        let (mut at, mut heading, mut last) = (pos, facing, pos);
        let mut waypoints = Vec::new();
        for _ in 0..(TAU / turn).ceil() as u32 {
            let (to, reached) = tick(model, tiles, (at, heading), target, speed, touched);
            if to == at && reached == heading {
                return None;
            }
            (at, heading, speed) = (to, reached, step);
            let end = rest(model, tiles, at, heading, target);
            if (at.distance(last) >= step || end.is_some()) && at != last {
                waypoints.push(at);
                last = at;
            }
            if let Some(rest) = end {
                return (!waypoints.is_empty()).then_some(Planned { waypoints, rest });
            }
        }
        None
    })
}

/// What `f` makes of the World of a unit, `world`, on the tiles alone: without its layer's units, with scratch and
/// counters of its own (the tick's count the moves the unit makes, `MoveCounters`).
fn on_tiles<R>(world: &World, f: impl FnOnce(&mut World) -> R) -> R {
    let (mut lanes, mut counters) = (Vec::new(), MoveCounters::default());
    f(&mut World {
        grid: world.grid,
        layer: None,
        bodies: world.bodies,
        me: world.me,
        contact: world.contact,
        door: world.door,
        lanes: &mut lanes,
        counters: &mut counters,
        mine: world.mine,
    })
}

/// A unit on the creeping turn of its plan (`Mover::creep_end`), at `pos` and facing `facing` as its tick begins, its
/// model `model`, the creep's step `step` (module docs). Where the creep ends, the rest of its turn clear of the tiles,
/// that rest is planned again from where it stands ([`rest`]) in place of the rest its plan had, and it passes the
/// creep's waypoints left; else it passes those it has reached, within `step`, but the last. Returns whether it is
/// still on the creep.
pub(super) fn follow(
    pos: Vec2,
    facing: f32,
    mover: &mut Mover,
    model: Option<&Model>,
    world: &World,
    step: f32,
) -> bool {
    let (end, turn_end) = (usize::from(mover.creep_end), usize::from(mover.turn_end));
    let (Some(model), Some(&target)) = (model, mover.path.get(turn_end)) else {
        mover.creep_end = 0;
        return false;
    };
    if let Some(waypoints) = on_tiles(world, |tiles| rest(model, tiles, pos, facing, target)) {
        let given = waypoints.len();
        mover.path.splice(end..turn_end, waypoints);
        let detour_end = usize::from(mover.detour_end);
        if detour_end > end {
            mover.detour_end = (detour_end - (turn_end - end) + given) as u16;
        }
        mover.turn_end = (end + given) as u16;
        mover.next = end as u16;
        mover.creep_end = 0;
        super::tracked::plan::spliced(model, world, mover, end, turn_end - end, given);
        mover.leg_start = pos;
        return false;
    }
    while usize::from(mover.next) + 1 < end && pos.distance(mover.path[usize::from(mover.next)]) <= step {
        mover.next += 1;
        mover.leg_start = pos;
    }
    true
}

#[cfg(test)]
mod tests;
