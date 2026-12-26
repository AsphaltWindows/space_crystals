//! The corner choice of SpeedTurnRadiusMovement: analytic, from the law, with no tables ([`Tracked::corner_speed`]).
//! For a turn of θ it compares `Movement::corner_speeds` + 1 speeds `v` from a stop to its top speed by the time each
//! takes, counted together: changing speed to `v` from the speed it has, turning θ at the law's rate at `v`, getting
//! back to its top speed, less the way it makes meanwhile towards where the turn leads (its braking along its old
//! heading, `cos θ` of it; the arc's `r × sin θ`; the acceleration after). It takes the soonest of them whose arc, the
//! tightest at `v` from where it starts until it heads the new way, tested every `Movement::arc_test_rad` in its own
//! Silhouette, is clear of the nav grid's blocked tiles ([`Tracked::arc_fits`]); a stop and spin when none is. So it
//! depends only on the angle, the speed it has and the room the arc needs, never on an estimate of a path: predictable.
//! For the Hand of Heaven from full speed (2.5 su a tick): a gentle 15° within a tenth of it (at least 2.25), a
//! right angle at about half of it (1 to 1.5, on the law's 19 su radius, nearly pivoting about its inner tread), a
//! turn about almost stopped (at most 0.5) (`super::tests`). From rest, going
//! forward, every turn is a spin first: from rest turning in place is the quickest turn there is. Backing up, its top
//! speed is ReverseMaxSpeed, the Hand of Heaven's half its MaxSpeed, at which the law still turns it at half SpinRate:
//! from rest it backs at that speed as it turns, up to about 60°, slower up to about 105°, and spins first beyond.
//! - **The turn now**: each tick, for the turn from its heading onto the step it takes ([`Tracked::drive`]): its speed
//!   is at most the choice's. A heading that misses the steering waypoint by less than `Movement::tracked_miss_su` is
//!   held as it is: at full speed the law turns it by nothing.
//! - **The corner ahead**: the turn at its steering waypoint, from the way there onto the path's next leg
//!   ([`Tracked::ahead`]): the unit brakes in time to be at that corner's speed once it is within a step of the
//!   waypoint, where `movement::follow` passes it and the turn now takes over. Only within braking distance of it, and
//!   not within `Movement::tracked_miss_su` of where it passes it.

use glam::Vec2;

use super::Tracked;
use crate::math;
use crate::movement::collide::World;
use crate::ruleset::rules;

impl Tracked {
    /// The time a turn of `angle` (radians, `0..=π`; `sin` and `cos` its sine and cosine) takes at the speed `v`, from
    /// the speed `from` (module docs), in ticks: changing to `v`, the arc at the law's rate, getting
    /// back to the top speed, less the way it makes meanwhile towards where the turn leads, at the top speed. Infinite
    /// where the law turns nothing.
    fn turn_time(&self, from: f32, angle: f32, sin: f32, cos: f32, v: f32) -> f32 {
        let rate = self.rate(v);
        if rate <= 0.0 || self.top <= 0.0 {
            return f32::INFINITY;
        }
        let change = if v <= from {
            (from - v) / self.decel
        } else {
            (v - from) / self.accel
        };
        let changing = (from + v) * 0.5 * change;
        let after = (self.top - v).max(0.0) / self.accel;
        let rejoining = (self.top + v) * 0.5 * after;
        change + angle / rate + after - (cos * changing + v * sin / rate + rejoining) / self.top
    }

    /// The corner choice (module docs): the speed at which a unit that drives along the unit vector `travel` from `at`,
    /// facing `facing`, takes a turn of `turn` (radians, signed: clockwise on screen if positive) onto its new way,
    /// from the speed `from`. Of the speeds from a stop to the top speed, the one whose turn takes least time
    /// ([`Tracked::turn_time`]), else the next slower one whose arc fits ([`Tracked::arc_fits`]); a stop and spin if
    /// none does.
    pub(in crate::movement) fn corner_speed(
        &self,
        world: &World,
        at: Vec2,
        facing: f32,
        travel: Vec2,
        turn: f32,
        from: f32,
    ) -> f32 {
        let tuning = &rules().tuning.movement;
        let angle = turn.abs();
        if angle == 0.0 || self.top <= 0.0 {
            return self.top;
        }
        let speed = |k: u32| self.top * k as f32 / tuning.corner_speeds as f32;
        (1..=self.soonest(from, angle))
            .rev()
            .map(speed)
            .find(|&v| self.arc_fits(world, at, facing, travel, turn, v))
            .unwrap_or(0.0)
    }

