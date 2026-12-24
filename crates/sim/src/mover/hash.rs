//! The state hash of the mover and its parts (`hash.rs`): every field, destructured, so that a new one doesn't
//! compile until it is hashed.

use super::{
    Approach, Locomotion, MoveGoal, MoveStatus, Mover, Orientation, PathState, Rejoin, Side, Sidestep, StepAside,
    Strafe, Takeoff,
};
use crate::hash::{StateHash, StateHasher};
use crate::jitter::{Jitter, Wait};
use crate::nav::PathGroup;

impl StateHash for MoveGoal {
    fn hash(&self, h: &mut StateHasher) {
        match self {
            MoveGoal::None => h.tag(0),
            MoveGoal::Point(p) => {
                h.tag(1);
                p.hash(h);
            }
            MoveGoal::Object { id, reach } => {
                h.tag(2);
                id.hash(h);
                reach.hash(h);
            }
        }
    }
}

impl StateHash for MoveStatus {
    fn hash(&self, h: &mut StateHasher) {
        // Fieldless enum: the discriminant is the declaration index.
        h.tag(*self as u8);
    }
}

impl StateHash for Locomotion {
    fn hash(&self, h: &mut StateHasher) {
        h.tag(*self as u8);
    }
}

impl StateHash for Orientation {
    fn hash(&self, h: &mut StateHasher) {
        match self {
            Orientation::Turning(toward) => {
                h.tag(0);
                toward.hash(h);
            }
            Orientation::Maintaining => h.tag(1),
        }
    }
}

impl StateHash for PathState {
    fn hash(&self, h: &mut StateHasher) {
        match self {
            PathState::None => h.tag(0),
            PathState::Wanted { since, group } => {
                h.tag(1);
                since.hash(h);
                match group {
                    None => h.tag(0),
                    Some(PathGroup { id, anchor }) => {
                        h.tag(1);
                        id.hash(h);
                        anchor.hash(h);
                    }
                }
            }
            PathState::Ready => h.tag(2),
        }
    }
}

impl StateHash for Side {
    fn hash(&self, h: &mut StateHasher) {
        h.tag(*self as u8);
    }
}

