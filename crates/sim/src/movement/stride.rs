//! `systems/units.md > StrideMovement`: a walking unit's position advances by the steps of its stride. The cycle,
//! StrideCycle long, is split into equal parts, each covering its share of the cycle's distance (MaxSpeed ×
//! StrideCycle), so each tick's step is the distance over the span of the cycle that tick plays. The speed factor
//! plays the cycle faster or slower, its steps the same length. Where the unit is in its cycle is `Mover::stride`
//! (saved and hashed while not 0). Each step is the difference of the distances covered from the cycle's start,
//! rounded to `STRIDE_STEP_GRAIN`. The TurnRate (the Placeholder's 1440 degrees a second) lets the unit turn and
//! step in one tick, so it walks a turn as a curve.

use crate::defs::MovementAttrs;
use crate::defs::STRIDE_STEP_GRAIN as STEP_GRAIN;
use crate::mover::Mover;
use crate::units::TICKS_PER_SECOND;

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
        let span = if self.ticks > 0.0 {
            mover.speed_factor / self.ticks
        } else {
            0.0
        };
        if span <= 0.0 {
            return (0.0, mover.stride);
        }
        let end = mover.stride + span;
        let cycles = end.floor();
        let phase = end - cycles;
        let step = cycles * self.reached(1.0) + self.reached(phase) - self.reached(mover.stride);
        (step.max(0.0), phase)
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
