//! Waypoints through a wheeled or tracked unit's turns (`systems/controls/command_behaviors.md > MovingToLocation >
//! Algorithm`, step 4: each locomotion type's own pathing; `docs/movement.md > 5.6`). Where its path turns at a
//! waypoint, the unit begins its turn where its steering would ([`due`], [`begin`]), and a leg handed it begins with
//! the turn from the way it faces onto it ([`first`]). It drives an arc of its turning, from where it is and the way
//! it heads until it heads for the waypoint after the turn ([`Arc`]), and waypoints along that arc go into its own path
//! in place of the corner's: its legs follow the arc, so that its own turning never takes it off its route, and the
//! deviation check meets only what it didn't plan (`paths::checks`). So every corner is met alike, one it planned, a
//! way's, a rejoin's or a group member's, and the path searches plan as ever.
//!
//! - **The arc**: a wheeled unit's turning circle (`systems/units.md > FixedTurnRadiusMovement`), begun
//!   [`Wheeled::turn_in`] before the corner so that the circle meets both legs, a quarter turn's on a turn over 90°; a
//!   tracked unit's where it stops braking for the corner, at the speed of that tick's step, the speed it has or
//!   braking towards its corner choice (`Tracked::arc`, `Tracked::corner_speed`; `systems/units.md >
//!   SpeedTurnRadiusMovement`), on which it goes no faster (`Tracked::keeps`); none for a stop and spin, which keeps it
//!   on its route, nor from rest going forwards, where it spins first. From rest backing up, where its corner choice
//!   backs as it turns, the arc of that choice's speed, which it gathers on the arc's waypoints (`Mover::turn_speed`).
//! - **Clear**: the unit's Silhouette meets no blocked tile of its nav grid along the arc ([`arc_clear`], the corner
//!   choice's own test), nor its box along the line from the arc's end to the waypoint after it. A unit whose arc
//!   isn't clear tries again from where it is in each later tick up to the corner: begun nearer a convex corner, the
//!   arc swings wide of what lies on its inside. With no clear arc by the corner, the corner stays as it is: the unit
//!   drives it as any waypoint, and rejoins its route or plans a new one if its turn takes it off.
//! - **The spacing**: each chord between two of its waypoints, the first from where the turn begins, strays from the
//!   arc by at most `Movement::turn_sagitta_su`: on a radius `r` the arc between two turns by at most
//!   `2 × acos(1 − sagitta ÷ r)`, the turns between them even. The last is where the unit heads for the waypoint after
//!   the turn.
//! - **Kept by the steering**: they lie on the arc the unit drives. The wheeled steering takes one for a point inside
//!   its turning circle only where it lies inside it by more than `Movement::turn_margin_su` (`Wheeled::inside`), so
//!   that a rounding never has it pass one by and steer straight on. The unit passes one within two steps, not one
//!   (`movement::follow`): heading straight for it from nearer, it would turn by less than its tick's turn and fall
//!   behind the arc.
//! - **Backing up**, on a leg of the Reverse order (`Mover::reverses`; `systems/controls/commands.md > Reverse`,
//!   `systems/controls/command_behaviors.md > ReversingToLocation`): the same plan for the unit driven backwards the
//!   whole way, by its own law in reverse. Its arcs set off along the way it drives, behind it, on its turning circle
//!   or at the speeds of its corner choice backing up, up to ReverseMaxSpeed (`Wheeled::arc`, `Tracked::arc`); its
//!   Silhouette turns as far as its back does; a creep of its plan backs along what it is pressed against
//!   (`super::creep`). A forward leg plans no part driven backwards, nor a leg of the Reverse order one driven forwards
//!   (a turn's backing off, its correction and not travel, goes the way the unit came).
//!
//! The waypoints before `Mover::turn_end` are the turn's: the unit begins no other turn before it, the staggered check
//! doesn't steer across them (`paths::checks`), and a chase counts them as the one corner they replace, or as none on
//! a turn onto a leg (`Mover::planned_left`).
//! A wheeled unit's turn at a corner heads past the waypoints after it that lie inside its turning circle, its goal
//! aside, which its steering would pass (`movement::follow`; not on a way its behaviour handed it): it heads for the
//! first one beyond them, and its arc stands in for them as well, so that a double corner closer than its circle is
//! one turn. A turn the unit's steering can't drive forwards, to its goal inside its turning circle or onto a leg whose
//! waypoint lies inside it, gets none: the steering's forward loop or its pass of such a waypoint takes it there
//! (`Wheeled::steer`, `movement::follow`).
//!
//! [`Wheeled::turn_in`]: super::wheeled::Wheeled::turn_in

