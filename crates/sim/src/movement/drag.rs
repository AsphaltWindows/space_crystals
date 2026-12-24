//! DragMovement — `systems/units.md > DragMovement`, `systems/units.md > HoverVehicle`: the model of the units that
//! keep their velocity from tick to tick ([`Mover::momentum`]). It replaces only the part of a unit's tick
//! (`docs/movement.md > 6.3`, `docs/movement.md > 6.7`): path following, lane seeking, the rules after the sweep,
//! yielding and stuck detection are shared with every other model (`super::follow`).
//!
//! **The integration scheme**, fixed, once per tick, in this order:
//! 1. **Turn** towards the step the unit wants to make (below), at most TurnRate (`systems/combat.md >
//!    LocomotionOrientationConstraints[DragMovement]`: the unit turns at TurnRate whatever it does, and never stands
//!    to turn). The forward thrust is three quarters of the Drone's, so it faces the way it pushes: along its
//!    path in the open, along a blocker's face while it goes round it.
//! 2. **Drag**: `v ← v × keep`, `keep = (1 − DragRatio)^(16 / ticks a second)` (the design's DragRatio is a frame's at
//!    16 frames a second, so a second keeps as much at any rate of ticks), DragRatio doubled while the tile under the
//!    unit's centre is Rugged. The thrust a tick is the design's scaled by `(1 − keep) / DragRatio`.
//! 3. **Thrust**: `v ← v + a`, where `a` is the thrust that brings `v` nearest to the velocity the unit wants
//!    ([`Drag::thrust`]): OmniDirectionalAcceleration any way, plus up to ForwardAcceleration along the facing
//!    only. Steps 2 and 3 together are `v ← v + a − DragRatio × v`: the drag is taken on the velocity the tick
//!    began with, so thrust and drag balance at `(Omni + Forward) / DragRatio`, the design's MaxSpeed
//!    (6 su per tick for the Drone, 3 on Rugged).
//! 4. **Position**: `pos ← pos + v`, as far as tiles and units allow. If the move runs into an obstacle, the blocked
//!    part is dropped and the velocity is set to 0 (`systems/units.md > UnitCollision > Collision Response
//!    (Un-sticking)`): all of it, not only the part into the obstacle. So a unit pressed against an obstacle creeps
//!    along it at one tick's acceleration. A unit it passes through is no obstacle.
//!
//! **What the unit wants** is the step a unit without momentum would take ([`Drag::drive`]): the shared rules
//! turn the way to the steering waypoint into a step of the **approach speed** (lane steps, slides, steps around
//! a blocker), and the thrust steers the velocity towards that step. So a hover unit goes around what the others
//! go around, a little wider.
//!
//! **Braking and arrival** ([`approach_speed`]): the unit brakes by thrusting against its motion, with the
//! omni-directional thrust alone, as it faces the way it goes (it doesn't turn its back to its goal to brake with its
//! forward thrust: the design doesn't say it would). The approach speed is the highest speed from which that braking
//! still stops it within the path that remains, so **braking begins when the stopping distance reaches the remaining
//! path**, and the last step lands exactly on the goal at a speed one tick of braking takes away: no overshoot, no
//! oscillation. It plans with 15/16 of that thrust ([`PLANNED_BRAKE`]). From top speed the Drone, with its current
//! numbers, begins to brake 48 su before its goal (one more step, then 42 su and 20 ticks of braking), and stops
//! within 42 su and 19 ticks when it is stopped ([`tests`]).
//!
//! **Without a goal** ([`Drag::coast`]) a unit that still has momentum brakes to a stop the same way, moving
//! meanwhile (`Locomotion::Stopping`): a Stop order, an arrival within reach of an object, a failed move. It is
//! one of the ways a unit without a goal moves, with a sidestep, a doorway and a step off a unit it overlaps
//! (invariants I5 and I7).
//!
//! **Braking by drag alone** ([`Terms::drag_only`]): the air HoverCraft (`UnitBaseDef::brakes_by_drag`;
//! `systems/units.md > DragMovement`; `systems/units.md > HoverCraft`) never thrust against their motion to brake.
//! Without a goal such a unit drifts, its velocity kept by the drag alone, `v ← v × (1 − DragRatio)`, and **Placeholder
//! (not in the design: how a unit braking by drag alone comes to rest)**: it holds still once a frame's thrust at the
//! design's 16 frames a second takes all its drag leaves (the HoverCraft; [`Drag::braking`]), so as soon a second at
//! any rate of ticks. From top speed the Hornet (4.5 su a tick, DragRatio 0.05) drifts 82.2 su in 85 ticks, about the
//! `v × keep / (1 − keep)` of 83.2 su its DragRatio gives, where braking with its thrust would stop it within 61 su in
//! 43 ticks ([`tests`]). Its approach plans the same braking ([`braking_approach`]: no thrust against its
//! motion, then the frame's thrust that holds it still, which lands it: [`Drag::lands`]), so it begins to slow about
//! 87 su before its goal, and lands on it after as many ticks of slowing as its drift takes. On its way it still
//! thrusts towards the step it wants: that steers it, round a corner or back to a goal it has passed.
//!
//! Float rules (`docs/movement.md > 7`): `+ − × ÷` and `sqrt` only, but for the facing's unit vector, which goes
//! through `sc_sim::math`. Every position is committed through the same predicates as any other move
//! (`World::clear`, `World::shuffle`), so the model adds no way for two boxes to come to overlap.

