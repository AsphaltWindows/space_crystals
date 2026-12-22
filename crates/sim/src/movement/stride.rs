//! `systems/units.md > StrideMovement`: a walking unit's position advances by the steps of its stride. The cycle,
//! StrideCycle long, is split into equal parts, each covering its share of the cycle's distance (MaxSpeed ×
//! StrideCycle), so each tick's step is the distance over the span of the cycle that tick plays. The speed factor
//! plays the cycle faster or slower, its steps the same length. Where the unit is in its cycle is `Mover::stride`
//! (saved and hashed while not 0). Each step is the difference of the distances covered from the cycle's start,
//! rounded to `STRIDE_STEP_GRAIN`. A stride ends in the first tick that reaches its cycle's end, that tick's step
//! covering only the rest of the cycle; the share of the tick left over (`Mover::stride_carry`) goes into the next
//! stride's first tick, so that a chain of strides keeps the average speed. A stride that stops carries nothing.
//!
//! `systems/units.md > StrideMovement > Rules` (Turning only between strides): mid-stride (its cycle under way) the
//! unit doesn't turn, and each step goes along the facing its stride began with; standing, or at a joint between two
//! strides, it turns towards its aim by up to its TurnRate a tick, and begins a stride in the tick that brings it onto
//! the aim. A stride stops on the point it is aimed to stop on (`Mover::stride_stop`, its step trimmed to end there):
//! its goal, the end of a contact step, or a corner it chose to stop on rather than walk past ([`corner`]).
//! `super::follow` walks a path so, and [`walk_to`] the make-way sidestep and the push-apart nudge.

use std::f32::consts::PI;

use glam::Vec2;

use super::collide::World;
use crate::defs::MovementAttrs;
use crate::defs::STRIDE_STEP_GRAIN as STEP_GRAIN;
use crate::math;
use crate::mover::Mover;
use crate::units::TICKS_PER_SECOND;

/// How near its end, as a share of the cycle, a stride counts as at its end: a cycle's spans summed in `f32` can fall
/// short of it by a rounding (a technical bound).
const CYCLE_END_WITHIN: f32 = 1e-5;

/// How near the line of a step trimmed to its stop the stop may lie for the step to end exactly on it, space units: a
/// stride aimed at a point passes it by a rounding of its facing (a technical bound).
const ON_LINE_WITHIN: f32 = 1e-3;

/// A StrideMovement unit's stride: the distance of a whole cycle and the ticks it takes at its own pace.
#[derive(Copy, Clone, Debug)]
pub(super) struct Stride<'a> {
    /// Space units: MaxSpeed × StrideCycle.
    distance: f32,
    /// StrideCycle in ticks.
    ticks: f32,
    pattern: &'a [f32],
}

impl<'a> Stride<'a> {
    pub(super) fn of(movement: &'a MovementAttrs) -> Option<Self> {
        let MovementAttrs::Stride {
            max_speed,
            stride_cycle,
            stride_pattern,
            ..
        } = movement
        else {
            return None;
        };
        let ticks = stride_cycle * TICKS_PER_SECOND as f32;
        Some(Stride {
            distance: max_speed * ticks,
            ticks,
            pattern: stride_pattern.shares(),
        })
    }

    /// This tick's step, space units, where in the cycle it leaves the unit, and the share of the tick it leaves over:
    /// from `mover.stride`, the span `speed_factor / ticks` of the cycle further on, at a stride's start with the share
    /// carried from the last stride (`mover.stride_carry`) added. Not applied: [`take`] takes the unit there. The step
    /// is the difference of the distances [`Stride::reached`] from the cycle's start before and after the span, so
    /// every step is a multiple of [`STEP_GRAIN`] and a whole cycle covers exactly its distance. A span that reaches
    /// the cycle's end ends the stride there: the unit is back at the cycle's start, and the rest of the span is over.
    pub(super) fn step(&self, mover: &Mover) -> (f32, f32, f32) {
        let carry = if mover.stride == 0.0 { mover.stride_carry } else { 0.0 };
        self.step_from(mover.stride, mover.speed_factor, carry)
    }