use glam::Vec2;

use super::collide::World;
use super::creep;
use super::model::Model;
use crate::defs::MovementAttrs;
use crate::math::{self, PI, TAU};
use crate::mover::Mover;
use crate::nav;
use crate::ruleset::rules;
use crate::shape::Shape;

/// A turn smaller than this, radians, needs no waypoints: the unit heads for the waypoint after it already.
pub(super) const STRAIGHT_RAD: f32 = 1e-3;

/// An arc a unit's own steering drives through a turn ([`Arc::toward`]).
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct Arc {
    /// Where it begins.
    at: Vec2,
    /// The unit vector the unit drives along there.
    travel: Vec2,
    /// Its radius, space units.
    radius: f32,
    /// How far it turns, radians, signed: clockwise on screen if positive.
    turn: f32,
    /// The speed a tracked unit gathers on its waypoints, on an arc begun from a stop backing up (`Tracked::arc`); 0
    /// on every other.
    gathers: f32,
}

impl Arc {
    /// The arc of `radius` on which a unit at `at`, driving along the unit vector `travel`, turns towards `target`
    /// until it heads for it: on the circle that touches its way at `at` on the side `target` lies on, as far as the
    /// first point along it whose tangent runs through `target`. `None` where `target` lies inside that circle, which
    /// no turn reaches, or straight ahead.
    pub(super) fn toward(at: Vec2, travel: Vec2, radius: f32, target: Vec2) -> Option<Self> {
        if !(radius > 0.0 && radius.is_finite()) {
            return None;
        }
        let to = target - at;
        // Its right, clockwise on screen (+y is south): the side a positive turn turns to.
        let right = Vec2::new(-travel.y, travel.x);
        let across = to.dot(right);
        // `target` from the circle's centre: `ahead` along `travel`, `back` from the centre towards the side `at` lies
        // on. Having turned by φ, the unit heads for `target` where the radius to it is square to the way on:
        // `ahead × sin φ + back × cos φ = radius`, the first such φ at which `target` lies ahead, not behind.
        let (ahead, back) = (to.dot(travel), radius - across.abs());
        let dist = (ahead * ahead + back * back).sqrt();
        if dist < radius {
            return None;
        }
        let mut angle = math::asin((radius / dist).min(1.0)) - math::atan2(back, ahead);
        if angle < -STRAIGHT_RAD {
            angle += TAU;
        }
        (angle > STRAIGHT_RAD).then(|| Self {
            at,
            travel,
            radius,
            turn: if across < 0.0 { -angle } else { angle },
            gathers: 0.0,
        })
    }

    /// The unit vector from `at` towards the arc's centre, square to `travel`.
    fn side(&self) -> Vec2 {
        Vec2::new(-self.travel.y, self.travel.x) * self.turn.signum()
    }

    /// The point of the arc where the unit has turned by `phi` (0 or more).
    fn point(&self, phi: f32) -> Vec2 {
        self.at + (self.travel * math::sin(phi) + self.side() * (1.0 - math::cos(phi))) * self.radius
    }