use glam::Vec2;

use super::collide::{Moved, World};
use crate::defs::MovementAttrs;
use crate::math;
use crate::mover::{Locomotion, Mover};
use crate::units::TICKS_PER_SECOND;

/// The share of its omni-directional thrust a unit plans its braking with ([`Drag::approach`]). The rest is its
/// reserve: a plan that rode the limit exactly would be pushed off it by the rounding of a tick (a position near
/// the far edge of the largest map resolves 0.002 su), and the unit would pass its goal by as much and have to
/// come back. With a sixteenth in hand it stays on its plan to the last step and lands exactly.
const PLANNED_BRAKE: f32 = 15.0 / 16.0;

/// What a unit's tick asks of where it is and what it is, besides its movement numbers ([`Drag::of`]).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Terms {
    /// The tile under the unit's centre is Rugged terrain (`systems/units.md > HoverVehicle > RuggedTerrain`): its
    /// DragRatio doubles.
    pub rugged: bool,
    /// Its base brakes by its drag alone (`UnitBaseDef::brakes_by_drag`: the HoverCraft's; module docs).
    pub drag_only: bool,
    /// Its move in its last tick met an obstacle (`Mover::pressed`): restarting from rest, a unit of any model gains
    /// the un-sticking creep's speed (`super::creep_speed`) rather than a tick's acceleration.
    pub pressed: bool,
    /// Its behaviour brakes it in this tick (`Mover::brake`: Pursuit braking): it steers along its way as in any other
    /// tick, within its own turn law, at no more than the speed a tick's braking leaves it (`super::follow`). Never set
    /// for a FixedTurnRadiusMovement unit, which can't turn as it brakes: it brakes straight along its facing, its
    /// coast (`super::step`; `systems/combat.md > LocomotionOrientationConstraints[FixedTurnRadiusMovement]`).
    pub brakes: bool,
}

/// One unit's DragMovement numbers for this tick, in space units and ticks.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct Drag {
    /// What a tick's drag leaves of the velocity: `1 − DragRatio`, the ratio doubled on Rugged terrain.
    keep: f32,
    /// ForwardAcceleration a tick: thrust along the facing only.
    forward: f32,
    /// OmniDirectionalAcceleration a tick: thrust any way. It is all the unit brakes with.
    omni: f32,
    /// ForwardAcceleration as the design gives it, a frame's at 16 frames a second, before the scaling a tick's drag
    /// asks of `forward`.
    frame_forward: f32,
    /// OmniDirectionalAcceleration as the design gives it, a frame's (`frame_forward`).
    frame_omni: f32,
    /// Where thrust and drag balance on this terrain: `(omni + forward) / drag`.
    top: f32,
    /// It brakes by its drag alone ([`Terms::drag_only`]).
    drag_only: bool,
    /// It restarts pressed against an obstacle ([`Terms::pressed`]).
    pressed: bool,
}

impl Drag {
    /// The model of a unit with these attributes, `None` for every other movement model. `speed_factor` is the
    /// mover's (a mode that slows the unit scales its thrust, and its top speed with it); `rugged` is whether the
    /// tile under the unit's centre is Rugged terrain. It brakes with its thrust ([`Drag::braking_by_drag`]).
    pub(super) fn of(movement: &MovementAttrs, speed_factor: f32, rugged: bool) -> Option<Self> {
        Self::at_rate(movement, speed_factor, rugged, TICKS_PER_SECOND)
    }

