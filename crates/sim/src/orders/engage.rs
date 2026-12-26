//! Fighting behaviours — `systems/controls/command_behaviors.md > AttackingObject`, `> BaseAutoTargeting`,
//! `> HoldingPosition`.
//!
//! [`close_in`] is the core of AttackingObject (steps 1 to 4): approach the target until the attack reaches it,
//! stand while it does, and go after it again when it leaves range. The Attack order ([`attack`]) adds the order's
//! ends (the target destroyed, lost from vision, or out of reach for good), its walk to a
//! target its owner only remembers and its wait behind a raised Riot Shield;
//! idle units ([`idle`]) and AttackMove (`travel`) run it on the enemies they acquire themselves; Hold
//! Position ([`hold`]) never moves.
//!
//! A unit with a turret (`combat::turret`) fights from it: its base engages the target as any unit's does,
//! and sets its turret's LockedTarget (its TurretCommandState is set by the base
//! behavior), which is what its attack sequence fires at; its turret looks after itself the rest of the time
//! (`orders::turret`).
//!
//! A unit with a turret fires on the move, so it doesn't stop for a fleeing target: in range of a target that moves,
//! it follows it, braking only while braking keeps the target in range (Pursuit braking, [`close_in`]). One whose
//! turret's arc is less than a full turn plans its way to a firing position near its target, end heading included
//! (`super::approach`), turning where it stands or driving, and pursues the target once it is in its arc, as every
//! turret unit does but a Glider, the Hand of Heaven included (`systems/controls/command_behaviors.md >
//! AttackingObject > Algorithm` 4, Approach to a firing position, Pursuit braking). Standing, such a unit whose base
//! turns in place turns its hull only as far as its turret can't reach its target's centre (`> Algorithm` 2,
//! Aiming: turret first, then hull). A vehicle closing on a target that isn't moving away starts its stop a
//! look-ahead early (`> Algorithm` 4, Approach look-ahead).
//!
//! A Glider never stands in range: its [`close_in`] is a strafing run ([`strafe`]), and so every behaviour
//! that closes in on a target (an Attack, an idle unit's engagement, an AttackMove's and a Patrol's fights) strafes
//! it. Hold Position doesn't move a unit, and a Glider circles where it was put on Hold (`movement::glider`).

use glam::Vec2;

use crate::combat::{inside_min_range, max_range, range_distance, reaches, turret};
use crate::defs::{AttackAttrs, MovementAttrs, TurretAttrs, UnitDef};
use crate::elevation::Elevation;
use crate::ids::ObjectId;
use crate::math;
use crate::movement;
use crate::mover::{MoveGoal, MoveStatus, Mover};
use crate::shape::Shape;
use crate::units::{SU_PER_GU, gu};

use super::aim::{self, Leash, Mark};
use super::approach::{Target, Way};
use super::state::{AttackGround, AttackOrder, Auto, Behaviour, Pursuit};
use super::steps::{OrderGate, Run, Steps};
use super::travel::{approach, walk_to_remembered};
use super::world::{Known, Scan, Unit, View, World};
use super::{ActiveOrder, Order, OrderKind, kinds};
use crate::ruleset::rules;
use crate::sim::Reject;

/// How an approach stands after [`close_in`].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum Closing {
    /// The attack reaches the target: the unit stands, and phase 5e attacks.
    InRange,
    /// The unit is on its way to the target, or waits for its attack sequence to let it go.
    Approaching,
    /// The approach ended out of range: the move failed (`> AttackingObject > Failure`), or the unit is as near
    /// as it gets.
    GaveUp,
}