    /// The most the arc turns between two of its waypoints: `2 × acos(1 − Movement::turn_sagitta_su ÷ radius)`, the
    /// turn whose chord strays from the arc by that sagitta at its middle (module docs); the whole circle on a radius
    /// of half the sagitta or less.
    fn most_between(&self) -> f32 {
        let cos = 1.0 - rules().tuning.movement.turn_sagitta_su / self.radius;
        2.0 * (PI / 2.0 - math::asin(cos.clamp(-1.0, 1.0)))
    }

    /// The waypoints along the arc after its start (module docs): as few as keep the turn between two, from the start
    /// on, within [`Arc::most_between`], at even turns. The last lies at its end, unless `target`, the waypoint after
    /// the turn, lies within `Movement::turn_sagitta_su` of it there: then `target` ends it, as a waypoint that close
    /// would make a leg of almost no length.
    pub(super) fn waypoints(&self, target: Vec2) -> Vec<Vec2> {
        let tuning = &rules().tuning.movement;
        let angle = self.turn.abs();
        let parts = (angle / self.most_between()).ceil().max(1.0) as u32;
        let mut waypoints: Vec<Vec2> = (1..=parts)
            .map(|part| self.point(angle * part as f32 / parts as f32))
            .collect();
        if waypoints
            .last()
            .is_some_and(|end| end.distance(target) <= tuning.turn_sagitta_su)
        {
            waypoints.pop();
        }
        waypoints
    }

    /// Whether the unit, facing `facing` at the arc's start, drives it clear of the blocked tiles of its nav grid
    /// ([`arc_clear`]), and then the line from its end to `target`, its box the half extents its path was planned
    /// with, its Silhouette's (`nav::los`).
    fn clear(&self, world: &World, facing: f32, target: Vec2) -> bool {
        if !arc_clear(world, self.at, facing, self.travel, self.turn, self.radius) {
            return false;
        }
        let Some(grid) = world.grid else {
            return true;
        };
        let body = world.body();
        let half = body.oriented.map_or(body.half, |oriented| oriented.half);
        nav::los(grid, half, self.point(self.turn.abs()), target)
    }
}

/// Whether the arc of `radius` on which a unit at `at`, facing `facing` and driving along the unit vector `travel`,
/// turns by `turn` (signed, radians: clockwise on screen if positive) is clear of the blocked tiles of its nav grid:
/// its Silhouette, turned as far as the arc has turned it, at every `Movement::arc_test_rad` of the turn and at its end
/// (`Shape::clear_on`). Units and the map's edge aside from tiles are the collision's to meet (`World::shuffle`,
/// `World::turn`). The one test of both models' arcs: the corner choice's (`Tracked::corner_speed`) and those of the
/// turns given waypoints ([`begin`], [`first`]).
pub(super) fn arc_clear(world: &World, at: Vec2, facing: f32, travel: Vec2, turn: f32, radius: f32) -> bool {
    let tuning = &rules().tuning.movement;
    let Some(grid) = world.grid else {
        return true;
    };
    let angle = turn.abs();
    // Towards the side it turns to: clockwise on screen (+y is south) for a positive turn.
    let side = Vec2::new(-travel.y, travel.x) * turn.signum();
    let parts = (angle / tuning.arc_test_rad).ceil().max(1.0) as u32;
    let body = world.body();
    (1..=parts).all(|part| {
        let phi = angle * part as f32 / parts as f32;
        let pos = at + travel * (radius * math::sin(phi)) + side * (radius * (1.0 - math::cos(phi)));
        let shape = match body.oriented {
            Some(oriented) => oriented.at(facing + phi.copysign(turn)).shape_at(pos),
            None => Shape::rect(pos, body.half),
        };
        shape.clear_on(grid)
    })
}

/// What became of a turn a unit tried ([`begin`], [`first`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum Tried {
    /// Waypoints along its arc went into its path.
    Given,
    /// Its arc isn't clear (module docs).
    Blocked,
    /// It has no arc to drive: not a wheeled or tracked unit, a turn under way, no turn worth one, the waypoint it
    /// heads for inside its turning circle, a stop and spin.
    Without,
}