    /// [`Stride::step`] from `phase` into the cycle, at `speed_factor`, `carry` added to its span.
    fn step_from(&self, phase: f32, speed_factor: f32, carry: f32) -> (f32, f32, f32) {
        let span = if self.ticks > 0.0 {
            speed_factor / self.ticks
        } else {
            0.0
        };
        if span <= 0.0 {
            return (0.0, phase, 0.0);
        }
        let end = phase + span + carry;
        if end >= 1.0 - CYCLE_END_WITHIN {
            let step = self.reached(1.0) - self.reached(phase);
            return (step.max(0.0), 0.0, (end - 1.0).max(0.0));
        }
        ((self.reached(end) - self.reached(phase)).max(0.0), end, 0.0)
    }

    /// The distance the stride covers from the cycle's start to `phase`, a share of the cycle, rounded to
    /// [`STEP_GRAIN`].
    fn reached(&self, phase: f32) -> f32 {
        let distance = self.distance * covered(self.pattern, 0.0, phase);
        (distance / STEP_GRAIN).round() * STEP_GRAIN
    }

    /// A whole stride from its start, `carry` added to its first tick: its ticks, the distance it covers and the share
    /// of its last tick left over.
    fn whole(&self, speed_factor: f32, carry: f32) -> (u32, f32, f32) {
        let (mut ticks, mut distance, mut phase, mut carry) = (0, 0.0, 0.0, carry);
        loop {
            let (step, next, left) = self.step_from(phase, speed_factor, carry);
            ticks += 1;
            distance += step;
            if next == 0.0 {
                return (ticks, distance, left);
            }
            (phase, carry) = (next, 0.0);
        }
    }

    /// The ticks a unit takes to walk `distance` straight on from a stride's start, `carry` added to its first tick:
    /// its strides one after the other, each one's share left over added to the next one's first tick. Only for a
    /// stride that covers some distance at a speed factor above 0 ([`corner`]).
    fn ticks_to(&self, distance: f32, speed_factor: f32, carry: f32) -> u32 {
        let (mut ticks, mut covered, mut phase, mut carry) = (0, 0.0, 0.0, carry);
        while covered < distance {
            let (step, next, left) = self.step_from(phase, speed_factor, carry);
            ticks += 1;
            covered += step;
            (phase, carry) = (next, left);
        }
        ticks
    }
}

/// The step a unit walking by `movement` takes this tick, space units, at most: a StrideMovement unit's stride's, which
/// moves it on in its cycle whatever of the step it gets to take (the rhythm runs on), and takes up or leaves the share
/// carried from one stride to the next; at a stride's end it plans no stop. Any other unit's MaxSpeed times its speed
/// factor.
pub(super) fn take(movement: &MovementAttrs, mover: &mut Mover) -> f32 {
    match Stride::of(movement) {
        Some(stride) => {
            let (step, phase, carry) = stride.step(mover);
            mover.stride = phase;
            mover.stride_carry = carry;
            if phase == 0.0 {
                mover.stride_stop = None;
            }
            step
        }
        None => movement.max_speed() * mover.speed_factor,
    }
}

/// The step [`take`] gives the unit this tick, without moving it on in its cycle.
pub(super) fn upcoming(movement: &MovementAttrs, mover: &Mover) -> f32 {
    match Stride::of(movement) {
        Some(stride) => stride.step(mover).0,
        None => movement.max_speed() * mover.speed_factor,
    }
}

/// The distance a whole cycle of a StrideMovement unit's stride covers (MaxSpeed × StrideCycle); 0 for the other
/// models.
pub(super) fn length(movement: &MovementAttrs) -> f32 {
    Stride::of(movement).map_or(0.0, |stride| stride.distance)
}