/// `> AttackingObject`, steps 1 to 4, one tick, against `target`, which the unit's owner sees.
/// - **In range** (`combat::reaches`), and for a unit with a turret within its arc (`combat::turret::in_arc`):
///   Locomotion = Stopping. Phase 5e aims and fires (`combat::phases`). Out of its arc, it goes on as out of range. A
///   unit that can't turn in place, with a turret whose arc is less than a full turn (the Assault Bike), stops only
///   once the target will still be in its arc where it comes to rest ([`rests_in_arc`]). Standing so, a unit whose
///   turret's arc is less than a full turn and whose base turns in place turns its hull as far as the target's centre
///   lies beyond the arc's edge (`combat::turret::hull_turn`, [`Unit::turn_hull`]), its whole bearing for a TurnAngle
///   of 0, so that its turret aims at the centre (`> AttackingObject > Algorithm` 2, Aiming: turret first, then hull);
///   it plans its way afresh (step 4) only once the target leaves Range or the arc.
/// - **Approach to a firing position** (`> AttackingObject > Algorithm` 4): a unit whose turret's arc is less than a
///   full turn, a Glider apart (`super::approach::plans`), that can't fire from where it stands, its centre within its
///   Range plus `Orders::approach_reach_gu` of the target's shape, goes the way it plans there, end heading included
///   ([`super::approach::way`], planned afresh each tick, so that it follows a target that moves): turning where it
///   stands, driving to a tile from which it can fire, or chasing a target that moves till it is in Range and arc
///   ([`follow`]). Farther out, or with no way within the planner's bound, it goes on as below. Plans made a tick
///   apart don't flip between two ways (the unit dithering, as a target that moves shifts its Range band under the
///   unit): a plan keeps the way the unit is on, standing, its move to a tile or its chase, while it is no slower than
///   the soonest by more than a tick (`super::approach::Base::on`).
/// - **Pursuit braking** (`> AttackingObject > Algorithm` 4, Pursuit braking): a unit that [`pursues`] (a turret unit
///   but a Glider, whatever its arc) and is on its straight approach to the
///   target ([`steers_at`]), the target in range and in its arc, doesn't stop: it brakes this tick (`Mover::brake`, for
///   phase 5d) only if, after a tick's braking (`movement::braking_step`), the target, gone on by the step it made in
///   the last tick (`View::motion`), would still be within Range less the margin (`Orders::pursuit_margin_ticks` of its
///   top speed: [`keeps_braking`]); else it drives on toward the target, its turret locked on it and firing. So it
///   follows a fleeing target without stopping; a target not moving away (standing, or coming closer) it brakes for
///   to a stop, then stands as above (the look-ahead's stop, below).
/// - **Approach look-ahead** (`> AttackingObject > Algorithm` 4, Approach look-ahead): a vehicle on its way to a
///   target that isn't moving away, the target in its arc, brakes from the tick in which the target will be in Range
///   within `Orders::pursuit_margin_ticks`, both going on at the velocities they have ([`stops_ahead`]), and keeps
///   braking to a stop: step 3 stops it once the target is in Range, or Pursuit braking brakes it to rest. So from top
///   speed it stops about a margin less deep inside its Range than if it began braking there. A target that moves away
///   is pursued as above; infantry stop at once, in Range, and a Glider strafes.
/// - **Halted, the target moving off**: a unit that pursues, standing in range of a target that moves, sets off after
///   it once standing wouldn't keep the target within Range less the margin ([`keeps_braking`]), as long as its way
///   is straight ([`straight_way`]: one leg, `World::straight_chase`, and no standing unit across it), so that it
///   is a chaser on its straight approach from its first tick; a way that bends would halt it again at once. An idle
///   unit's and an AttackMove's pursuits (`Pursuit`) set off so too, within their leash; Hold Position never does
///   ([`hold`]).
/// - **Out of range**: MovingToObject (`MoveGoal::Object`; phase 5c re-aims the path as the target moves), once the
///   attack sequence leaves the base free (`combat::may_move`).
/// - **In range, unable to aim from where it stands** (`> Can't aim from where it stands`; [`aim::stuck`]: its way a
///   turn where it stands that the tiles cut, or for a wheeled one with no way, a target inside its turning circles):
///   it moves to a spot from which it can ([`aim::spot`]), within `leash` (an auto-acquired target's: [`Leash`]), and
///   closes in from there; on its way it stops as soon as it can fire, and goes on though its way pass inside MinRange,
///   since the spot lies beyond it ([`attack`]'s back-off waits). A wheeled one whose approach ends as near as it gets,
///   in range but out of its arc, does the same. With no spot within a leash it gives the target up. On an order's own
///   target, with no spot near, it looks farther; hemmed in, with none there either, it does as before (**Placeholder
///   (not in the design: a unit with no spot it can aim from within the search)**): one that turns in place stands and
///   turns as far as it can, a wheeled one goes on toward the target and gives it up as near as it gets. A move to its
///   spot that fails gives the target up (`> Failure`).
///
/// `state` is the behaviour's ([`Closer`]): whether the unit's current move is this approach (its outcome is the
/// mover's status) or its move to a spot. A move that failed, or ended as near as the unit gets to a target that hasn't
/// moved since, gives the target up. A Glider strafes the target instead ([`strafe`]).
pub(super) fn close_in(unit: &mut Unit, mut state: Closer, target: &View, leash: Leash, world: &World) -> Closing {
    let Some(attrs) = unit.weapons().for_target(target.domain) else {
        return Closing::GaveUp;
    };
    if unit.glides() {
        return strafe(unit, attrs, state.chasing, target.id, target.elevation, world);
    }
    let in_range = reaches(
        attrs,
        &unit.shape(),
        world.elevation(unit),
        &target.shape,
        target.elevation,
    );
    if state.repositioning.is_some() {
        match unit.mover.status {
            // On its way it stops as soon as it can fire.
            MoveStatus::Moving if !(in_range && unit.in_arc(&target.shape) && rests_in_arc(unit, &target.shape)) => {
                return Closing::Approaching;
            }
            MoveStatus::Moving | MoveStatus::Arrived => *state.repositioning = None,
            MoveStatus::Failed | MoveStatus::TargetLost | MoveStatus::Idle => {
                *state.repositioning = None;
                return Closing::GaveUp;
            }
        }
    }
    // The approach look-ahead: a vehicle on its way, its target not moving away, brakes from the tick in which the
    // target will be in Range within the look-ahead, and keeps braking once it is, below.
    if !in_range
        && unit.mover.status == MoveStatus::Moving
        && unit.in_arc(&target.shape)
        && rests_in_arc(unit, &target.shape)
        && stops_ahead(unit, attrs, target, world)
    {
        unit.mover.brake = true;
        return Closing::Approaching;
    }
    // Pursuit braking: a chaser on its approach brakes only while braking keeps the target, else drives on, its turret
    // firing all the same; a target not moving away it brakes for to a stop (the look-ahead's stop).
    if in_range && *state.chasing && unit.in_arc(&target.shape) && pursues(unit) && steers_at(unit.mover, target.id) {
        unit.lock(Some(target.id));
        let brakes = closing(unit, target) || keeps_braking(unit, attrs, target, world);
        if !(rests_in_arc(unit, &target.shape) && brakes) {
            return Closing::InRange;
        }
        // At rest, its target standing, it stands as any unit does, below.
        if unit.mover.momentum != Vec2::ZERO || unit.mover.velocity != Vec2::ZERO || target.motion != Vec2::ZERO {
            unit.mover.brake = true;
            return Closing::InRange;
        }
    }
    // The halted case: a pursuer standing against its target sets off after it once standing wouldn't keep it, as
    // long as its way there is straight; the next tick it is a chaser on its approach, above.
    if in_range
        && !*state.chasing
        && target.motion != Vec2::ZERO
        && unit.may_move()
        && unit.in_arc(&target.shape)
        && pursues(unit)
        && !keeps_braking(unit, attrs, target, world)
        && straight_way(unit, target, world)
    {
        unit.lock(Some(target.id));
        let goal = MoveGoal::Object {
            id: target.id,
            reach: 0.0,
        };
        unit.mover.go_to(goal, None, world.tick);
        *state.chasing = true;
        return Closing::InRange;
    }
    if in_range && unit.in_arc(&target.shape) && rests_in_arc(unit, &target.shape) {
        unit.halt();
        *state.chasing = false;
        unit.lock(Some(target.id));
        // Turret first, then hull: a hull that turns in place turns as far as the turret can't reach the target's
        // centre. One that can't follows on its way (step 4).
        let turns_in_place = unit.unit_def().is_some_and(|def| def.base_def().can_turn_in_place);
        if let Some(attrs) = unit.turret().filter(|_| turns_in_place) {
            let turn = turret::hull_turn(&attrs, unit.facing, unit.pos, target.shape.centre());
            if turn != 0.0 {
                unit.turn_hull(math::wrap_angle(unit.facing + turn), target.shape.centre());
            }
        }
        return Closing::InRange;
    }
    // Step 4's Approach to a firing position: a unit with a narrow turret, near its target, goes the way it plans.
    let aim = Target {
        id: Some(target.id),
        shape: target.shape,
        elevation: target.elevation,
        motion: target.pace,
    };
    if unit.may_move()
        && let Some(way) = super::approach::way(unit, attrs, &aim, leash, world)
    {
        return follow(unit, &mut state, way, attrs, target, leash, world);
    }
    if *state.chasing {
        match unit.mover.status {
            MoveStatus::Moving => return Closing::Approaching,
            // At the end of its path, and the target moved on in that very tick: after it again.
            MoveStatus::Arrived if target.pos != unit.mover.planned_target => {}
            // As near as it gets, in range, out of its arc.
            MoveStatus::Arrived if in_range && unit.may_move() => {
                *state.chasing = false;
                return match aim::spot(unit, attrs, Mark::of(target), leash, world) {
                    Some(spot) => set_off(unit, &mut state, spot, world),
                    None => Closing::GaveUp,
                };
            }
            MoveStatus::Arrived | MoveStatus::Failed | MoveStatus::TargetLost | MoveStatus::Idle => {
                *state.chasing = false;
                return Closing::GaveUp;
            }
        }
    }
    if unit.may_move() {
        // A target it can't come round onto from here.
        if in_range && aim::stuck(unit, attrs, &target.shape, world) {
            if let Some(closing) = reposition(unit, attrs, &mut state, target, leash, world) {
                return closing;
            }
            if leash.disengages() {
                return Closing::GaveUp;
            }
        }
        // Reach 0: the approach ends when this function finds the target in range.
        let goal = MoveGoal::Object {
            id: target.id,
            reach: 0.0,
        };
        unit.mover.go_to(goal, None, world.tick);
        *state.chasing = true;
    }
    Closing::Approaching
}