impl StateHash for Mover {
    fn hash(&self, h: &mut StateHasher) {
        let Mover {
            goal,
            status,
            locomotion,
            orientation,
            velocity,
            speed_factor,
            group,
            path,
            next,
            leg_start,
            rejoin,
            path_state,
            nav_version,
            planned_target,
            repaths_left,
            last_repath,
            avoid_tiles,
            best_remaining,
            last_progress,
            best_at,
            keeps_clock,
            strayed,
            best_turn,
            blocked_ticks,
            avoid_side,
            avoid_until,
            sidestep,
            exit,
            momentum,
            pressed,
            stride,
            stride_stop,
            stride_carry,
            exit_heading,
            detour_end,
            turn_end,
            turn_onto,
            creep_end,
            turn_speed,
            plan,
            presses_on,
            step_aside,
            orbit,
            strafe,
            takeoff,
            touchdown,
            reverses,
            rise,
            unfold,
            approach,
            way,
            through,
            jitter,
            // Set in phase 5a and taken in 5d of the same tick: never set between ticks.
            turn_to: _,
            creep_to: _,
            // A Field landing asked for: set in phase 5a and taken by the landing step of the same tick.
            field: _,
            // A tick's braking: set in phase 5a and taken in 5d of the same tick.
            brake: _,
        } = self;
        goal.hash(h);
        status.hash(h);
        locomotion.hash(h);
        orientation.hash(h);
        velocity.hash(h);
        speed_factor.hash(h);
        group.hash(h);
        path.hash(h);
        next.hash(h);
        leg_start.hash(h);
        path_state.hash(h);
        nav_version.hash(h);
        planned_target.hash(h);
        repaths_left.hash(h);
        last_repath.hash(h);
        avoid_tiles.hash(h);
        best_remaining.hash(h);
        last_progress.hash(h);
        blocked_ticks.hash(h);
        avoid_side.hash(h);
        avoid_until.hash(h);
        sidestep.hash(h);
        exit.hash(h);
        // The optional fields below hash each under a tag of its own, no two alike: 1 to 10, 12, 13, 18 to 22 and 24
        // to 30 (a tag within a field's own hash, after the field's tag, is the field's). A new field takes the next
        // number above the highest.
        // Only while the unit has some: the models that stop within the tick never do, so the states of
        // games without a DragMovement unit hash without the field.
        // A state with momentum differs from the same state without by the tag and the vector.
        if *momentum != glam::Vec2::ZERO {
            h.tag(1);
            momentum.hash(h);
        }
        // Likewise only while set, under a tag of its own: games without a unit in a portal's energy doorway
        // hash as before the field existed.
        if let Some(heading) = exit_heading {
            h.tag(2);
            heading.hash(h);
        }
        // Likewise only while the unit is on a detour round standing units.
        if *detour_end != 0 {
            h.tag(3);
            detour_end.hash(h);
        }
        // Likewise only while a wheeled or tracked unit makes a turn of its path, and whether it is the one onto a leg.
        if *turn_end != 0 {
            h.tag(27);
            turn_end.hash(h);
        }
        if *turn_onto {
            h.tag(28);
        }
        // Likewise only while it makes a creeping turn of its plan.
        if *creep_end != 0 {
            h.tag(33);
            creep_end.hash(h);
        }
        // Likewise only while a tracked unit makes a turn it began from a stop backing up.
        if *turn_speed != 0.0 {
            h.tag(35);
            turn_speed.hash(h);
        }
        // Likewise only while a tracked unit has a speed plan of its path.
        if !plan.is_empty() {
            h.tag(36);
            plan.hash(h);
        }
        // Likewise only on a leg that never counts as arrived short of its goal: an
        // Agent's leg back to a hatch.
        if *presses_on {
            h.tag(4);
        }
        // Likewise only while the unit is taking a contact step.
        if let Some(StepAside { along_y, to, end }) = step_aside {
            h.tag(5);
            along_y.hash(h);
            to.hash(h);
            // A turned Silhouette's step: hashed only where there is one, so a box's step hashes as before.
            if let Some(end) = end {
                h.tag(1);
                end.hash(h);
            }
        }
        // Likewise only while a Glider circles a point, and while it is on a strafing run: games without a
        // Glider hash as before the fields existed (`mover::flight`).
        if let Some(orbit) = orbit {
            h.tag(6);
            orbit.hash(h);
        }
        if let Some(Strafe { range, pass }) = strafe {
            h.tag(7);
            range.hash(h);
            // Fieldless enum: the discriminant is the declaration index.
            h.tag(*pass as u8);
        }
        // Likewise only while a Glider is on its takeoff run: games without a runway hash as before the field
        // existed.
        if let Some(Takeoff { end, along }) = takeoff {
            h.tag(8);
            end.hash(h);
            along.hash(h);
        }
        // Likewise only on a leg driven backwards (the Reverse order): games without one hash as before the
        // field existed.
        if *reverses {
            h.tag(9);
        }
        // Likewise only while an aircraft rises out of an air door: games without one hash as before the field
        // existed.
        if let Some(rise) = rise {
            h.tag(10);
            rise.hash(h);
        }
        // Likewise only while an aircraft unfolds.
        if let Some(unfold) = unfold {
            h.tag(12);
            unfold.hash(h);
        }
        // Likewise only while a Glider flies a landing approach, or holds still over its point: games without
        // one hash as before the field existed.
        if let Some(approach) = approach {
            h.tag(13);
            approach.hash(h);
        }
        // Likewise only while a StrideMovement unit is part way through its stride: games without infantry walking
        // hash as before the field existed.
        if *stride != 0.0 {
            h.tag(19);
            stride.hash(h);
        }
        // Likewise only while a stride under way has a stop planned, or a stride's leftover is carried.
        if let Some(stop) = stride_stop {
            h.tag(25);
            stop.hash(h);
        }
        if *stride_carry != 0.0 {
            h.tag(26);
            stride_carry.hash(h);
        }
        // Likewise only while a Glider lands along a runway or is down on one: games without one hash as before the
        // field existed.
        if let Some(super::Touchdown { from, to, run }) = touchdown {
            h.tag(18);
            from.hash(h);
            to.hash(h);
            run.end.hash(h);
            run.along.hash(h);
        }
        // Likewise only while the unit drives a way its behaviour handed it to a firing position: games without one
        // hash as before the field existed.
        if *way {
            h.tag(20);
        }
        // Likewise only on a leg driven through its end.
        if *through {
            h.tag(21);
        }
        // Likewise only while a path the deviation check asked for is on its way.
        if *keeps_clock {
            h.tag(29);
        }
        // Likewise only while the unit follows a path the deviation check asked for.
        if *strayed {
            h.tag(32);
        }
        // Likewise only once the unit has got on along its leg.
        if let Some(at) = best_at {
            h.tag(37);
            at.hash(h);
        }
        // Likewise only while the unit heads back to its planned route.
        if let Some(Rejoin { point, left, left_at }) = rejoin {
            h.tag(30);
            point.hash(h);
            left.hash(h);
            left_at.hash(h);
        }
        // Likewise only in the tick after a move that met an obstacle.
        if *pressed {
            h.tag(22);
        }
        // Likewise only while the game's start jitter is on and the unit is marked or waits to set off
        // (`crate::jitter`): games with the option off hash as before the field existed.
        if !jitter.is_clear() {
            h.tag(24);
            jitter.hash(h);
        }
        // Likewise only once the unit has made a planned turn in place on its path.
        if let Some((waypoint, angle)) = best_turn {
            h.tag(34);
            waypoint.hash(h);
            angle.hash(h);
        }
    }
}

impl StateHash for Jitter {
    fn hash(&self, h: &mut StateHasher) {
        // `went` is set only within a unit's turn of phase 5a.
        let Jitter {
            marked,
            fresh,
            went: _,
            wait,
        } = self;
        marked.hash(h);
        fresh.hash(h);
        match wait {
            None => h.tag(0),
            Some(wait) => {
                h.tag(1);
                wait.hash(h);
            }
        }
    }
}

impl StateHash for Wait {
    fn hash(&self, h: &mut StateHasher) {
        let Wait { until, walk } = self;
        until.hash(h);
        walk.hash(h);
    }
}

impl StateHash for Approach {
    fn hash(&self, h: &mut StateHasher) {
        // Fieldless enum: the discriminant is the declaration index.
        h.tag(*self as u8);
    }
}

impl StateHash for Sidestep {
    fn hash(&self, h: &mut StateHasher) {
        let Sidestep {
            dir,
            to,
            left,
            ticks_left,
            depth,
            for_group,
        } = self;
        dir.hash(h);
        to.hash(h);
        left.hash(h);
        ticks_left.hash(h);
        depth.hash(h);
        for_group.hash(h);
    }
}