    /// [`Drag::of`] at `ticks_per_second` ticks a second.
    fn at_rate(movement: &MovementAttrs, speed_factor: f32, rugged: bool, ticks_per_second: u32) -> Option<Self> {
        let MovementAttrs::Drag {
            forward_acceleration,
            omni_directional_acceleration,
            drag_ratio,
            ..
        } = *movement
        else {
            return None;
        };
        let drag = (if rugged { drag_ratio * 2.0 } else { drag_ratio }).min(1.0);
        let (forward, omni) = (
            forward_acceleration * speed_factor,
            omni_directional_acceleration * speed_factor,
        );
        // The design's drag is a frame's at 16 frames a second (`core/scale.md > Units in the design docs`): a
        // tick keeps `(1 − a frame's drag)` to the power of `16 / ticks a second`, so a second keeps as much at any
        // rate of ticks. A ratio of 1 or more a frame would stop the unit every tick: the velocity never turns round
        // by drag alone. The thrust a tick is scaled by `(1 − keep) / drag` so that thrust and drag still balance at
        // `(forward + omni) / drag`.
        let rate = ticks_per_second as f32 / 16.0;
        let keep = math::pow((1.0 - drag * rate).max(0.0), 1.0 / rate);
        let scale = (1.0 - keep) / drag;
        Some(Self {
            keep,
            forward: forward * scale,
            omni: omni * scale,
            frame_forward: forward,
            frame_omni: omni,
            top: (forward + omni) / drag,
            drag_only: false,
            pressed: false,
        })
    }

    /// The model of a unit whose base brakes by its drag alone if `drag_only` ([`Terms::drag_only`]), with
    /// its thrust if not.
    pub(super) fn braking_by_drag(self, drag_only: bool) -> Self {
        Self { drag_only, ..self }
    }

    /// The model of a unit of these terms ([`Terms`]): [`Drag::of`], braking by drag alone if its base does.
    pub(super) fn with(movement: &MovementAttrs, speed_factor: f32, terms: Terms) -> Option<Self> {
        let drag = Self::of(movement, speed_factor, terms.rugged)?.braking_by_drag(terms.drag_only);
        Some(Self {
            pressed: terms.pressed,
            ..drag
        })
    }

    /// The model whose thrust brings the unit's velocity from `momentum` this tick: restarting from rest pressed
    /// against an obstacle ([`Terms::pressed`]), its thrust gives the un-sticking creep's speed
    /// (`super::creep_speed`), as fast a second whatever the rate of ticks; else the model itself.
    fn starting(&self, momentum: Vec2) -> Self {
        if self.pressed && momentum == Vec2::ZERO {
            self.a_frame_s()
        } else {
            *self
        }
    }

    /// The speed a unit restarts at from rest pressed against an obstacle, its two thrusts together: the un-sticking
    /// creep's ([`Drag::starting`]).
    pub(super) fn creep(&self) -> f32 {
        super::creep_speed(self.forward + self.omni)
    }

    /// The model whose thrust is a frame's at the design's 16 frames a second (`super::creep_speed`), as much a
    /// second at any rate of ticks: the un-sticking creep's ([`Drag::starting`]), and what holds still and lands a
    /// unit braking by its drag alone ([`Drag::braking`], [`Drag::lands`]).
    fn a_frame_s(&self) -> Self {
        Self {
            forward: super::creep_speed(self.frame_forward),
            omni: super::creep_speed(self.frame_omni),
            ..*self
        }
    }

    /// The speed the unit approaches a goal `dist` space units away at ([`braking_approach`]), braking with
    /// [`PLANNED_BRAKE`] of its omni-directional thrust and holding still with as much of it; or, braking by its drag
    /// alone, holding still with as much of a frame's ([`Drag::braking`]), which lands it ([`Drag::lands`]).
    pub(super) fn approach(&self, dist: f32) -> f32 {
        let (brake, hold) = if self.drag_only {
            (0.0, self.a_frame_s().omni * PLANNED_BRAKE)
        } else {
            (self.omni * PLANNED_BRAKE, self.omni * PLANNED_BRAKE)
        };
        braking_approach(dist, self.keep, brake, hold, self.top)
    }