/// Whether the unit takes `> AttackingObject`, step 4's Pursuit braking ([`close_in`]): it has a turret
/// (`combat::turret`), of a full turn or a limited arc, and doesn't glide.
fn pursues(unit: &Unit) -> bool {
    unit.turret().is_some() && !unit.glides()
}

/// Whether the unit's move steers it straight at the object `id`: its approach to it, on the last leg of its path as it
/// planned it, past the waypoints along the arc of a turn there (`Mover::planned_left`), not a detour round standing
/// units (`Mover::detour_end`) nor a move to a spot.
fn steers_at(mover: &Mover, id: ObjectId) -> bool {
    matches!(mover.goal, MoveGoal::Object { id: goal, .. } if goal == id)
        && mover.status == MoveStatus::Moving
        && mover.detour_end == 0
        && mover.planned_left() <= 1
}

/// Whether a halted pursuer's way to `target` is straight, so that the move it would set off on steers it at the
/// target ([`steers_at`]) from the start: its path would be one leg ([`World::straight_chase`]), and no unit standing
/// in its domain lies across it (the cause of a detour, `movement::round`). Else it would halt again on its way, and
/// set off again, from one tick to the next.
fn straight_way(unit: &Unit, target: &View, world: &World) -> bool {
    if !world.straight_chase(unit, target) {
        return false;
    }
    let Some(domain) = world.get(unit.id).map(|me| me.domain) else {
        return false;
    };
    let (me, way) = (unit.shape(), target.pos - unit.pos);
    !world.units().any(|other| {
        other.id != unit.id
            && other.id != target.id
            && other.domain == domain
            && other.motion == Vec2::ZERO
            && me.sweep(way, &other.shape).is_some()
    })
}

/// `> AttackingObject`, step 4's Pursuit braking: whether the target, attacked with `attrs`, would still be within
/// Range less the margin (`Orders::pursuit_margin_ticks` of the unit's top speed) after the unit braked for a tick
/// (`movement::braking_step`), the target going on by the step it made in the last one (`View::motion`).
fn keeps_braking(unit: &Unit, attrs: &AttackAttrs, target: &View, world: &World) -> bool {
    let (Some(def), Some(movement)) = (unit.unit_def(), unit.movement()) else {
        return true;
    };
    let step = movement::braking_step(def, movement, unit.mover, unit.pos, unit.facing, world.map);
    let me = Shape::silhouette(unit.kind, unit.pos + step, unit.facing);
    let them = target.shape.at(target.shape.centre() + target.motion);
    range_distance(attrs, &me, &them) <= max_range(attrs, world.elevation(unit), target.elevation) - margin(unit)
}

/// `> AttackingObject > Algorithm` 4, Approach look-ahead: whether a vehicle ([`closing`]) will have `target` in Range
/// within the look-ahead (`Orders::pursuit_margin_ticks`), both going on at the velocities they have: the unit by the
/// step it made in the last tick (`Mover::velocity`), the target by its own (`View::motion`). Range alone: MinRange
/// is left to its own handling.
fn stops_ahead(unit: &Unit, attrs: &AttackAttrs, target: &View, world: &World) -> bool {
    if !closing(unit, target) {
        return false;
    }
    let ticks = rules().tuning.orders.pursuit_margin_ticks as f32;
    let me = Shape::silhouette(unit.kind, unit.pos + unit.mover.velocity * ticks, unit.facing);
    let them = target.shape.at(target.shape.centre() + target.motion * ticks);
    range_distance(attrs, &me, &them) <= max_range(attrs, world.elevation(unit), target.elevation)
}

/// Whether the unit is a vehicle closing on `target`, for the approach look-ahead ([`stops_ahead`]): neither infantry,
/// which stops at once, nor a Glider, which never stops, and the target isn't moving away from it (standing, or
/// coming closer, by the step it made in the last tick).
fn closing(unit: &Unit, target: &View) -> bool {
    let vehicle = unit.unit_def().is_some_and(|def| !def.base.is_infantry()) && !unit.glides();
    vehicle && target.motion.dot(target.pos - unit.pos) <= 0.0
}

/// Pursuit braking's margin ([`keeps_braking`]), su: `Orders::pursuit_margin_ticks` of the unit's top speed. The
/// approach to a firing position takes a stop against a target that moves only within Range less it
/// (`super::approach::Base::margin`).
pub(super) fn margin(unit: &Unit) -> f32 {
    let ticks = rules().tuning.orders.pursuit_margin_ticks as f32;
    unit.max_speed() * unit.mover.speed_factor * ticks
}

/// The parts of a behaviour's state that [`close_in`] works on: an Attack's ([`AttackOrder::closer`]), or a pursuit's
/// ([`Pursuit::closer`]: an idle unit's, an AttackMove's or a Patrol's).
pub(super) struct Closer<'a> {
    /// The unit's current move is the approach to the target.
    pub chasing: &'a mut bool,
    /// The unit's current move takes it to this spot, from which it can bring its weapon to bear on the
    /// target ([`aim::spot`]).
    pub repositioning: &'a mut Option<Vec2>,
}

