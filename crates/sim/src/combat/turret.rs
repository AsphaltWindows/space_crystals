//! Units' turrets. A unit with TurretAttributes attacks from its turret: its base is free meanwhile (`super::phases`),
//! and the turret turns toward the centre of what it aims at
//!   (`systems/controls/action_channels.md > TurretTurning`): at most its TurnRate, the shorter way round for a
//!   full circle, never out of its arc. It turns every tick, whatever the phase, so that it follows the centre as it
//!   drifts (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 2, Aiming), and with nothing to aim
//!   at it holds its facing (`systems/controls/action_channels.md > TurretMaintaining`). A TurnAngle of 0 is a weapon
//!   fixed to the hull: the turret stays centred, and its line of fire is the hull's facing.
//! - **It attacks** (`super::phases`): a sequence starts at its LockedTarget once its owner sees it and it is within
//!   Range and beyond MinRange along the line from the unit's centre to the target's (`super::range_distance`), and
//!   within the arc, any part of its shape ([`in_arc`]; for a TurnAngle of 0, its line straight ahead crosses the
//!   shape; `systems/controls/action_channels.md > TurretAttackChannel`, whose values are the phases); Aiming counts
//!   from then, lasts until the turret's line of fire meets the target's shape within Range and beyond MinRange
//!   (`super::targeting::fires_along`), and is cancelled once the target leaves the arc or the range. An Attack
//!   Ground's location is a point the turret faces: Aiming lasts until the turret faces it ([`aimed`]; within
//!   `tuning::combat::Combat::facing_tolerance`), its turret's arc included.
//! - **A hull that aims too**: a unit whose turret's arc is less than a full turn ([`full_turn`]), a Glider apart,
//!   plans its way to a firing position, its end heading included (`orders::approach`, `orders::engage::close_in`;
//!   `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, Approach to a firing position). One whose
//!   base turns in place (a TrackedVehicle or a HoverVehicle: the Hand of Heaven, the Lancer, the Laser Battery, the
//!   Demolisher) may turn where it stands: it asks phase 5d to turn its hull (`Unit::turn_hull`, `Mover::turn_to`),
//!   which spins it in place at the SpinRate of a TrackedVehicle at rest, as far as its Silhouette stays free
//!   (`movement::turn_in_place`), until the target is inside the arc and the turret takes over. Standing in range
//!   with the target in the arc, its hull goes on turning whenever the target's centre lies beyond the arc's edge, by
//!   as much ([`hull_turn`]; `orders::engage::close_in`), so that the turret can reach the centre: turret first, then
//!   hull; with a TurnAngle of 0 the hull follows the centre all the time. A HoverVehicle (the
//!   Lancer) stopped while it slides turns its hull at its TurnRate as it slides on, its momentum not following its
//!   facing (`movement::turn_while_sliding`; `factions/colonists/units/lancer.md > TurretAttributes`). Within the arc
//!   it pursues as every other turret unit does (`orders::engage`; `systems/controls/command_behaviors.md >
//!   AttackingObject > Algorithm` 4, Pursuit braking). Only toward what its base engages: a lock its turret keeps on
//!   its own (its scan's, or one an earlier order left, on Hold or on the move) it keeps only within the arc, and its
//!   hull is its move's while it moves (`factions/cults/units/hand_of_heaven.md > TurretAttributes`). An Attack
//!   Ground's location isn't planned for: such a unit stands where the location is in range and turns its hull toward
//!   it (`orders::attack_ground`).
//!
//! **Not shared with the Laser Turret** (`super::structures`), whose sim stays as it was: a structure has no arc and
//! no turn rate, its barrel is its object's facing, which it snaps to its target, and it picks its own target in phase
//! 5e, by the gap alone. Only the client's barrel is shared.
//!
//! A unit's turret has no state until it first locks a target or turns: a [`TurretState`] at its default is the turret
//! as a unit starts with it, centred with nothing locked. So the units without a turret, and the states saved before
//! turrets existed, hash and load as they did.

use glam::Vec2;
use serde::{Deserialize, Serialize};

use super::phases::Shooter;
use super::targeting::Targets;
use super::{AttackPhase, AttackState};
use crate::defs::{ObjectKind, TurretAttrs, UnitDef};
use crate::ids::ObjectId;
use crate::math;
use crate::object::Object;
use crate::ruleset::rules;
use crate::shape::Shape;