    /// Whether a unit braking by its drag alone lands its step `step`, the change `change` from what its drag keeps
    /// of its velocity, facing along the unit vector `facing`: a step its approach lands on its goal with, no longer
    /// than its last ([`braking_approach`]: `hold / keep`), reached by the frame's thrust that holds it still.
    fn lands(&self, step: Vec2, change: Vec2, facing: Vec2) -> bool {
        let a_frame_s = self.a_frame_s();
        self.drag_only
            && step.length() * self.keep <= a_frame_s.omni * PLANNED_BRAKE
            && a_frame_s.thrust(change, facing).1
    }

    /// Step 3 of the scheme: the thrust nearest to `want`, the change of velocity the unit would like, with the
    /// unit facing along the unit vector `facing`, and whether it is `want` itself. The thrusts a unit can make
    /// are every vector of at most `omni` any way, plus between nothing and `forward` along the facing: the
    /// nearest of them takes as much of `want` along the facing as the forward thrust gives, and of the rest as
    /// much as the omni-directional thrust reaches.
    fn thrust(&self, want: Vec2, facing: Vec2) -> (Vec2, bool) {
        let along = facing * want.dot(facing).clamp(0.0, self.forward);
        let rest = want - along;
        let (length, limit) = (rest.length(), self.omni);
        if length <= limit {
            (want, true)
        } else {
            (along + rest * (limit / length), false)
        }
    }