impl AttackOrder {
    /// Its parts that [`close_in`] works on.
    pub(super) fn closer(&mut self) -> Closer<'_> {
        Closer {
            chasing: &mut self.chasing,
            repositioning: &mut self.repositioning,
        }
    }
}

impl Pursuit {
    /// Its parts that [`close_in`] works on.
    pub(super) fn closer(&mut self) -> Closer<'_> {
        Closer {
            chasing: &mut self.chasing,
            repositioning: &mut self.repositioning,
        }
    }
}

/// [`close_in`]'s unit, in range of `target` but unable to bring its weapon to bear on it from where it stands, sets
/// off for a spot from which it can, if it finds one within `leash` ([`aim::spot`]): `None` if it finds none, and else
/// how its approach stands.
fn reposition(
    unit: &mut Unit,
    attrs: &AttackAttrs,
    state: &mut Closer,
    target: &View,
    leash: Leash,
    world: &World,
) -> Option<Closing> {
    let spot = aim::spot(unit, attrs, Mark::of(target), leash, world)?;
    Some(set_off(unit, state, spot, world))
}

/// [`close_in`]'s unit, unable to fire from where it stands, follows `way`, its plan to a firing position
/// ([`super::approach::way`]), planned afresh each tick. Turning where it stands, it stops, locks the target and asks
/// phase 5d to turn its hull in place to its plan's heading ([`Unit::turn_hull`]), unless the tiles cut that turn
/// ([`aim::stuck`]): it then moves to a spot from which it can aim ([`reposition`]), as one in range of a target it
/// can't aim at from where it stands does ([`close_in`]). Driving, it moves to the tile's centre the plan names
/// ([`drive`]). A base that can't turn in place, at speed with the target in its arc,
/// would coast out of the arc if it stopped ([`rests_in_arc`]): it drives on. Chasing
/// ([`super::approach::Plan::chase`]), it moves at the target as [`close_in`] does when it has no plan, its goal set
/// only when that changes; once the target is in Range and arc, Pursuit braking follows it ([`close_in`]).
fn follow(
    unit: &mut Unit,
    state: &mut Closer,
    way: Way,
    attrs: &AttackAttrs,
    target: &View,
    leash: Leash,
    world: &World,
) -> Closing {
    if way.plan.chase {
        let goal = MoveGoal::Object {
            id: target.id,
            reach: 0.0,
        };
        if unit.mover.goal != goal || unit.mover.status != MoveStatus::Moving {
            unit.mover.go_to(goal, None, world.tick);
        }
        *state.chasing = true;
        return Closing::Approaching;
    }
    let Some(to) = way.plan.to else {
        if !rests_in_arc(unit, &target.shape) {
            return Closing::Approaching;
        }
        if aim::stuck(unit, attrs, &target.shape, world) {
            if let Some(closing) = reposition(unit, attrs, state, target, leash, world) {
                return closing;
            }
            if leash.disengages() {
                return Closing::GaveUp;
            }
        }
        unit.halt();
        *state.chasing = false;
        unit.lock(Some(target.id));
        unit.turn_hull(way.plan.heading, target.shape.centre());
        return Closing::InRange;
    };
    drive(unit, &way, to, world);
    *state.chasing = false;
    Closing::Approaching
}

/// The unit drives to `to`, the centre of the tile its way to a firing position, `way`, fires from
/// ([`super::approach::Plan::to`]), an Attack's ([`follow`]) or an Attack Ground's (`super::attack_ground`): its goal
/// set only when that changes, so that its path isn't planned afresh each tick; a base that can't turn in place is
/// handed a new way's tiles as its path, even to the same tile ([`super::approach::Way`]), as the one the mover would
/// plan ignores the heading it arrives with: the path that was priced ([`super::approach::Way::path`]), its first
/// waypoint where its first step passes that tile rather than the tile's centre. A way that arrives with the target in
/// Range and arc, its heading as it comes (no turn there), isn't braked for its end ([`crate::mover::Mover::through`]):
/// the unit drives on until the target is in Range and arc, and step 3 stops it there, as it stops any unit
/// ([`close_in`]; `systems/controls/command_behaviors.md > AttackingObject > Algorithm`); one that ends in a turn
/// there is braked for.
pub(super) fn drive(unit: &mut Unit, way: &Way, to: Vec2, world: &World) {
    let goal = MoveGoal::Point(to);
    // A new way's tiles go to the mover even to the tile it drives to: the way there sets the heading it arrives with.
    if unit.mover.goal != goal || unit.mover.status != MoveStatus::Moving || !way.tiles.is_empty() {
        unit.mover.go_to(goal, None, world.tick);
        // Its path from where it stands: the way's tiles past its own, as they were priced.
        if way.tiles.len() > 1
            && let Some(grid) = world.plan_grid(unit)
        {
            unit.mover
                .follow_way(way.path(grid, unit.pos), to, world.knowledge_version(unit.owner));
        }
    }
    unit.mover.through = way.plan.turn == 0.0;
}

/// The unit sets off for `spot` ([`aim::go`]), its move to it now the behaviour's ([`Closer::repositioning`]).
fn set_off(unit: &mut Unit, state: &mut Closer, spot: Vec2, world: &World) -> Closing {
    aim::go(unit, spot, world);
    *state.repositioning = Some(spot);
    *state.chasing = false;
    Closing::Approaching
}

/// Step 2's "Locomotion = Stopping" for a unit that can't turn in place (FixedTurnRadiusMovement,
/// `movement::wheeled`) and fights from a turret whose arc is less than a full turn: the Assault Bike and the
/// Raptor. Stopping, it brakes straight along its facing by Deceleration (`systems/combat.md >
/// LocomotionOrientationConstraints[FixedTurnRadiusMovement]`; `Wheeled::coast`), so a target
/// that has just come into its arc as it turns toward it slips out again as it coasts on, and step 4 sends it after
/// the target, round and round, until its move ends as near as it gets and it gives up without firing. So it stops only
/// where the target will still be in its arc at rest: `aim` from the point it comes to rest at if it brakes now, at its
/// speed (the coast's steps, `speed − Deceleration`, `speed − 2 × Deceleration`, … while above 0, along its facing, or
/// against it backing up), its facing as it is ([`coast`]). True for every other unit ([`brakes_into_arc`]), which
/// stops where it stands. For one at rest it is the arc as it stands, `Unit::in_arc`'s.
pub(super) fn rests_in_arc(unit: &Unit, aim: &Shape) -> bool {
    let Some((decel, attrs)) = unit.unit_def().and_then(brakes_into_arc) else {
        return true;
    };
    let rest = unit.pos + coast(unit.mover.momentum, unit.facing, decel);
    turret::in_arc(&attrs, unit.facing, rest, aim)
}