/// Where a step `step` long along `ahead` from `pos` ends, trimmed to its stop `stop`: at the point of its line nearest
/// `stop` (on `stop` itself if that lies on the line) if that is within the step, `pos` itself if `stop` is behind;
/// `None` if it is beyond the step, which goes on whole.
pub(super) fn trimmed(pos: Vec2, ahead: Vec2, step: f32, stop: Vec2) -> Option<Vec2> {
    let along = (stop - pos).dot(ahead);
    if along > step {
        return None;
    }
    let end = pos + ahead * along.max(0.0);
    Some(if end.distance(stop) <= ON_LINE_WITHIN {
        stop
    } else {
        end
    })
}

/// Where a stride that begins at `pos`, facing `heading` and aimed at the waypoint `corner`, stops: on `corner` if that
/// is the quicker way to `beyond`, the point after it, else nowhere (`None`): it walks out past it (`systems/units.md
/// > StrideMovement > Rules`, Turning only between strides). Only a corner within the distance the stride covers is
/// chosen for. Each way is rolled out in ticks, from the stride's own steps (its carry added to the first) and its
/// turns by its TurnRate a tick ([`math::turn_toward`]), a turn's last tick one it also steps in:
/// - **stop on it**: the steps up to it, the last trimmed to end on it; the turn towards `beyond` from standing; the
///   strides from there, nothing carried;
/// - **walk it out**: the stride's steps to its end; the turn towards `beyond` at the joint (standing, so carrying
///   nothing, if it takes more than a tick); the strides from there.
///
/// A tie walks it out, and only a stride whose straight line to its end crosses no blocked tile (`World::tiles_free`)
/// walks out.
pub(super) fn corner(
    movement: &MovementAttrs,
    mover: &Mover,
    world: &mut World,
    pos: Vec2,
    heading: f32,
    corner: Vec2,
    beyond: Vec2,
) -> Option<Vec2> {
    let stride = Stride::of(movement)?;
    let (factor, carry, rate) = (mover.speed_factor, mover.stride_carry, super::turn_rate(movement));
    if factor <= 0.0 || stride.ticks <= 0.0 || stride.reached(1.0) <= 0.0 || rate <= 0.0 {
        return None;
    }
    let (ticks, length, left) = stride.whole(factor, carry);
    let to_corner = pos.distance(corner);
    if to_corner > length {
        return None;
    }
    let turn = turn_ticks(heading, corner, beyond, rate);
    let stops =
        stride.ticks_to(to_corner, factor, carry) + turn - 1 + stride.ticks_to(corner.distance(beyond), factor, 0.0);
    let end = pos + math::facing_vector(heading) * length;
    let turn = turn_ticks(heading, end, beyond, rate);
    let kept = if turn == 1 { left } else { 0.0 };
    let walks_out = ticks + turn - 1 + stride.ticks_to(end.distance(beyond), factor, kept);
    (stops < walks_out || !world.tiles_free(pos, end - pos)).then_some(corner)
}

/// The ticks a unit at `from`, facing `heading`, takes to turn towards `to` by `rate` (radians) a tick: at least one,
/// the last a tick it also steps in.
fn turn_ticks(heading: f32, from: Vec2, to: Vec2, rate: f32) -> u32 {
    if from == to {
        return 1;
    }
    let wanted = math::wrap_angle(math::vector_angle(to - from));
    // A turn goes the shorter way: half a revolution's ticks at most.
    let most = ((PI / rate).ceil() as u32).saturating_add(1);
    let (mut facing, mut ticks) = (heading, 1);
    while ticks < most && !math::turn_toward(&mut facing, wanted, rate).done {
        ticks += 1;
    }
    ticks
}