    /// Steps 2 to 4 for a unit on its way: `probe` is the step from `from` that the shared rules gave a unit
    /// without momentum, at the approach speed, for the step `asked` of them. The unit thrusts towards that step.
    /// If its thrust reaches it, the step is the unit's move as it is (the rules already found it free, and an
    /// arrival lands exactly); otherwise it moves by the velocity it got, as far as tiles and units allow, the two
    /// axes one after the other where the whole move isn't free ([`World::shuffle`]).
    ///
    /// **Blocked**: if the move runs into a tile or a unit, what was blocked of it is dropped and **the momentum is
    /// zero**: the unit starts again from rest in its next tick. Where the rules' step is itself a slide along tiles
    /// (`Moved::slid`), the unit thrusts towards the step it asked for, into the tile, and meets it, it creeps along
    /// the wall at single-tick acceleration until its way is free. A unit it passes through (`space::blocks`) is no
    /// obstacle and takes nothing. `touched` is scratch.
    #[expect(
        clippy::too_many_arguments,
        reason = "the unit's state, split into the borrows the step holds"
    )]
    pub(super) fn drive(
        &self,
        from: Vec2,
        facing: &mut f32,
        turn_rate: f32,
        asked: Vec2,
        probe: Moved,
        mover: &mut Mover,
        world: &mut World,
        touched: &mut Vec<usize>,
    ) -> (Moved, f32) {
        // Step 1: it turns towards the step it wants, to put its forward thrust behind it.
        let step = if probe.slid { asked } else { probe.pos - from };
        let turned = if step == Vec2::ZERO {
            0.0
        } else {
            math::turn_toward(facing, math::wrap_angle(math::vector_angle(step)), turn_rate).angle
        };
        let (kept, ahead) = (mover.momentum * self.keep, math::facing_vector(*facing));
        let (thrust, reached) = self.starting(mover.momentum).thrust(step - kept, ahead);
        let reached = reached || self.lands(step, step - kept, ahead);
        if reached && !probe.slid {
            mover.momentum = step;
            return (probe, turned);
        }
        let velocity = if reached { step } else { kept + thrust };
        touched.clear();
        let pos = world.shuffle(from, velocity, touched);
        // The whole move, or it met something: then it has no velocity left, and restarts pressed against it.
        mover.pressed = pos != from + velocity;
        mover.momentum = if mover.pressed { Vec2::ZERO } else { pos - from };
        let moved = Moved {
            pos,
            // Getting on is the rules' word, as long as the unit moved at all.
            forward: probe.forward && pos != from,
            blocker: probe.blocker.or(touched.first().copied()),
            aside: probe.aside,
            slid: probe.slid,
        };
        (moved, turned)
    }

    /// Steps 1 to 3 for a unit held to the line along the unit vector `dir`: one leaving a portal's energy doorway. It
    /// turns towards `dir`, at most `turn_rate`, and thrusts to bring its velocity, from `momentum`, nearest to `want`
    /// along the line. What drag and thrust leave across the line is dropped, so it never leaves the line. Returns its
    /// speed along `dir` for this tick (0 or more; `want` when the thrust reaches it) and the angle it turned.
    pub(super) fn along(&self, dir: Vec2, want: f32, facing: &mut f32, turn_rate: f32, momentum: Vec2) -> (f32, f32) {
        let turned = math::turn_toward(facing, math::wrap_angle(math::vector_angle(dir)), turn_rate).angle;
        let kept = momentum * self.keep;
        let (thrust, reached) = self
            .starting(momentum)
            .thrust(dir * want - kept, math::facing_vector(*facing));
        let speed = if reached {
            want
        } else {
            (kept + thrust).dot(dir).max(0.0)
        };
        (speed, turned)
    }

    /// Steps 1 to 3 of a unit driving at the point `to` away with nothing in its way (`super::drive_open`): it turns
    /// towards its step at the approach speed ([`Drag::approach`]), at most `turn_rate`, and thrusts to bring its
    /// velocity, from `momentum`, nearest to that step, as it slides on. Returns the move, its momentum after.
    pub(super) fn open(&self, to: Vec2, facing: &mut f32, turn_rate: f32, momentum: Vec2) -> Vec2 {
        let dist = to.length();
        let step = if dist > 0.0 {
            to * (self.approach(dist).min(dist) / dist)
        } else {
            Vec2::ZERO
        };
        if step != Vec2::ZERO {
            math::turn_toward(facing, math::wrap_angle(math::vector_angle(step)), turn_rate);
        }
        let kept = momentum * self.keep;
        let (thrust, reached) = self
            .starting(momentum)
            .thrust(step - kept, math::facing_vector(*facing));
        if reached { step } else { kept + thrust }
    }

    /// The velocity of a tick's braking off `momentum`, facing `facing` ([`Drag::coast`] before what blocks it), and
    /// whether it stops. A unit braking by its drag alone holds still once a frame's thrust at the design's 16 frames
    /// a second (`super::creep_speed`) takes all its drag leaves (module docs), as soon a second at any rate of ticks.
    pub(super) fn braking(&self, momentum: Vec2, facing: f32) -> (Vec2, bool) {
        let kept = momentum * self.keep;
        let facing = math::facing_vector(facing);
        if self.drag_only {
            let stopped = self.a_frame_s().thrust(-kept, facing).1;
            return (if stopped { Vec2::ZERO } else { kept }, stopped);
        }
        let (thrust, stopped) = self.thrust(-kept, facing);
        (if stopped { Vec2::ZERO } else { kept + thrust }, stopped)
    }

    /// Steps 2 to 4 for a unit that isn't steering this tick (no goal, no path yet, held by its attack) and still has
    /// momentum: it brakes, thrusting against its motion, or by its drag alone (module docs), and moves by what is
    /// left, as far as tiles and units allow. It stands once a tick's thrust takes all that the drag left (by its drag
    /// alone, a frame's at 16 frames a second: [`Drag::braking`]), or when it meets a tile or a unit. The facing stays
    /// as it is.
    pub(super) fn coast(
        &self,
        pos: &mut Vec2,
        facing: f32,
        mover: &mut Mover,
        world: &mut World,
        touched: &mut Vec<usize>,
    ) {
        if mover.momentum == Vec2::ZERO {
            return;
        }
        let (velocity, stopped) = self.braking(mover.momentum, facing);
        let from = *pos;
        if !stopped {
            touched.clear();
            *pos = world.shuffle(from, velocity, touched);
        }
        mover.velocity = *pos - from;
        mover.momentum = if *pos == from + velocity {
            *pos - from
        } else {
            Vec2::ZERO
        };
        mover.locomotion = if mover.velocity == Vec2::ZERO {
            Locomotion::Stationary
        } else {
            Locomotion::Stopping
        };
    }
}

/// The ticks after which a flight's estimate ([`flight_ticks`]) gives up: a cap on the computation, far past any map's
/// flight (a HoverCraft crosses the largest map in a few hundred ticks).
const FLIGHT_CAP_TICKS: u32 = 1 << 16;