/// A unit's turret (module docs): `systems/units.md > Unit Instance > TurretCommandState`, and its facing.
#[derive(Copy, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TurretState {
    /// Its facing relative to the base's, radians, clockwise (`math`): 0 straight ahead, within ±TurnAngle/2.
    pub facing: f32,
    /// `systems/controls/commands.md > TurretCommandState > LockedTarget`: the object it engages.
    pub locked: Option<ObjectId>,
}

/// Where an attack comes from, for its sequence (`super::phases::Shooter`).
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) enum Source {
    /// `systems/combat.md > UnitBaseSource`: the whole unit turns to face its target.
    Base,
    /// `systems/combat.md > TurretSource`: its turret, of these attributes, aims (module docs).
    Turret(TurretAttrs),
    /// A structure that attacks: it faces its target at once (`super::structures::face`).
    Structure,
}

impl Source {
    /// The source of the attack of an object whose unit attributes are `unit` (`None`: a structure's).
    pub(super) fn of(unit: Option<&UnitDef>) -> Self {
        match unit {
            Some(unit) => unit.turret.map_or(Source::Base, Source::Turret),
            None => Source::Structure,
        }
    }
}

/// The TurretAttributes of a `kind` unit, if it has a turret (`UnitDef::turret`).
pub(crate) fn attrs_of(kind: ObjectKind) -> Option<TurretAttrs> {
    kind.def().unit.as_ref()?.turret
}

/// Whether the arc of `attrs` is a full turn, which the turret turns round the shorter way (the Seeker's,
/// `factions/cults/units/seeker.md > TurretAttributes`). Technical: an arc whose gap behind is narrower than
/// `Combat::facing_tolerance` counts as one, so that a TurnAngle of 360° converted to radians is one whatever its
/// rounding.
pub(crate) fn full_turn(attrs: &TurretAttrs) -> bool {
    attrs.turn_angle + rules().tuning.combat.facing_tolerance >= math::TAU
}

/// The direction of `at` from `from`, relative to `facing`, radians in `(-PI, PI]`; `None` if `at` is right there.
fn relative(facing: f32, from: Vec2, at: Vec2) -> Option<f32> {
    let to = at - from;
    (to != Vec2::ZERO).then(|| math::wrap_angle(math::vector_angle(to) - facing))
}

/// Whether any part of `shape` is within the arc of a turret of `attrs` on a base at `from` facing `facing`: the
/// bearings its corners span from the base ([`Span`]) overlap ±TurnAngle/2 of the base's facing, bounds included
/// (`systems/units.md > TurretAttributes`; `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 2: a
/// unit's Silhouette, a building's footprint). The base inside the shape, or on its edge, counts as in it. A point
/// (`Shape::point`: an Attack Ground's location) is in it when its bearing is.
pub(crate) fn in_arc(attrs: &TurretAttrs, facing: f32, from: Vec2, shape: &Shape) -> bool {
    full_turn(attrs) || Span::of(from, shape).is_none_or(|span| within(attrs, facing, &span).is_some())
}

/// The least turn of a base at `from` facing `facing` that brings part of `shape` within the arc of a turret of
/// `attrs` ([`in_arc`]), radians, signed as headings grow: 0 where part of it is in the arc already; else to the
/// nearest heading at which the arc's edge meets the bearings the shape spans, taken `Combat::facing_tolerance`
/// further in (as far as the middle), so that a hull turned to it within that tolerance has the shape in its arc.
pub(crate) fn turn_into_arc(attrs: &TurretAttrs, facing: f32, from: Vec2, shape: &Shape) -> f32 {
    if in_arc(attrs, facing, from, shape) {
        return 0.0;
    }
    let Some(span) = Span::of(from, shape) else {
        return 0.0;
    };
    // The headings that hold part of the shape: within `reach` of the middle of its span, either way.
    let middle = span.centre + (span.lo + span.hi) / 2.0;
    let reach = (span.hi - span.lo) / 2.0 + attrs.turn_angle / 2.0;
    let off = math::wrap_angle(middle - facing);
    let inward = rules().tuning.combat.facing_tolerance.min(reach);
    off.signum() * ((off.abs() - reach).max(0.0) + inward)
}

/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 2, Aiming: the turn of a base at `from`
/// facing `facing` that brings the point `centre` within reach of a turret of `attrs`, radians, signed as headings
/// grow: as far as the bearing of `centre` lies beyond the arc's edge, so the whole bearing for a TurnAngle of 0, and 0
/// with it inside the arc, for a full turn and at `centre` itself. The turret aims where its arc allows; the hull
/// turns for the rest.
pub(crate) fn hull_turn(attrs: &TurretAttrs, facing: f32, from: Vec2, centre: Vec2) -> f32 {
    if full_turn(attrs) {
        return 0.0;
    }
    let Some(off) = relative(facing, from, centre) else {
        return 0.0;
    };
    let beyond = off.abs() - attrs.turn_angle / 2.0;
    if beyond > 0.0 { beyond.copysign(off) } else { 0.0 }
}