    /// Which of the corner choice's speeds, `top × k ÷ Movement::corner_speeds`, makes a turn of `angle` (radians,
    /// `0..=π`) from the speed `from` soonest ([`Tracked::turn_time`]): its `k`, the slowest of equals.
    pub(super) fn soonest(&self, from: f32, angle: f32) -> u32 {
        let tuning = &rules().tuning.movement;
        let (sin, cos) = (math::sin(angle), math::cos(angle));
        let mut best = (0, self.turn_time(from, angle, sin, cos, 0.0));
        for k in 1..=tuning.corner_speeds {
            let v = self.top * k as f32 / tuning.corner_speeds as f32;
            let time = self.turn_time(from, angle, sin, cos, v);
            if time < best.1 {
                best = (k, time);
            }
        }
        best.0
    }

    /// Whether the tightest arc at the speed `v` (> 0) of a unit at `at`, facing `facing` and driving along `travel`,
    /// that turns it by `turn` (signed, radians), is clear of the blocked tiles of its nav grid: the speed over the
    /// law's rate at it its radius, tested as every arc is (`movement::turns::arc_clear`).
    fn arc_fits(&self, world: &World, at: Vec2, facing: f32, travel: Vec2, turn: f32, v: f32) -> bool {
        crate::movement::turns::arc_clear(world, at, facing, travel, turn, v / self.rate(v))
    }

    /// The arc of a turn onto the way to `target` that a unit at `at`, facing `facing`, with the momentum `momentum`,
    /// begins (`movement::turns`): the unit vector it drives along, the radius at the speed it turns at, that speed
    /// over the law's rate at it, and the speed it gathers on the arc's waypoints, 0 but from a stop. The speed it
    /// turns at is that of this tick's step: the speed it has, or braking towards its corner choice for the turn
    /// ([`Tracked::corner_speed`]) where that is slower. On the arc's waypoints it goes no faster ([`Tracked::keeps`]):
    /// braking on to its choice, it turns tighter than the arc, inside it, never wider. `None` for a stop and spin, and
    /// from a stop going forwards, where every turn is a spin first (module docs). From a stop backing up, where its
    /// choice backs as it turns: the arc of the choice's speed, which it gathers on the arc's waypoints; on the way to
    /// that speed the law lets it turn tighter than the arc, so it can drive it.
    pub(in crate::movement) fn arc(
        &self,
        world: &World,
        at: Vec2,
        facing: f32,
        momentum: Vec2,
        target: Vec2,
    ) -> Option<(Vec2, f32, f32)> {
        let current = super::speed_of(momentum, math::facing_vector(facing));
        let chosen = self.turn_choice(world, at, facing, current.abs(), target)?;
        if chosen <= 0.0 {
            return None;
        }
        if current == 0.0 {
            let rate = self.rate(chosen);
            return (self.reverses && rate > 0.0).then(|| (self.travel(facing), chosen / rate, chosen));
        }
        let speed = self.next_speed(current, chosen.min(current.abs())).abs();
        let rate = self.rate(speed);
        (speed > 0.0 && rate > 0.0).then(|| (self.travel(facing), speed / rate, 0.0))
    }

    /// The most a unit at `at`, facing `facing`, with the momentum `momentum`, goes on the waypoints along the arc of
    /// a turn that ends heading for `target` (`movement::turns`): the speed it has, the arc's, or on an arc begun from
    /// a stop backing up the speed `gathers` it was planned at ([`Tracked::arc`], `Mover::turn_speed`), and no more
    /// than its corner choice for what is left of the turn from the speed it has ([`Tracked::corner_speed`]) where that
    /// is slower. Faster, it would turn wider than the arc.
    pub(in crate::movement) fn keeps(
        &self,
        world: &World,
        at: Vec2,
        facing: f32,
        momentum: Vec2,
        target: Vec2,
        gathers: f32,
    ) -> f32 {
        let speed = super::speed_of(momentum, math::facing_vector(facing)).abs();
        let most = speed.max(gathers);
        self.turn_choice(world, at, facing, speed, target)
            .map_or(most, |chosen| chosen.min(most))
    }