/// How far a unit that brakes into its arc ([`brakes_into_arc`]), moving by `momentum` facing `facing`, coasts on if it
/// brakes now by `decel`, its Deceleration: the coast's steps, `speed − decel`, `speed − 2 × decel`, … while above 0,
/// along its facing, or against it backing up. [`rests_in_arc`] reckons its stop by it, and so does the approach's
/// chase (`super::approach`).
pub(super) fn coast(momentum: Vec2, facing: f32, decel: f32) -> Vec2 {
    let ahead = math::facing_vector(facing);
    let (mut speed, mut braking) = (momentum.length() - decel, 0.0);
    while speed > 0.0 {
        braking += speed;
        speed -= decel;
    }
    let way = if momentum.dot(ahead) < 0.0 { -1.0 } else { 1.0 };
    ahead * (braking * way)
}

/// The Deceleration (one the design leaves out reached within the tick) and the turret of a unit type that
/// takes [`rests_in_arc`]'s rule: FixedTurnRadiusMovement, and a turret whose arc is less than a full turn
/// (`combat::turret::full_turn`); `None` for every other type.
pub(super) fn brakes_into_arc(def: &UnitDef) -> Option<(f32, TurretAttrs)> {
    let (MovementAttrs::FixedTurnRadius { deceleration, .. }, Some(attrs)) = (def.movement, def.turret) else {
        return None;
    };
    (!turret::full_turn(&attrs)).then(|| (deceleration.unwrap_or(f32::INFINITY), attrs))
}

/// `> AttackingObject`, GliderMovement exception. One tick of a Glider's [`close_in`] on the object `id`, which stands
/// at `elevation`, attacking with `attrs`: its turret, if it has one, locks the target for the whole run, and its move
/// is a strafing run at the target (`Mover::strafe`, `movement::glider`) out to its attack's Range
/// (`factions/cults/units/sparrow.md > Flight rules`; phase 5e fires, `combat::turret`). `chasing` says whether the
/// unit's current move is this run.
fn strafe(
    unit: &mut Unit,
    attrs: &AttackAttrs,
    chasing: &mut bool,
    id: ObjectId,
    elevation: Elevation,
    world: &World,
) -> Closing {
    unit.lock(Some(id));
    let goal = MoveGoal::Object { id, reach: 0.0 };
    if !*chasing || unit.mover.goal != goal || unit.mover.strafe.is_none() {
        unit.mover.go_to(goal, None, world.tick);
        unit.mover.strafe(max_range(attrs, world.elevation(unit), elevation));
        *chasing = true;
    }
    Closing::Approaching
}

/// `> AttackingObject`: one tick of an Attack order on `id`, as the unit's owner knows the target ([`World::known`]).
/// Returns whether the behaviour is complete.
/// - Step 5: the target is destroyed (the removal path completes the order, `Sim::remove_objects`), or the unit can't
///   attack it at all (phase 5e dropped it, or the unit has no attack).
/// - Step 6, **target lost from vision**: once the owner has seen the target while the order ran
///   ([`AttackOrder::seen`]), the target no longer visible to it (`World::sees`: the fog delay of the tiles that just
///   left sight counts as seen) ends the order (`orders::update`). That holds for a structure that the fog closes over
///   too, which the owner remembers then. A unit the owner doesn't see as the order begins (a queued Attack whose
///   target left sight before its turn: units aren't remembered) completes the order at once.
/// - **A remembered target** (`core/vision.md > Explored > Targeting remembered objects`): the owner remembers it (a
///   structure) but hasn't seen it since the order began. The unit walks to where it last saw it
///   ([`walk_to_remembered`]), with nothing engaged, so that phase 5e reads nothing of it. Once the owner sees its
///   place without it, the order ends (`Sim::follow_targets`). A walk that ends without the owner seeing it ends the
///   order.
/// - **The Riot Shield**: while the unit may not attack, the order is on hold: the unit follows the target as a Move to
///   it would ([`approach`]), and the order never completes for it.
/// - **A target inside the unit's MinRange**: [`too_close`].
/// - **A target it can't bring its weapon to bear on from where it stands**: it repositions, with no leash
///   ([`close_in`]).
/// - `> Failure`: the approach gave up ([`Closing::GaveUp`]), and the order completes. **The target it gave up waits
///   for the idle unit too** (`auto`; `> BaseAutoTargeting > Unreachable auto-targets`): idle from this tick on, the
///   unit doesn't acquire that target for `Orders::give_up_retry_ticks`. A queued order that starts instead resets it
///   (`orders::update`).
pub(super) fn attack(unit: &mut Unit, id: ObjectId, state: &mut AttackOrder, auto: &mut Auto, world: &World) -> bool {
    // Out of ammo with its Attack standing, it flies home to rearm (`AttackOrder::home`): the order ends only as its
    // target is destroyed (the removal path) or as it goes in, which wipes its orders (`Sim::step_entries`).
    if let Some(home) = &mut state.home {
        if !std::mem::replace(&mut home.flying, true) {
            unit.engage(None);
            home.entry = super::enter::begin(home.tunnel, unit, world);
        }
        super::enter::run(home.tunnel, &mut home.entry, unit, world);
        return false;
    }
    let target = match world.known(unit.owner, id) {
        Known::Seen(target) => target,
        Known::Remembered { position } if !state.seen => {
            unit.engage(None);
            return walk_to_remembered(unit, &mut state.remembered, position, world);
        }
        // Lost from vision, or a unit out of sight as the order began.
        Known::Remembered { .. } | Known::Gone => {
            unit.engage(None);
            unit.halt();
            return true;
        }
    };
    state.seen = true;
    if !unit.may_attack {
        state.remembered = false;
        state.chasing = false;
        state.backing_off = None;
        let follow = state.on_hold.get_or_insert_with(Default::default);
        approach(unit, id, follow, world);
        return false;
    }
    // Back from the walk to a remembered target, from behind the shield, or released from a disable: the unit engages
    // its target again (the move it was on isn't the approach of `close_in`).
    if std::mem::take(&mut state.remembered) | state.on_hold.take().is_some() | std::mem::take(&mut state.shut_down) {
        unit.engage(Some(id));
    }
    // A unit backing off engages nothing (`too_close`).
    let engaged = unit.attack.as_ref().is_some_and(|attack| attack.target == Some(id));
    if !engaged && state.backing_off.is_none() {
        if state.chasing {
            unit.mover.stop();
        }
        return true;
    }
    // A Glider can't back off: its passes carry it through and away. Placeholder (not in the design: a
    // Glider's target inside its MinRange; the Sparrow has none).
    if let Some(attrs) = unit.weapons().for_target(target.domain).filter(|_| !unit.glides()) {
        let from = TooNear {
            target: Some(id),
            pos: target.pos,
            distance: range_distance(attrs, &unit.shape(), &target.shape),
            elevation: target.elevation,
        };
        // A unit on its way to a spot to aim from (`close_in`) goes on there though its way pass inside
        // MinRange: the spot lies beyond it (`orders::aim`).
        if state.repositioning.is_none()
            && let Some(complete) = too_close(unit, attrs, state.back_off(), from, world)
        {
            return complete;
        }
    }
    match close_in(unit, state.closer(), target, Leash::Free, world) {
        Closing::InRange | Closing::Approaching => false,
        Closing::GaveUp => {
            unit.engage(None);
            *auto = Auto::Watching {
                ignored: Some((id, world.tick.saturating_add(rules().tuning.orders.give_up_retry_ticks))),
            };
            true
        }
    }
}

