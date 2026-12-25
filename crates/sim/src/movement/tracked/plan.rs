//! The speed plan of SpeedTurnRadiusMovement (`systems/units.md > SpeedTurnRadiusMovement`, Tracked pathfinding
//! approach): one pass along the whole path, from its end backwards, so that the unit slows soon enough for each of
//! its corners, however many lie ahead, and gains speed by its law between them. Each waypoint's cap (`Mover::plan`)
//! is the lowest of its own corner's speed, the corner choice from the top speed as for the corner ahead
//! ([`Tracked::corner_speed`], `Tracked::ahead`), and the speed from which braking by Deceleration over the leg to the
//! next waypoint brings it down to that one's cap ([`Tracked::brake_to`]), and so to each corner after it. The
//! waypoints of a turn under way (`Mover::turn_end`) have no corner of their own: on them it keeps its arc's speed
//! (`Tracked::keeps`). Nor has the path's end: the goal's approach brakes for it.
//!
//! Built with the path, from the waypoint the unit heads for on, and for the waypoints a turn splices into it
//! ([`spliced`]), never per tick: each tick reads the cap of the waypoint after its steering waypoint
//! ([`Tracked::planned`]), and the corner at its steering waypoint is the corner ahead's. So a path with one corner
//! is driven as the corner ahead alone drives it. On a leg of the Reverse order the plan is built at its reverse
//! speeds, as its corner choice backing up is (`docs/movement.md > 6.12`). Deterministic: the corner choice's own
//! tests, `+ − × ÷` and the leg lengths' `sqrt`.

use glam::Vec2;

use super::Tracked;
use crate::movement::collide::World;
use crate::movement::model::Model;
use crate::mover::Mover;

impl Tracked {
    /// Builds `mover`'s plan in full (module docs) where it isn't in step with its path: from the waypoint it heads
    /// for on, its top speed for those it has passed.
    pub(in crate::movement) fn plan(&self, world: &World, mover: &mut Mover) {
        let len = mover.path.len();
        if mover.plan.len() == len {
            return;
        }
        mover.plan.clear();
        mover.plan.resize(len, self.top);
        self.build(world, mover, usize::from(mover.next), len);
    }

    /// Builds the caps of `mover`'s waypoints `from..upto`, backwards from the cap of the waypoint `upto` (module
    /// docs).
    fn build(&self, world: &World, mover: &mut Mover, from: usize, upto: usize) {
        let last = mover.path.len().saturating_sub(1);
        let turn_end = usize::from(mover.turn_end);
        for k in (from..upto).rev() {
            let after = match mover.plan.get(k + 1) {
                Some(&cap) if cap < self.top => self.brake_to(mover.path[k].distance(mover.path[k + 1]), cap),
                _ => self.top,
            };
            let own = if k == 0 || k >= last || k < turn_end {
                self.top
            } else {
                let (into, out) = (mover.path[k] - mover.path[k - 1], mover.path[k + 1] - mover.path[k]);
                self.corner_at(world, mover.path[k], into, out).unwrap_or(self.top)
            };
            mover.plan[k] = own.min(after);
        }
    }

    /// The most the unit at `pos`, with the step `step`, may go this tick for the corners after its steering waypoint
    /// `mover.path[mover.next]` (module docs): braking by Deceleration from it brings it to the planned cap of the
    /// waypoint after that one once it is within a step of it, where it passes it, along the way to its steering
    /// waypoint and the leg on from there. Infinite where nothing after its steering waypoint slows it.
    pub(in crate::movement) fn planned(&self, pos: Vec2, mover: &Mover, step: f32) -> f32 {
        let next = usize::from(mover.next);
        match (mover.plan.get(next + 1), mover.path.get(next), mover.path.get(next + 1)) {
            (Some(&cap), Some(&at), Some(&after)) if cap < self.top => {
                self.brake_to(pos.distance(at) + at.distance(after) - step, cap)
            }
            _ => f32::INFINITY,
        }
    }
}

/// Keeps the plan of a unit whose model is `model` in step with its path after a turn spliced `given` waypoints into
/// it at `at` in place of `replaced` (`movement::turns`, `movement::creep`), its `Mover::turn_end` set: their caps,
/// built backwards from the waypoint after them, take the place of those replaced. A plan out of step with the path
/// before is emptied, to be built in full in the unit's next step. Nothing for any other model.
pub(in crate::movement) fn spliced(
    model: &Model,
    world: &World,
    mover: &mut Mover,
    at: usize,
    replaced: usize,
    given: usize,
) {
    let Model::Tracked(tracked) = model else {
        return;
    };
    if mover.plan.len() + given != mover.path.len() + replaced {
        mover.plan.clear();
        return;
    }
    let top = tracked.top;
    mover.plan.splice(at..at + replaced, core::iter::repeat_n(top, given));
    tracked.build(world, mover, at, at + given);
}