    /// The corner choice ([`Tracked::corner_speed`]) of a unit at `at`, facing `facing`, at the speed `speed`, for the
    /// turn from its way onto the way to `target`; `None` at `target`.
    fn turn_choice(&self, world: &World, at: Vec2, facing: f32, speed: f32, target: Vec2) -> Option<f32> {
        let to = target - at;
        if to == Vec2::ZERO {
            return None;
        }
        let travel = self.travel(facing);
        let turn = math::wrap_angle(math::vector_angle(to) - math::vector_angle(travel));
        Some(self.corner_speed(world, at, facing, travel, turn, speed))
    }

    /// The corner ahead (module docs): the most a unit at `pos` with the speed `speed` (0 or more) may go this tick to
    /// be at the corner speed of its steering waypoint `corner` (the turn from the way there onto the leg to `beyond`)
    /// once it is within `step` of it, where it passes it. Braking by Deceleration from it each tick brings it to that
    /// speed in time. Infinite where it needs no braking yet: it could still stop in the room it has, or the turn is
    /// one it wouldn't slow for; and within `Movement::tracked_miss_su` of where it passes it, which it counts as there
    /// (else, braking to a spin, it would close in by ever shorter moves, the last lost to rounding, and never get
    /// there).
    pub(in crate::movement) fn ahead(&self, world: &World, pos: Vec2, corner: Vec2, beyond: Vec2, step: f32) -> f32 {
        let to = corner - pos;
        let room = to.length() - step;
        if room < rules().tuning.movement.tracked_miss_su || self.approach(room) >= self.top {
            return f32::INFINITY;
        }
        self.corner_at(world, corner, to, beyond - corner)
            .map_or(f32::INFINITY, |corner_speed| self.brake_to(room, corner_speed))
    }

    /// The most a unit at `pos` may go this tick to come to rest at the stop `stop` of a manoeuvre (`super::tight`),
    /// where it passes it within `Movement::tracked_miss_su` (`movement::follow`): braking by Deceleration from it
    /// brings it there at rest. Infinite within that, where its move this tick takes it there.
    pub(in crate::movement) fn stop_ahead(&self, pos: Vec2, stop: Vec2) -> f32 {
        let room = pos.distance(stop);
        if room < rules().tuning.movement.tracked_miss_su {
            return f32::INFINITY;
        }
        self.brake_to(room, 0.0)
    }

    /// Whether a unit facing `facing` on its way out of a stop of a manoeuvre (`super::tight`), its steering waypoint
    /// `to` away, still turns onto it (the turn now, module docs): until it heads for it, it stands and spins.
    pub(in crate::movement) fn spins_out(&self, facing: f32, to: Vec2) -> bool {
        let turn = math::wrap_angle(math::vector_angle(to) - math::vector_angle(self.travel(facing)));
        super::turns_now(turn, to.length())
    }

    /// The corner choice from the top speed at `corner`, for the turn from the way `into` there onto the way `out` on
    /// from it (`Tracked::ahead`, `super::plan`); `None` for a turn it wouldn't slow for, whose leg on passes within
    /// `Movement::tracked_miss_su` of the way it comes.
    pub(super) fn corner_at(&self, world: &World, corner: Vec2, into: Vec2, out: Vec2) -> Option<f32> {
        let tuning = &rules().tuning.movement;
        if into == Vec2::ZERO || out == Vec2::ZERO {
            return None;
        }
        let travel = into / into.length();
        let turn = math::wrap_angle(math::vector_angle(out) - math::vector_angle(travel));
        if out.length() * math::sin(turn.abs().min(core::f32::consts::FRAC_PI_2)) < tuning.tracked_miss_su {
            return None;
        }
        let facing = math::vector_angle(if self.reverses { -travel } else { travel });
        Some(self.corner_speed(world, corner, facing, travel, turn, self.top))
    }

    /// The highest speed for this tick's move from which braking by Deceleration every tick brings the unit to the
    /// speed `v` within `dist` space units: its moves `v + n × Deceleration`, … , `v + Deceleration` fit in it, the
    /// first a little longer by what is left over. At most the top speed.
    pub(super) fn brake_to(&self, dist: f32, v: f32) -> f32 {
        if !self.decel.is_finite() {
            return self.top;
        }
        let (mut n, mut sum) = (0.0_f32, 0.0_f32);
        loop {
            let next = v + (n + 1.0) * self.decel;
            if next > self.top || sum + next > dist {
                break;
            }
            n += 1.0;
            sum += next;
        }
        let longer = ((dist - self.decel * n * (n + 1.0) * 0.5) / (n + 1.0) - v).max(0.0);
        (v + n * self.decel + longer).min(self.top)
    }
}