/// The parts of an order's state that [`too_close`] works on: an Attack's ([`AttackOrder::back_off`]), or an Attack
/// Ground's ([`AttackGround::back_off`]).
pub(super) struct BackOff<'a> {
    /// The unit's current move is the order's approach to its target: an Attack's chase ([`close_in`]), an Attack
    /// Ground's walk into range.
    pub approaching: &'a mut bool,
    /// The unit's current move is its back-off from the target, which stood at this point as it began; the unit
    /// engages nothing meanwhile ([`AttackOrder::backing_off`]).
    pub backing_off: &'a mut Option<Vec2>,
    /// The order can't be carried out ([`AttackOrder::too_close`]).
    pub too_close: &'a mut bool,
}

impl AttackOrder {
    /// Its parts that [`too_close`] works on.
    pub(super) fn back_off(&mut self) -> BackOff<'_> {
        BackOff {
            approaching: &mut self.chasing,
            backing_off: &mut self.backing_off,
            too_close: &mut self.too_close,
        }
    }
}

impl AttackGround {
    /// Its parts that [`too_close`] works on.
    pub(super) fn back_off(&mut self) -> BackOff<'_> {
        BackOff {
            approaching: &mut self.moving,
            backing_off: &mut self.backing_off,
            too_close: &mut self.too_close,
        }
    }
}

/// The object that the order `active` backs off from ([`too_close`]): an Attack's target, while the unit backs off
/// from it. Its turret keeps the lock on it meanwhile (`orders::turret::run`).
pub(super) fn backing_off_from(active: &ActiveOrder) -> Option<ObjectId> {
    match (active.order.kind, &active.state) {
        (OrderKind::Attack(id), Behaviour::Attack(state)) => state.backing_off.map(|_| id),
        _ => None,
    }
}

/// What a unit backs off from ([`too_close`]): an Attack's target object, or an Attack Ground's location.
#[derive(Copy, Clone, Debug)]
pub(super) struct TooNear {
    /// The object, or `None` for a location.
    pub target: Option<ObjectId>,
    /// Where it is: the object's centre, or the location itself.
    pub pos: Vec2,
    /// How far it is from the unit, as Range measures (`systems/combat.md > Range Measurement`): from its centre to
    /// the object's shape (`combat::range_distance`), or to the point.
    pub distance: f32,
    /// The elevation there, for the ElevationModifier on the Range.
    pub elevation: Elevation,
}

impl TooNear {
    /// The unit engages it again, the back-off over: the object, or the location.
    fn engage(&self, unit: &mut Unit) {
        match self.target {
            Some(id) => unit.engage(Some(id)),
            None => unit.engage_ground(self.pos),
        }
    }
}

/// `> AttackingObject > Target inside MinRange`: one tick of an Attack order ([`attack`]) whose target, `from`, is
/// inside the unit's MinRange or which is backing off from it; and of an Attack Ground's, alike
/// (`orders::attack_ground`). `state` is the order's ([`BackOff`]). Returns `None` when the rule has nothing to do this
/// tick: the order attacks as ever, its target engaged. Else, whether the order is complete.
/// - **Backing off**: the unit walks straight away from the target ([`back_off_spot`]) once its attack sequence lets it
///   move (`combat::may_move`), never beyond Range. **Meanwhile it engages nothing**, so that phase 5e doesn't aim at
///   the target the moment it is in the band, holding the unit there; it engages it again as the back-off ends, or as
///   the target leaves its Range (the order goes after it, [`close_in`]). **Its turret**, if it has one, locks an
///   object it backs off from, and keeps it through the back-off ([`backing_off_from`], `orders::turret::run`).
/// - A back-off that ended with the target still inside starts again if the target moved meanwhile; if it didn't, the
///   unit is as far as it gets from it.
/// - **A unit that can't move** (`Mover::can_move`) or can't back off fails the order with feedback. Behaviours don't
///   report: it marks the order ([`BackOff::too_close`]), and the step right after this phase ends it with a
///   `SimEvent::TargetTooClose`, or a `SimEvent::LocationTooClose` for a location (`Sim::step_too_close`).
pub(super) fn too_close(
    unit: &mut Unit,
    attrs: &AttackAttrs,
    state: BackOff,
    from: TooNear,
    world: &World,
) -> Option<bool> {
    if !inside_min_range(attrs, from.distance) {
        if state.backing_off.is_none() {
            return None;
        }
        let within = from.distance <= max_range(attrs, world.elevation(unit), from.elevation);
        if within && unit.mover.status == MoveStatus::Moving {
            // On to MinRange + 1 grid unit.
            return Some(false);
        }
        *state.backing_off = None;
        from.engage(unit);
        return None;
    }
    if !unit.mover.can_move(unit.max_speed()) {
        *state.backing_off = None;
        unit.engage(None);
        unit.halt();
        *state.approaching = false;
        *state.too_close = true;
        return Some(false);
    }
    if std::mem::take(state.approaching) {
        // It came too close while the unit went for it.
        unit.mover.stop();
    }
    if let Some(stood) = *state.backing_off {
        if unit.mover.status == MoveStatus::Moving {
            return Some(false);
        }
        if from.pos == stood {
            // It can't back off: it fails as a unit that can't move does.
            *state.backing_off = None;
            unit.engage(None);
            unit.halt();
            *state.too_close = true;
            return Some(false);
        }
    }
    if unit.may_move() {
        let spot = back_off_spot(unit, attrs, from.pos, from.distance, from.elevation, world);
        unit.mover.go_to(MoveGoal::Point(spot), None, world.tick);
        *state.backing_off = Some(from.pos);
        unit.engage(None);
        if from.target.is_some() {
            unit.lock(from.target);
        }
    }
    Some(false)
}