/// When a unit tries the turn at the corner it heads for ([`due`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct Due {
    /// Within its first step of where it begins the turn at the earliest: given waypoints now, the turn is begun there.
    pub first: bool,
    /// Within its step of the corner, which it passes in this tick: a blocked arc now leaves the corner as it is.
    pub last: bool,
}

/// The arc a wheeled or tracked unit whose model is `model`, at `pos`, facing `facing`, with the momentum `momentum`,
/// drives in turning towards `target` (module docs), if it is clear: else what keeps it from one.
pub(super) fn arc_towards(
    model: &Model,
    world: &World,
    pos: Vec2,
    facing: f32,
    momentum: Vec2,
    target: Vec2,
) -> Result<Arc, Tried> {
    let (travel, radius, gathers) = match model {
        Model::Wheeled(wheeled) => {
            let (travel, radius) = wheeled.arc(facing);
            (travel, radius, 0.0)
        }
        Model::Tracked(tracked) => tracked
            .arc(world, pos, facing, momentum, target)
            .ok_or(Tried::Without)?,
        Model::Drag(_) => return Err(Tried::Without),
    };
    let arc = Arc::toward(pos, travel, radius, target).ok_or(Tried::Without)?;
    if arc.clear(world, facing, target) {
        Ok(Arc { gathers, ..arc })
    } else {
        Err(Tried::Blocked)
    }
}

/// Whether the arc of the turn a wheeled or tracked unit whose model is `model`, at rest at `pos` and facing `facing`,
/// makes towards `target` ([`arc_towards`]) is cut by the blocked tiles itself ([`arc_clear`]), rather than only the
/// line on from its end.
fn arc_cut(model: &Model, world: &World, pos: Vec2, facing: f32, target: Vec2) -> bool {
    let arc = match model {
        Model::Wheeled(wheeled) => {
            let (travel, radius) = wheeled.arc(facing);
            Arc::toward(pos, travel, radius, target)
        }
        Model::Tracked(tracked) => tracked
            .arc(world, pos, facing, Vec2::ZERO, target)
            .and_then(|(travel, radius, _)| Arc::toward(pos, travel, radius, target)),
        Model::Drag(_) => None,
    };
    arc.is_some_and(|arc| !arc_clear(world, arc.at, facing, arc.travel, arc.turn, arc.radius))
}

/// Whether a unit whose model is `model`, at `pos` and with the step `step`, tries the turn at the corner of its path
/// at its steering waypoint, one before the last, in this tick ([`begin`]), on a path its behaviour didn't hand it
/// (`movement::follow` begins the turns of such a way where it passes their corners): a wheeled unit within
/// [`Wheeled::turn_in`] of it for the turn from the leg it is on onto the next, where its turning circle meets both,
/// and on in each tick up to the corner while its arc isn't clear; a tracked unit within its step and
/// `Movement::tracked_miss_su` of it, where it stops braking for the corner at its corner choice (`Tracked::ahead`),
/// whose speed it turns at, and on in the tick it passes it. Not while it makes a turn already (`Mover::turn_end`).
///
/// [`Wheeled::turn_in`]: super::wheeled::Wheeled::turn_in
pub(super) fn due(model: Option<&Model>, pos: Vec2, mover: &Mover, step: f32) -> Option<Due> {
    let next = usize::from(mover.next);
    let (Some(&corner), Some(&beyond)) = (mover.path.get(next), mover.path.get(next + 1)) else {
        return None;
    };
    let turn_in = match model {
        Some(Model::Wheeled(wheeled)) => {
            let (into, out) = (corner - mover.leg_start, beyond - corner);
            let turn = if into == Vec2::ZERO || out == Vec2::ZERO {
                0.0
            } else {
                math::atan2(into.perp_dot(out), into.dot(out))
            };
            wheeled.turn_in(turn)
        }
        Some(Model::Tracked(_)) => step + rules().tuning.movement.tracked_miss_su,
        _ => return None,
    };
    let (dist, begins) = (pos.distance(corner), turn_in.max(step));
    (next >= usize::from(mover.turn_end) && dist <= begins).then_some(Due {
        first: dist > begins - step,
        last: dist <= step,
    })
}