/// The bearings a shape spans from a point outside it ([`in_arc`]): those of its centre and of its corners; a
/// circle's, those of its centre and of the points its tangents from the point touch; a point's, its bearing alone.
#[derive(Copy, Clone, Debug)]
struct Span {
    /// The bearing of the shape's centre, radians in `(-PI, PI]`.
    centre: f32,
    /// How far its corners' (a circle's tangents') bearings reach round from the centre's, one way (`lo`, at most 0)
    /// and the other (`hi`, at least 0): less than half a turn in all, as the shape is convex and the point outside it.
    lo: f32,
    hi: f32,
}

impl Span {
    /// The bearings `shape` spans from `from`; `None` if `from` is inside it or on its edge, where every bearing
    /// meets it. A circle of radius `r` whose centre is `d` away spans its centre's bearing ± `asin(r / d)`.
    fn of(from: Vec2, shape: &Shape) -> Option<Self> {
        if shape.distance_to(from) == 0.0 {
            return None;
        }
        let centre = math::wrap_angle(math::vector_angle(shape.centre() - from));
        if let Some(radius) = shape.round() {
            let half = math::asin(radius / shape.centre().distance(from));
            return Some(Self {
                centre,
                lo: -half,
                hi: half,
            });
        }
        let (mut lo, mut hi) = (0.0_f32, 0.0_f32);
        for corner in shape.corners() {
            let off = math::wrap_angle(math::vector_angle(corner - from) - centre);
            (lo, hi) = (lo.min(off), hi.max(off));
        }
        Some(Self { centre, lo, hi })
    }
}

/// The direction, relative to `facing`, of the nearest part of `span`'s shape within the arc of a turret of `attrs`
/// on a base facing `facing`: the bearing of its centre, clamped to where the arc and the span overlap (the end of
/// the overlap nearer the centre's bearing, if they overlap on both sides of the arc); `None` if they don't overlap.
fn within(attrs: &TurretAttrs, facing: f32, span: &Span) -> Option<f32> {
    let half = attrs.turn_angle / 2.0;
    let centre = math::wrap_angle(span.centre - facing);
    // A span round behind the base may reach the arc from its other side: the arc a turn on, either way.
    let mut nearest: Option<(f32, f32)> = None;
    for round in [0.0, math::TAU, -math::TAU] {
        let at = centre + round;
        let (lo, hi) = ((at + span.lo).max(-half), (at + span.hi).min(half));
        if lo <= hi {
            let toward = at.clamp(lo, hi);
            let off = (toward - at).abs();
            if nearest.is_none_or(|(nearest, _)| off < nearest) {
                nearest = Some((off, toward));
            }
        }
    }
    nearest.map(|(_, toward)| toward)
}

/// The direction a turret of `attrs` on a base at `from` facing `facing` turns toward to aim at `shape`, relative to
/// the base's facing: a full turn's, the bearing of its centre; a limited arc's, that bearing clamped to where the arc
/// and the shape's bearings overlap ([`within`]; the whole arc, the base inside the shape), else (no part in the arc)
/// the bearing of its centre, which [`turn`] takes as far as the arc's edge. `None` if the base is at its centre.
fn wanted(attrs: &TurretAttrs, facing: f32, from: Vec2, shape: &Shape) -> Option<f32> {
    let centre = relative(facing, from, shape.centre());
    if full_turn(attrs) {
        return centre;
    }
    let half = attrs.turn_angle / 2.0;
    match Span::of(from, shape) {
        Some(span) => within(attrs, facing, &span).or(centre),
        None => centre.map(|centre| centre.clamp(-half, half)),
    }
}

/// Whether a turret of `attrs` facing `aim` (radians), on a base at `from` facing `facing`, faces `shape`, as Aiming
/// needs (`super::phases`): its facing is within `Combat::facing_tolerance` of the direction it turns toward
/// ([`wanted`]); always with the base at the shape's centre.
pub(super) fn aimed(attrs: &TurretAttrs, facing: f32, aim: f32, from: Vec2, shape: &Shape) -> bool {
    wanted(attrs, facing, from, shape)
        .is_none_or(|toward| math::wrap_angle(facing + toward - aim).abs() <= rules().tuning.combat.facing_tolerance)
}