/// Where a unit backs off to from a target at `from` inside its MinRange, `distance` space units from it as Range
/// measures ([`too_close`], for an object or a location): straight away from it (straight back from one right on top of
/// it), as far as to bring that distance to MinRange + `Orders::back_off_gu` (1 grid unit), never beyond Range (against
/// a target at `elevation`), where the unit attacks once its back-off ends. Within the map; the path ends as near as
/// the unit gets (`> MovingToLocation > Unreachable target location`).
fn back_off_spot(
    unit: &Unit,
    attrs: &AttackAttrs,
    from: Vec2,
    distance: f32,
    elevation: Elevation,
    world: &World,
) -> Vec2 {
    let near = gu(attrs.min_range);
    let far = max_range(attrs, world.elevation(unit), elevation).max(near);
    let to = (near + gu(rules().tuning.orders.back_off_gu)).min(far);
    let away = (unit.pos - from)
        .try_normalize()
        .unwrap_or_else(|| -math::facing_vector(unit.facing));
    let size = Vec2::new(world.map.width() as f32, world.map.height() as f32) * SU_PER_GU;
    (unit.pos + away * (to - distance).max(1.0)).clamp(Vec2::ZERO, size)
}

/// `> HoldingPosition`, `> BaseAutoTargeting > Active during HoldPosition`: one tick. Locomotion stays Stationary:
/// the unit never moves. It engages the best ValidTarget within weapon range ([`World::pick`]) and disengages at
/// once when that target leaves range (or is no longer valid). A non-turret unit that can't turn in place engages
/// only what it already faces. A unit that can't attack now (its Riot Shield is up) holds without a target.
///
/// **A unit with a turret** engages nothing from its base: its turret continues scanning autonomously and engaging
/// targets within range and arc (`> HoldingPosition` 2), which
/// its turret's own behaviour does (`orders::turret`).
pub(super) fn hold(unit: &mut Unit, target: &mut Option<ObjectId>, world: &World) {
    if unit.turret().is_some() {
        if target.take().is_some() {
            unit.engage(None);
        }
        return;
    }
    let weapons = unit.weapons();
    if !weapons.armed() {
        if target.take().is_some() {
            unit.engage(None);
        }
        return;
    }
    if let Some(id) = *target {
        let keeps = world.get(id).is_some_and(|t| {
            (weapons.for_target(t.domain))
                .is_some_and(|attrs| world.valid_target(unit, attrs, t) && world.within(unit, attrs, Scan::Weapon, t))
        });
        if !keeps {
            unit.engage(None);
            *target = None;
        }
    }
    if target.is_none() {
        // A unit has a turret by its own TurretAttributes, not by its base's CanHaveTurret.
        let facing_only = unit
            .unit_def()
            .is_some_and(|def| !def.has_turret() && !def.base_def().can_turn_in_place);
        *target = world.pick(unit, Scan::Weapon, facing_only, |_| true);
        if target.is_some() {
            unit.engage(*target);
        }
    }
}

/// `> BaseAutoTargeting > Active during Idle`: one tick of a unit with no order at all.
/// - **Watching**: it scans for ValidTarget enemies within its acquisition reach and acquires the best
///   ([`World::pick`]); where it stands then is its IdleOrigin. A move or a target left over from an order that ended
///   ends here too. A unit with a turret locks it on the enemy it acquires (`> BaseAutoTargeting`).
/// - **Engaging**: AttackingObject on the acquired enemy ([`close_in`]). Farther than IdleLeashDistance from the
///   IdleOrigin, it disengages and returns there (MovingToLocation). A spot it repositions to lies within that leash.
///   A target it can't get to is left alone for `Orders::give_up_retry_ticks`.
/// - **Returning**: no scanning (`> Not active during`: Move); idle again once the move ends.
pub(super) fn idle(unit: &mut Unit, auto: &mut Auto, world: &World) {
    // Returning → Watching → Engaging at most: each pass moves on by one.
    for _ in 0..3 {
        match *auto {
            Auto::Watching { ignored } => {
                unit.halt();
                if unit.attack.as_ref().is_some_and(|attack| attack.target.is_some()) {
                    unit.engage(None);
                }
                let ignored = ignored.filter(|&(_, until)| world.tick < until);
                *auto = Auto::Watching { ignored };
                let skip = ignored.map(|(id, _)| id);
                // `> Responding to attack while idle`: the enemy that hit it, wherever it stands, ahead of the scan.
                let answered = (unit.attacked_by)
                    .filter(|&id| world.auto_targeting && Some(id) != skip)
                    .filter(|&id| {
                        (world.get(id)).is_some_and(|t| {
                            (unit.weapons().for_target(t.domain)).is_some_and(|a| answers(unit, a, t, world))
                        })
                    });
                let picked = || world.pick(unit, Scan::Sight, false, |c| Some(c.view.id) != skip);
                let Some(target) = answered.or_else(picked) else {
                    return;
                };
                unit.engage(Some(target));
                unit.lock(Some(target));
                *auto = Auto::Engaging {
                    pursuit: Pursuit::new(target),
                    origin: unit.pos,
                    answering: answered.is_some(),
                };
            }
            Auto::Engaging {
                mut pursuit,
                origin,
                answering,
            } => {
                // `> Responding to attack while idle`: it engages as for any auto-acquired target, within its leash; so
                // the attacker it answers stays its target beyond the reach, while alive, seen and a ValidTarget.
                let target = world.get(pursuit.target).filter(|t| {
                    unit.weapons()
                        .for_target(t.domain)
                        .is_some_and(|attrs| match answering {
                            true => answers(unit, attrs, t, world),
                            false => world.valid_target(unit, attrs, t) && world.within(unit, attrs, Scan::Sight, t),
                        })
                });
                let Some(target) = target else {
                    unit.engage(None);
                    if pursuit.chasing {
                        unit.mover.stop();
                    }
                    *auto = Auto::default();
                    continue;
                };
                if unit.pos.distance(origin) > gu(rules().tuning.orders.idle_leash_gu) {
                    if unit.may_move() {
                        unit.engage(None);
                        unit.mover.go_to(MoveGoal::Point(origin), None, world.tick);
                        *auto = Auto::Returning;
                    }
                    return;
                }
                *auto = match close_in(unit, pursuit.closer(), target, Leash::Idle(origin), world) {
                    Closing::InRange | Closing::Approaching => Auto::Engaging {
                        pursuit,
                        origin,
                        answering,
                    },
                    Closing::GaveUp => {
                        unit.engage(None);
                        Auto::Watching {
                            ignored: Some((
                                pursuit.target,
                                world.tick.saturating_add(rules().tuning.orders.give_up_retry_ticks),
                            )),
                        }
                    }
                };
                return;
            }
            Auto::Returning => {
                if unit.mover.status == MoveStatus::Moving {
                    return;
                }
                *auto = Auto::default();
            }
        }
    }
}

