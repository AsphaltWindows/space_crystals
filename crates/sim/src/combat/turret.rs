//! Units' turrets. A unit with TurretAttributes attacks from its turret: its base is free meanwhile (`super::phases`),
//! toward what it aims at
//!   (`systems/controls/action_channels.md > TurretTurning`): at most its TurnRate, the shorter way round for a
//!   full circle, never out of its arc. Not in Firing nor in Cooldown (`systems/combat.md > AttackPhase`: their
//!   TurretSourceActions are None), and with nothing to aim at it holds its facing
//!   (`systems/controls/action_channels.md > TurretMaintaining`).
//! - **It attacks** (`super::phases`): a sequence starts at its LockedTarget once its owner sees it and it is within
//!   Range, beyond MinRange and within the arc, any part of its shape ([`in_arc`];
//!   `systems/controls/action_channels.md > TurretAttackChannel`, whose values are the phases); Aiming counts from
//!   then, lasts until the turret faces the way it turns as well (the bearing of the target's centre, a limited arc's
//!   clamped into the arc where the target's shape meets it: [`aimed`]; within
//!   `tuning::combat::Combat::facing_tolerance`, as a base's aim), and is cancelled once the target leaves the arc or
//!   the range. An Attack Ground's location is aimed at the same way, its turret's arc included.
//! - **A hull that aims too** ([`turns_hull_to_aim`]): a unit whose base turns in place (a TrackedVehicle or a
//!   HoverVehicle: the Hand of Heaven, whose launcher turns 20° in all, the Lancer, the Laser Battery, the Demolisher,
//!   the Warden, the Artillery Rig) stops where its target is in range, outside the arc as well (`orders::engage`,
//!   `orders::attack_ground`), and asks phase 5d to turn its hull toward it (`Unit::aim_hull`, `Mover::turn_to`), which
//!   spins it in place at the SpinRate of a TrackedVehicle at rest, as far as its Silhouette stays free
//!   (`movement::turn_in_place`), until the target is inside the arc and the turret takes over. A HoverVehicle (the
//!   Lancer) stopped while it slides turns its hull at its TurnRate as it slides on, its momentum not following its
//!   facing (`movement::turn_while_sliding`; `factions/colonists/units/lancer.md > TurretAttributes`). Within the arc
//!   it pursues as every other turret unit does (`orders::engage`; `systems/controls/command_behaviors.md >
//!   AttackingObject > Algorithm` 4, Pursuit braking). Only toward
//!   what its base engages, and standing: a lock its turret keeps on its own (its scan's, or one an earlier order left,
//!   on Hold or on the move) it keeps only within the arc, and its hull is its move's while it moves:
//!   `factions/cults/units/hand_of_heaven.md > TurretAttributes` (the launcher barely turns, so the vehicle turns its
//!   hull to face most targets). A move toward a target out of range or arc
//!   (`systems/controls/command_behaviors.md > AttackingObject` 4) heads where its path goes, which at a building's
//!   corner may keep the target out of a narrow arc all the way in.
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

/// Whether a unit of `unit`'s type turns its hull toward a target in range but out of its turret's arc (module docs):
/// a turret unit whose base turns in place, as the way to a firing position does for a target in range beside it
/// (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, Approach to a firing position;
/// `factions/colonists/units/lancer.md > TurretAttributes`). It turns in place even where driving would reach a firing
/// position sooner: the fastest way there, its end heading included, isn't planned yet.
pub(crate) fn turns_hull_to_aim(unit: &UnitDef) -> bool {
    unit.has_turret() && unit.base_def().can_turn_in_place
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

/// The bearings a shape spans from a point outside it ([`in_arc`]): those of its centre and of its corners; a
/// point's, its bearing alone.
#[derive(Copy, Clone, Debug)]
struct Span {
    /// The bearing of the shape's centre, radians in `(-PI, PI]`.
    centre: f32,
    /// How far its corners' bearings reach round from the centre's, one way (`lo`, at most 0) and the other
    /// (`hi`, at least 0): less than half a turn in all, as the shape is convex and the point outside it.
    lo: f32,
    hi: f32,
}

impl Span {
    /// The bearings `shape` spans from `from`; `None` if `from` is inside it or on its edge, where every bearing
    /// meets it.
    fn of(from: Vec2, shape: &Shape) -> Option<Self> {
        if shape.distance_to(from) == 0.0 {
            return None;
        }
        let centre = math::wrap_angle(math::vector_angle(shape.centre() - from));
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

/// The direction the turret of `object` faces, radians in `(-PI, PI]`, if its type has a turret ([`aim_facing`]): for
/// the client's barrel.
pub fn turret_facing(object: &Object) -> Option<f32> {
    attrs_of(object.kind)?;
    let turret = object.attack.as_ref().and_then(|attack| attack.turret);
    Some(aim_facing(turret, object.facing))
}

/// `systems/controls/action_channels.md > TurretTurning`: one tick of the turret's turn toward `shape`, on a base at
/// `from` facing `facing` ([`wanted`]: the nearest part of it within the arc), by at most its TurnRate, landing exactly
/// on the direction once within it. A full turn's turret goes the shorter way round; any other stays within
/// ±TurnAngle/2, so it turns the only way its arc allows, and toward a shape outside the arc it turns as far as the
/// arc's edge.
pub(super) fn turn(turret: &mut TurretState, attrs: &TurretAttrs, facing: f32, from: Vec2, shape: &Shape) {
    let Some(wanted) = wanted(attrs, facing, from, shape) else {
        return;
    };
    if full_turn(attrs) {
        math::turn_toward(&mut turret.facing, wanted, attrs.turn_rate);
        return;
    }
    let half = attrs.turn_angle / 2.0;
    let (current, wanted) = (turret.facing.clamp(-half, half), wanted.clamp(-half, half));
    let turn = wanted - current;
    turret.facing = if turn.abs() <= attrs.turn_rate {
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
/// - Not while the phase it starts the tick in is Firing or Cooldown (`systems/combat.md > AttackPhase`:
///   TurretSourceActions None); in Aiming, Reloading and with no sequence it turns (Turning).
pub(super) fn step(state: &mut AttackState, attrs: &TurretAttrs, facing: f32, shooter: &Shooter, targets: &Targets) {
    if let Some(locked) = state.locked()
        && !targets.get(locked).is_some_and(|t| shooter.may_hold(t))
    {
        state.lock(None);
    }
    let held = matches!(
        state.phase,
        Some(AttackPhase::Firing { .. } | AttackPhase::FiringAt { .. } | AttackPhase::Cooldown)
    );
    if held {
        return;
    }
    let aim = match state.location {
        Some(at) => Some(Shape::point(at)),
        None => (state.locked())
            .and_then(|id| targets.get(id))
            .filter(|t| shooter.sees(t))
            .map(|t| t.shape),
    };
    if let Some(aim) = aim {
        turn(state.turret.get_or_insert_default(), attrs, facing, shooter.pos, &aim);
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