/// An estimate of the ticks a unit of DragMovement `movement` takes from rest at `from`, facing `facing`
/// (radians), to rest on `to`, in the open, braking by its drag alone if `drag_only` ([`Terms::drag_only`]): the
/// model's own steps along the straight line, each the speed the unit approaches its goal at ([`Drag::approach`]) as
/// its thrust and turn reach it ([`Drag::along`], which turns the unit towards its goal first), its drag doubled where
/// `rugged` says the tile under its centre is Rugged, as the movement's (`super::step`). It leaves out what steers a
/// unit off the line (its path, the air units' separation). A Supply Tower's schedule times its chopper's departure by
/// it (`Sim::step_schedules`). `None` for every other movement model.
pub(crate) fn flight_ticks(
    movement: &MovementAttrs,
    drag_only: bool,
    (from, to): (Vec2, Vec2),
    facing: f32,
    rugged: impl Fn(Vec2) -> bool,
) -> Option<u32> {
    let MovementAttrs::Drag { turn_rate, .. } = *movement else {
        return None;
    };
    let dist = from.distance(to);
    if dist <= 0.0 {
        return Some(0);
    }
    let dir = (to - from) / dist;
    let (mut facing, mut momentum, mut flown, mut ticks) = (facing, Vec2::ZERO, 0.0_f32, 0);
    while flown < dist && ticks < FLIGHT_CAP_TICKS {
        let terms = Terms {
            rugged: rugged(from + dir * flown),
            drag_only,
            pressed: false,
            brakes: false,
        };
        let model = Drag::with(movement, 1.0, terms)?;
        let left = dist - flown;
        let (speed, _) = model.along(dir, model.approach(left).min(left), &mut facing, turn_rate, momentum);
        // The last step lands on the goal (the approach's rule), whatever the rounding leaves of it.
        let speed = if speed >= left - 1e-3 { left } else { speed };
        flown += speed;
        momentum = dir * speed;
        ticks += 1;
    }
    Some(ticks)
}

/// The highest speed, at most `top`, at which a unit may make this tick's step towards a goal `dist` space units
/// along its path and still stop on it: after a step of `s`, braking every tick (`v ← v × keep − brake`, moving
/// by the new `v`) must bring it to rest within `dist − s`. Space units per tick.
///
/// The braking steps are built from the goal backwards. The last step is made at a speed one tick of braking
/// takes away, `brake / keep` at most; each step before it is `(v + brake) / keep`, the speed braking leaves `v`
/// of. The longest run of them that fits into `dist` is shortened evenly from its last step, down to the exact
/// length. Within `brake / keep` of the goal the speed is `dist` itself: the unit lands on the goal.
///
/// It only falls as `dist` does, and never faster than braking follows: a unit at the approach speed of one tick
/// is within the next tick's by braking alone.
pub(super) fn approach_speed(dist: f32, keep: f32, brake: f32, top: f32) -> f32 {
    braking_approach(dist, keep, brake, brake, top)
}

/// [`approach_speed`], braking with the thrust `brake` (`v ← v × keep − brake`), none for a unit that
/// brakes by its drag alone (module docs), and coming to rest with the thrust `hold`, which takes the speed of the
/// last step: that step is made at `hold / keep` at most, and each before it at `(v + brake) / keep`.
pub(super) fn braking_approach(dist: f32, keep: f32, brake: f32, hold: f32, top: f32) -> f32 {
    // No drag left to speak of, or nothing to come to rest with: the unit stops within the tick, or by drag alone
    // (it then covers `v × keep / (1 − keep)` more).
    if keep <= 0.0 {
        return dist.min(top);
    }
    if hold <= 0.0 {
        return (dist * (1.0 - keep)).min(top);
    }
    let last = hold / keep;
    if dist <= last {
        return dist.min(top);
    }
    // `speed`: the first step of the longest run built so far, each step at its fastest; `total`: its length;
    // `weight`: how much of a change of the last step reaches the first, `keep⁻ⁿ`; `weights`: and the whole run.
    let (mut speed, mut total, mut weight, mut weights) = (last, last, 1.0_f32, 1.0_f32);
    while total < dist && speed < top {
        speed = (speed + brake) / keep;
        weight /= keep;
        total += speed;
        weights += weight;
    }
    if total <= dist {
        return speed.min(top);
    }
    (speed - (total - dist) * weight / weights).min(top)
}

#[cfg(test)]
mod tests;