/// `> BaseAutoTargeting > Responding to attack while idle`: whether the idle unit answers `view`, an enemy that hit it,
/// wherever it stands: a ValidTarget for it (one it can hit, seen by its player), beyond its MinRange, which
/// auto-targeting skips (`> Targets inside MinRange`).
fn answers(unit: &Unit, attrs: &AttackAttrs, view: &View, world: &World) -> bool {
    world.valid_target(unit, attrs, view) && !inside_min_range(attrs, range_distance(attrs, &unit.shape(), &view.shape))
}

/// `systems/controls/command_behaviors.md > AttackingObject`: its start engages the target (`run::start`).
impl Steps for kinds::Attack {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, id: ObjectId) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_attack(gate.player, units, id, gate.queue)
    }

    fn start(&self, _order: &Order, _id: ObjectId, unit: &mut Unit, _world: &World) -> Behaviour {
        unit.mover.stop();
        Behaviour::Attack(AttackOrder::default())
    }

    fn run(&self, _order: &mut Order, id: ObjectId, state: &mut Behaviour, cx: &mut Run) -> bool {
        let Behaviour::Attack(state) = state else {
            return true;
        };
        attack(cx.unit, id, state, cx.auto, cx.world)
    }
}

/// `systems/controls/command_behaviors.md > HoldingPosition`: no goal; it never completes, only a new command ends it.
impl Steps for kinds::Hold {
    fn start(&self, _order: &Order, _: (), unit: &mut Unit, _world: &World) -> Behaviour {
        unit.mover.stop();
        Behaviour::Hold { target: None }
    }

    fn run(&self, _order: &mut Order, _: (), state: &mut Behaviour, cx: &mut Run) -> bool {
        let Behaviour::Hold { target } = state else {
            return true;
        };
        hold(cx.unit, target, cx.world);
        false
    }
}

/// `systems/controls/command_behaviors.md > StoppingBehavior`: no goal, infinite deceleration stopping the unit at
/// once, and complete when stopped: the defaults. Its start also clears the turret's LockedTarget (`run::start`).
impl Steps for kinds::Stop {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::ObjectKind;

    /// A Bike chasing its target round a corner, which it turns on waypoints along the arc of its turn in place of the
    /// corner's (`Mover::turn_end`, `movement::turns`): it isn't on its straight approach, and doesn't brake for
    /// Pursuit braking, while the corner's turn lies ahead; it is from the leg after the turn on, its last as planned.
    /// On a turn onto a last leg handed it (`Mover::turn_onto`), whose waypoints stand in for none of the path's, it is
    /// at once.
    #[test]
    fn a_chaser_steers_at_its_target_on_its_last_planned_leg_past_the_waypoints_of_a_turn() {
        let target = ObjectId(2);
        let end = Vec2::new(160.0, 480.0);
        let chasing = |path: &[Vec2]| {
            let mut mover = Mover::default();
            mover.go_to(MoveGoal::Object { id: target, reach: 0.0 }, None, 1);
            mover.follow(path.to_vec(), end, 0);
            mover
        };
        // The corner at (160, 0) gave way to three waypoints along the turn south: the path's last leg, to the
        // target, begins at the third.
        let arc = [Vec2::new(110.0, 7.0), Vec2::new(146.0, 32.0), Vec2::new(160.0, 66.0)];
        let mut round = chasing(&[Vec2::ZERO, arc[0], arc[1], arc[2], end]);
        round.turn_end = 4;
        for next in 1..=3 {
            round.next = next;
            assert!(!steers_at(&round, target), "heading for waypoint {next} of the turn");
        }
        round.next = 4;
        round.end_turn();
        assert!(steers_at(&round, target), "on the leg after the turn");
        let mut onto = chasing(&[Vec2::ZERO, arc[0], arc[1], end]);
        (onto.turn_end, onto.turn_onto) = (3, true);
        assert!(steers_at(&onto, target), "turning onto its one leg");
        assert!(!steers_at(&onto, ObjectId(3)), "another object");
    }

    /// The types whose units stop only where the target will still be in their turret's arc at rest
    /// ([`brakes_into_arc`]): the wheeled ones with a turret narrower than a full turn, the Assault Bike (40°) and the
    /// Raptor (60°). Not the Seeker or the Twister, whose
    /// turrets turn all the way round, nor a unit that turns in place (the Hand of Heaven keeps its hull aim) or flies
    /// (a Glider strafes): every other turret unit keeps step 4 as it was.
    #[test]
    fn only_wheeled_units_with_a_narrow_turret_brake_into_their_arc() {
        let taking: Vec<ObjectKind> = (ObjectKind::ALL.iter().copied())
            .filter(|kind| (kind.def().unit.as_ref()).and_then(brakes_into_arc).is_some())
            .collect();
        assert_eq!(taking, [ObjectKind::Raptor, ObjectKind::AssaultBike]);
        let bike = ObjectKind::AssaultBike.def().unit.as_ref().and_then(brakes_into_arc);
        assert_eq!(
            bike.map(|(decel, turret)| (decel, turret.turn_angle)),
            Some((crate::units::per_sec2(1920.0), 40.0 * math::PI / 180.0))
        );
    }
}