/// One tick of a StrideMovement unit's unordered move to `to`, a make-way sidestep's spot or where it comes clear of a
/// unit it overlaps (`systems/units.md > StrideMovement > Rules`, Unordered moves are walked too, and Turning only
/// between strides). Mid-stride it steps on along its facing, the step [`trimmed`] to its stop (`Mover::stride_stop`,
/// else `to`), and the stride stops there; on its stop or past it, it stops at once and stands. Standing, it turns
/// towards `to` by up to its TurnRate, and if that brings it onto `to`, begins a stride in the same tick that stops on
/// `to`; else it stands this tick, its stride at its start: `None`. Returns the step, not applied: the move takes it
/// through the collision step. `turned` is the angle it turned.
pub(super) fn walk_to(
    movement: &MovementAttrs,
    mover: &mut Mover,
    pos: Vec2,
    facing: &mut f32,
    turned: &mut f32,
    to: Vec2,
) -> Option<Vec2> {
    *turned = 0.0;
    if mover.stride != 0.0 {
        let ahead = math::facing_vector(*facing);
        let step = upcoming(movement, mover);
        match trimmed(pos, ahead, step, mover.stride_stop.unwrap_or(to)) {
            None => {
                take(movement, mover);
                return Some(ahead * step);
            }
            Some(end) if end != pos => {
                mover.end_stride();
                return Some(end - pos);
            }
            Some(_) => mover.end_stride(),
        }
    }
    let offset = to - pos;
    if offset == Vec2::ZERO {
        return Some(Vec2::ZERO);
    }
    let turn = math::turn_toward(
        facing,
        math::wrap_angle(math::vector_angle(offset)),
        super::turn_rate(movement),
    );
    *turned = turn.angle;
    if !turn.done {
        super::stand(mover);
        return None;
    }
    let step = take(movement, mover);
    let dist = offset.length();
    if dist <= step {
        // On `to` in its first step: the stride stops there.
        mover.end_stride();
        return Some(offset);
    }
    if mover.stride != 0.0 {
        mover.stride_stop = Some(to);
    }
    Some(offset * (step / dist))
}

/// The share of a cycle's distance its stride `pattern` covers from `from`, a share of the cycle in [0, 1), over
/// `span` of the cycle: the shares are constant over each of the cycle's equal parts, so the span is integrated part
/// by part, across the parts' boundaries and the cycle's end.
pub(super) fn covered(pattern: &[f32], from: f32, span: f32) -> f32 {
    let parts = pattern.len();
    if parts == 0 || span <= 0.0 {
        return 0.0;
    }
    let n = parts as f32;
    // In parts: which part the span begins in, and how far into it.
    let at = from * n;
    let mut part = (at.floor() as usize).min(parts - 1);
    let mut into = at - part as f32;
    let mut left = span * n;
    let mut share = 0.0;
    loop {
        let room = (1.0 - into).max(0.0);
        if left <= room {
            return share + pattern[part] * left;
        }
        share += pattern[part] * room;
        left -= room;
        into = 0.0;
        part = (part + 1) % parts;
    }
}

#[cfg(test)]
mod tests {
    use super::covered;

    const PATTERN: [f32; 4] = [0.4, 0.1, 0.4, 0.1];

    #[test]
    fn a_whole_cycle_covers_the_whole_distance_from_anywhere() {
        for from in [0.0, 0.1, 0.25, 0.6, 0.875] {
            assert!((covered(&PATTERN, from, 1.0) - 1.0).abs() < 1e-5, "{from}");
        }
    }

    #[test]
    fn a_span_across_a_part_s_boundary_takes_each_part_s_share() {
        // Half of the first part, then half of the second.
        assert!((covered(&PATTERN, 0.125, 0.25) - (0.2 + 0.05)).abs() < 1e-6);
        // Across the cycle's end: the last part's half, then the first's.
        assert!((covered(&PATTERN, 0.875, 0.25) - (0.05 + 0.2)).abs() < 1e-6);
        assert_eq!(covered(&PATTERN, 0.5, 0.0), 0.0);
    }
}