/// A wheeled or tracked unit whose model is `model` and whose movement numbers are `movement`, at `pos` and facing
/// `facing`, tries the turn at the corner of its path at its steering waypoint `path[next]`, one before the last, as
/// `due` says (module docs): from where it is, along the arc its own steering drives towards the waypoint after the
/// corner, for a wheeled unit off a way the first past those inside its turning circle but its goal. With that arc
/// clear, waypoints along it replace the corner's and those it passes, the first leg beginning where the unit stands,
/// and the turn ends at the waypoint after them (`Mover::turn_end`); a rejoin point among those replaced is reached
/// (`Mover::rejoin`). Else the corner stays as it is. Nothing for any other unit, or one that makes a turn already.
/// Counted by movement model (`MoveCounters::turn_waypoints`): begun where it first tried, begun later, and blocked on
/// its last try.
pub(super) fn begin(
    pos: Vec2,
    facing: f32,
    mover: &mut Mover,
    model: Option<&Model>,
    movement: &MovementAttrs,
    world: &mut World,
    due: Due,
) -> Tried {
    let next = usize::from(mover.next);
    let Some(model) = model else {
        return Tried::Without;
    };
    // A stop of a manoeuvre of a tracked unit's plan: it comes to rest there and spins (`Mover::STOP`).
    if next + 1 >= mover.path.len() || next < usize::from(mover.turn_end) || mover.stops_at(next) {
        return Tried::Without;
    }
    let counted = movement.model() as usize;
    // A wheeled unit passes the waypoints after the corner that lie inside its turning circle, its goal aside, but on
    // a way its behaviour handed it, planned for its turns (`movement::follow`): its turn heads for the first one past
    // them, and its arc stands in for them as well.
    let mut after = next + 1;
    if let Model::Wheeled(wheeled) = model
        && !mover.way
    {
        while after + 1 < mover.path.len() && wheeled.inside(facing, mover.path[after] - pos, 0.0) {
            after += 1;
        }
    }
    let beyond = mover.path[after];
    let (waypoints, gathers) = match arc_towards(model, world, pos, facing, mover.momentum, beyond) {
        Ok(arc) => (arc.waypoints(beyond), arc.gathers),
        Err(tried) => {
            if tried == Tried::Blocked && due.last {
                world.counters.turn_waypoints.blocked[counted] += 1;
            }
            return tried;
        }
    };
    if waypoints.is_empty() {
        return Tried::Without;
    }
    let counts = &mut world.counters.turn_waypoints;
    if due.first {
        counts.begun[counted] += 1;
    } else {
        counts.later[counted] += 1;
    }
    let reached = mover
        .rejoin
        .as_ref()
        .is_some_and(|rejoin| mover.path[next..after].contains(&rejoin.point));
    let (passed, given) = (after - next, waypoints.len());
    mover.path.splice(next..after, waypoints);
    // The end of a detour round standing units that the corner was part of moves with the waypoint that ends it; one
    // the arc stands in for ends where the turn ends.
    let detour_end = usize::from(mover.detour_end);
    if detour_end > next {
        mover.detour_end = (detour_end.max(after) - passed + given) as u16;
    }
    mover.turn_end = (next + given) as u16;
    mover.turn_onto = false;
    mover.turn_speed = gathers;
    mover.leg_start = pos;
    super::tracked::plan::spliced(model, world, mover, next, passed, given);
    if reached {
        mover.rejoin = None;
    }
    Tried::Given
}

