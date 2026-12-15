//! Units' turrets. A unit with TurretAttributes attacks from its turret: its base is free meanwhile (`super::phases`),
//! toward what it aims at
//!   (`systems/controls/action_channels.md > TurretTurning`): at most its TurnRate, the shorter way round for a
//!   full circle, never out of its arc. Not in Firing nor in Cooldown (`systems/combat.md > AttackPhase`: their
//!   TurretSourceActions are None), and with nothing to aim at it holds its facing
//!   (`systems/controls/action_channels.md > TurretMaintaining`).
//! - **It attacks** (`super::phases`): a sequence starts at its LockedTarget once its owner sees it and it is within
//!   Range, beyond MinRange and within the arc (`systems/controls/action_channels.md > TurretAttackChannel`, whose
//!   values are the phases); Aiming counts from then, lasts until the turret faces the target as well (within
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
//!   it pursues as every other turret unit does (`orders::engage`), the Hand of Heaven alone excepted
//!   ([`never_pursues`]; `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4). Only toward
//!   what its base engages, and standing: a lock its turret keeps on its own (its scan's, or one an earlier order left,
//!   on Hold or on the move) it keeps only within the arc, and its hull is its move's while it moves:
//!   `factions/cults/units/hand_of_heaven.md > TurretAttributes` (the launcher barely turns, so the vehicle turns its
//!   hull to face most targets). A move toward a target out of range or arc
//!   (`systems/controls/command_behaviors.md > AttackingObject` 4) heads where its path goes, which at a building's
//!   corner may keep the target's centre out of a narrow arc all the way in.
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
/// a turret unit whose base turns in place. Placeholder (Q0273): the design names the Hand of Heaven
/// (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4) and the Lancer
/// (`factions/colonists/units/lancer.md > TurretAttributes`); every turret unit whose base turns in place does so here.
pub(crate) fn turns_hull_to_aim(unit: &UnitDef) -> bool {
    unit.has_turret() && unit.base_def().can_turn_in_place
}

/// Whether a unit of `unit`'s type never pursues (`orders::engage`'s Pursuit braking): it stops once its target is in
/// range, as infantry do. A turret unit its def marks so (`UnitDef::aims_by_hull`), the Hand of Heaven alone.
/// Placeholder (Q0273): `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4 excepts the units
/// that aim with their hull from Pursuit braking; the other turret units whose base turns in place pursue
/// (`factions/colonists/units/lancer.md > How close it fights`).
pub(crate) fn never_pursues(unit: &UnitDef) -> bool {
    unit.aims_by_hull && unit.has_turret()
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

/// Whether the point `at` is within the arc of a turret of `attrs` on a base at `from` facing `facing`: within
/// ±TurnAngle/2 of the base's facing, bounds included (`systems/units.md > TurretAttributes`; module docs). A point
/// right where the base is counts as in it.
pub(crate) fn in_arc(attrs: &TurretAttrs, facing: f32, from: Vec2, at: Vec2) -> bool {
    full_turn(attrs) || relative(facing, from, at).is_none_or(|angle| angle.abs() <= attrs.turn_angle / 2.0)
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

/// `systems/controls/action_channels.md > TurretTurning`: one tick of the turret's turn toward the point `at`, on a base
/// at `from` facing `facing`, by at most its TurnRate, landing exactly on the direction once within it. A full turn's
/// turret goes the shorter way round; any other stays within ±TurnAngle/2, so it turns the only way its arc allows,
/// and toward a point outside the arc it turns as far as the arc's edge.
pub(super) fn turn(turret: &mut TurretState, attrs: &TurretAttrs, facing: f32, from: Vec2, at: Vec2) {
    let Some(wanted) = relative(facing, from, at) else {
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
/// - **What it aims at**: an Attack Ground's location while the unit engages one, else its LockedTarget, at its centre,
///   only while its owner sees it, by the vision the last tick left.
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
    let at = match state.location {
        Some(at) => Some(at),
        None => (state.locked())
            .and_then(|id| targets.get(id))
            .filter(|t| shooter.sees(t))
            .map(|t| t.pos),
    };
    if let Some(at) = at {
        turn(state.turret.get_or_insert_default(), attrs, facing, shooter.pos, at);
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
