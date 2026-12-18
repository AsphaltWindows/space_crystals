//! `systems/units.md > StrideMovement`: a walking unit's position advances by the steps of its stride. The cycle,
//! StrideCycle long, is split into equal parts, each covering its share of the cycle's distance (MaxSpeed ×
//! StrideCycle), so each tick's step is the distance over the span of the cycle that tick plays. The speed factor
//! plays the cycle faster or slower, its steps the same length. Where the unit is in its cycle is `Mover::stride`
//! (saved and hashed while not 0). Each step is the difference of the distances covered from the cycle's start,
//! rounded to `STRIDE_STEP_GRAIN`. A change of direction takes the fastest sequence (`systems/units.md >
//! StrideMovement > Rules`, Turning): the unit walks the curve, turning up to its TurnRate (the Placeholder's 1440
//! degrees a second) each tick and then stepping, or stops at once, turns in place and sets off with its stride at
//! its first step ([`walks_curve`] rolls both out and takes the quicker). The make-way sidestep and the push-apart
//! nudge of a stride walker are walked the same way.

use std::f32::consts::TAU;

use glam::Vec2;

use crate::defs::MovementAttrs;
use crate::defs::STRIDE_STEP_GRAIN as STEP_GRAIN;
use crate::math;
use crate::mover::Mover;
use crate::units::{TICKS_PER_SECOND, secs};

/// The most ticks of a curve [`walks_curve`] rolls out, 4 s. Placeholder (not in the design: a bound on the reckoning).
const MAX_ROLLOUT: f32 = secs(4.0) as f32;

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

    /// This tick's step, space units, and where in the cycle it leaves the unit: from `mover.stride`, the span
    /// `speed_factor / ticks` of the cycle further on. Not applied: [`take`] takes the unit there. The step is the
    /// difference of the distances [`Stride::reached`] from the cycle's start before and after the span (across a
    /// cycle's end, the rest of this cycle and the start of the next), so every step is a multiple of
    /// [`STEP_GRAIN`] and a whole cycle covers exactly its distance.
    pub(super) fn step(&self, mover: &Mover) -> (f32, f32) {
        self.step_from(mover.stride, mover.speed_factor)
    }

    /// [`Stride::step`] from `phase` into the cycle, at `speed_factor`.
    fn step_from(&self, phase: f32, speed_factor: f32) -> (f32, f32) {
        let span = if self.ticks > 0.0 {
            speed_factor / self.ticks
        } else {
            0.0
        };
        if span <= 0.0 {
            return (0.0, phase);
        }
        let end = phase + span;
        let cycles = end.floor();
        let next = end - cycles;
        let step = cycles * self.reached(1.0) + self.reached(next) - self.reached(phase);
        (step.max(0.0), next)
    }

    /// The distance the stride covers from the cycle's start to `phase`, a share of the cycle, rounded to
    /// [`STEP_GRAIN`].
    fn reached(&self, phase: f32) -> f32 {
        let distance = self.distance * covered(self.pattern, 0.0, phase);
        (distance / STEP_GRAIN).round() * STEP_GRAIN
    }
}

/// The step a unit walking by `movement` takes this tick, space units, at most: a StrideMovement unit's stride's,
/// which moves it on in its cycle whatever of the step it gets to take (the rhythm runs on); any other unit's MaxSpeed
/// times its speed factor.
pub(super) fn take(movement: &MovementAttrs, mover: &mut Mover) -> f32 {
    match Stride::of(movement) {
        Some(stride) => {
            let (step, phase) = stride.step(mover);
            mover.stride = phase;
            step
        }
        None => movement.max_speed() * mover.speed_factor,
    }
}