/// The direction a turret in `turret` faces on a base facing `facing`, radians in `(-PI, PI]`; the base's own, as it
/// is, for a turret with no state yet, which is centred (module docs), and for a unit without a turret: the scans ask
/// it of every unit, every tick (`orders::world::scan`).
pub(crate) fn aim_facing(turret: Option<TurretState>, facing: f32) -> f32 {
    turret.map_or(facing, |turret| math::wrap_angle(facing + turret.facing))
}

/// The direction the turret of `object` faces, radians in `(-PI, PI]`, if its type has a turret ([`aim_facing`]), or
/// the cast source's, for a turret that is one (`crate::cast_source::facing`): for the client's barrel.
pub fn turret_facing(object: &Object) -> Option<f32> {
    attrs_of(object.kind)?;
    if crate::cast_source::attrs_of(object.kind).is_some() {
        return Some(crate::cast_source::facing(object));
    }
    let turret = object.attack.as_ref().and_then(|attack| attack.turret);
    Some(aim_facing(turret, object.facing))
}

/// `systems/controls/action_channels.md > TurretTurning`: one tick of the turn of a turret facing `aim` relative to its
/// base toward `shape`, on a base at `from` facing `facing` ([`wanted`]: the nearest part of it within the arc), by at
/// most its TurnRate, landing exactly on the direction once within it. A full turn's turret goes the shorter way round;
/// any other stays within ±TurnAngle/2, so it turns the only way its arc allows, and toward a shape outside the arc it
/// turns as far as the arc's edge. A weapon's turret ([`TurretState::facing`]) and a cast source's
/// (`crate::cast_source`).
pub(crate) fn turn(aim: &mut f32, attrs: &TurretAttrs, facing: f32, from: Vec2, shape: &Shape) {
    let Some(wanted) = wanted(attrs, facing, from, shape) else {
        return;
    };
    if full_turn(attrs) {
        math::turn_toward(aim, wanted, attrs.turn_rate);
        return;
    }
    let half = attrs.turn_angle / 2.0;
    let (current, wanted) = (aim.clamp(-half, half), wanted.clamp(-half, half));
    let turn = wanted - current;
    *aim = if turn.abs() <= attrs.turn_rate {
        wanted
    } else {
        current + attrs.turn_rate.copysign(turn)
    };
}

/// One tick of the turret of `state`'s unit in phase 5e, before its attack phases (`super::phases::run`), its base
/// facing `facing` after phase 5d: it lets go of a LockedTarget its attack can't target at all, as the phases drop
/// such a target (gone, itself, or in a domain its TargetDomain doesn't allow), then turns toward what it aims at
/// ([`turn`]).
/// - **What it aims at**: an Attack Ground's location while the unit engages one, else its LockedTarget's shape, only
///   while its owner sees it, by the vision the last tick left.
/// - Every tick, whatever the phase, so that it follows the target's centre as it drifts, between aims as well as in
///   them (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 2, Aiming).
pub(super) fn step(state: &mut AttackState, attrs: &TurretAttrs, facing: f32, shooter: &Shooter, targets: &Targets) {
    if let Some(locked) = state.locked()
        && !targets.get(locked).is_some_and(|t| shooter.may_hold(t))
    {
        state.lock(None);
    }
    let aim = match state.location {
        Some(at) => Some(Shape::point(at)),
        None => (state.locked())
            .and_then(|id| targets.get(id))
            .filter(|t| shooter.sees(t))
            .map(|t| t.shape),
    };
    if let Some(aim) = aim {
        turn(
            &mut state.turret.get_or_insert_default().facing,
            attrs,
            facing,
            shooter.pos,
            &aim,
        );
    }
}

impl AttackState {
    /// Its turret's LockedTarget (`systems/controls/commands.md > TurretCommandState`), if it has one (module
    /// docs).
    pub fn locked(&self) -> Option<ObjectId> {
        self.turret.and_then(|turret| turret.locked)
    }

    /// The turret of a unit with TurretAttributes locks `target`, or nothing (module docs; the callers ask the
    /// unit's type). An aim at another target is interrupted (`systems/combat.md > Aiming`), as a new target interrupts
    /// a base's aim (`AttackState::engage`); a shot under way runs on, and a reload keeps counting.
    pub(crate) fn lock(&mut self, target: Option<ObjectId>) {
        if self.locked() == target {
            return;
        }
        self.turret.get_or_insert_default().locked = target;
        if matches!(self.phase, Some(AttackPhase::Aiming { target: aimed }) if Some(aimed) != target) {
            self.cancel();
        }
    }
}

#[cfg(test)]
mod perf;
#[cfg(test)]
pub(crate) mod testing;
#[cfg(test)]
mod tests;