/// The turn a leg handed a wheeled or tracked unit begins with, from the way it faces onto the leg (module docs): a
/// unit whose model is `model` and whose movement numbers are `movement`, at `pos` and facing `facing`, on a new path,
/// a detour or a rejoin leg, where the leg begins (`Mover::leg_start`, until it moves off). With the arc its steering
/// drives from there towards its steering waypoint clear, waypoints along it go into its path before that waypoint,
/// which the turn ends at (`Mover::turn_end`). Counted by movement model (`MoveCounters::turn_waypoints`), on a leg
/// handed it if `handed` ([`handed`]), else apart: a leg its steering cut short, which it turns onto as well. At rest
/// and pressed against terrain or a structure, so that its turn's arc isn't clear ([`arc_cut`]), it creeps round what
/// it is pressed against first (`super::creep`, out of no doorway; backing up on a leg of the Reverse order): the
/// creep's waypoints go in before those of the rest of its turn (`Mover::creep_end`), counted apart. Nothing otherwise:
/// the leg stays as it is.
pub(super) fn first(
    pos: Vec2,
    facing: f32,
    mover: &mut Mover,
    model: Option<&Model>,
    movement: &MovementAttrs,
    world: &mut World,
    handed: bool,
) -> Tried {
    let next = usize::from(mover.next);
    let (Some(model), Some(&target)) = (model, mover.path.get(next)) else {
        return Tried::Without;
    };
    if pos != mover.leg_start || next < usize::from(mover.turn_end) {
        return Tried::Without;
    }
    let (waypoints, creep, gathers) = match arc_towards(model, world, pos, facing, mover.momentum, target) {
        Ok(arc) => (arc.waypoints(target), 0, arc.gathers),
        Err(tried) => {
            // Pressed where it stands: the arc of its turn cut by the tiles itself, not only the line on from the arc's
            // end, which its steering meets as on any leg ([`arc_cut`]).
            let creeps = mover.momentum == Vec2::ZERO
                && world.door.is_none()
                && (tried == Tried::Without || arc_cut(model, world, pos, facing, target));
            match creeps.then(|| creep::plan(model, world, pos, facing, target)).flatten() {
                Some(creep::Planned { mut waypoints, rest }) => {
                    let creep = waypoints.len();
                    waypoints.extend(rest);
                    (waypoints, creep, 0.0)
                }
                None => return tried,
            }
        }
    };
    if waypoints.is_empty() {
        return Tried::Without;
    }
    let counts = &mut world.counters.turn_waypoints;
    let counted = if creep > 0 {
        &mut counts.creep
    } else if handed {
        &mut counts.first
    } else {
        &mut counts.cut
    };
    counted[movement.model() as usize] += 1;
    let added = waypoints.len();
    mover.path.splice(next..next, waypoints);
    if usize::from(mover.detour_end) > next {
        mover.detour_end += added as u16;
    }
    mover.turn_end = (next + added) as u16;
    mover.creep_end = if creep > 0 { (next + creep) as u16 } else { 0 };
    mover.turn_onto = true;
    mover.turn_speed = gathers;
    super::tracked::plan::spliced(model, world, mover, next, 0, added);
    Tried::Given
}

/// Whether the leg a unit begins where it stands, which it turns onto ([`first`]), is one handed it: a new path's or a
/// detour's, which begins at the path's point before its waypoint, or at the path's start (out of a doorway); or a
/// rejoin leg, heading from where the unit stood for the first waypoint of its way back to its point, or the point
/// (`Mover::rejoin_ahead`), unless the unit has passed the waypoints of a turn onto it since (`turn_passed`). Else its
/// steering cut its leg short, heading from where it stands for a waypoint past others
/// (`paths::checks::staggered_check`).
pub(super) fn handed(mover: &Mover, turn_passed: bool) -> bool {
    let next = usize::from(mover.next);
    // No turn under way: the waypoints short of the point are its way back's.
    let rejoins = mover.turn_end <= mover.next && mover.rejoin_ahead().is_some();
    next == 0 || mover.path.get(next - 1) == Some(&mover.leg_start) || (rejoins && !turn_passed)
}

#[cfg(test)]
mod tests;