/// Whether a StrideMovement unit at `pos`, facing `facing` and `phase` into its cycle, that must turn more than its
/// TurnRate `rate` (radians a tick) to head at `target` walks the turn as a curve rather than turning in place first:
/// `systems/units.md > StrideMovement > Rules` (Turning). Each sequence's time to `target`, in ticks and without
/// collisions, is reckoned, and the quicker is taken, the curve on a tie:
/// - **the curve**: a rollout of its walk, each tick a turn of at most `rate`, then the stride's step along its new
///   facing, up to the tick in which it comes to head at `target`; then the rest of the distance at the stride's
///   average speed (the cycle's distance over its length, at its pace);
/// - **a turn in place**: it stops, its stride back to its start, and stands turning for the ticks its turn takes
///   but the last (in the last it heads at `target` and steps, as any unit whose turn ends within a tick); then the
///   whole distance at the average speed.
///
/// A curve that hasn't come to head at `target` after turning a whole revolution circles it: it turns in place.
/// Any other movement model has no curve to choose: false.
///
/// The quicker is taken wherever the stride is in its cycle and whatever the angle: a walker whose goal is straight
/// behind it walks the curve where that is the quicker (`systems/units.md > StrideMovement > Rules`, Turning, its
/// Details).
pub(super) fn walks_curve(
    movement: &MovementAttrs,
    speed_factor: f32,
    phase: f32,
    pos: Vec2,
    facing: f32,
    target: Vec2,
    rate: f32,
) -> bool {
    let Some(stride) = Stride::of(movement) else {
        return false;
    };
    let average = movement.max_speed() * speed_factor;
    if average <= 0.0 || rate <= 0.0 {
        return true;
    }
    // A whole revolution's ticks, and one more.
    let bound = (TAU / rate).ceil().min(MAX_ROLLOUT) as u32 + 1;
    let wanted = math::wrap_angle(math::vector_angle(target - pos));
    let mut turned = facing;
    let mut standing = 0;
    while standing < bound && !math::turn_toward(&mut turned, wanted, rate).done {
        standing += 1;
    }
    let in_place = standing as f32 + pos.distance(target) / average;
    let (mut at, mut heading, mut phase) = (pos, facing, phase);
    for tick in 1..=bound {
        let turn = math::turn_toward(&mut heading, math::wrap_angle(math::vector_angle(target - at)), rate);
        let (step, next) = stride.step_from(phase, speed_factor);
        phase = next;
        if turn.done {
            // Its step goes straight at `target`, no farther.
            let rest = (at.distance(target) - step).max(0.0);
            return tick as f32 + rest / average <= in_place;
        }
        at += math::facing_vector(heading) * step;
    }
    false
}

/// One tick of a StrideMovement unit's unordered move to `to`, a make-way sidestep's spot or where it comes clear of
/// a unit it overlaps (`systems/units.md > StrideMovement > Rules`, Unordered moves are walked too): it turns towards
/// `to` at its TurnRate by the quicker sequence ([`walks_curve`]). Turning in place, it stands this tick, its stride
/// back at its start: `None`. Else it takes its stride's step ([`take`]) along its new facing; heading at `to`, the
/// step ends on `to` if it reaches it. Returns the step, not applied: the move takes it through the collision step.
/// `turned` is the angle it turned.
pub(super) fn walk_to(
    movement: &MovementAttrs,
    mover: &mut Mover,
    pos: Vec2,
    facing: &mut f32,
    turned: &mut f32,
    to: Vec2,
) -> Option<Vec2> {
    let offset = to - pos;
    *turned = 0.0;
    if offset == Vec2::ZERO {
        return Some(Vec2::ZERO);
    }
    let (from, phase, rate) = (*facing, mover.stride, super::turn_rate(movement));
    let turn = math::turn_toward(facing, math::wrap_angle(math::vector_angle(offset)), rate);
    *turned = turn.angle;
    if !turn.done && !walks_curve(movement, mover.speed_factor, phase, pos, from, to, rate) {
        super::stand(mover);
        return None;
    }
    let step = take(movement, mover);
    let dist = offset.length();
    if turn.done {
        return Some(if dist <= step { offset } else { offset * (step / dist) });
    }
    // The curve: its step along its facing, no farther than abreast of `to` when `to` is within it.
    let ahead = math::facing_vector(*facing);
    let length = if dist <= step {
        step.min(offset.dot(ahead).max(0.0))
    } else {
        step
    };
    Some(ahead * length)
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
