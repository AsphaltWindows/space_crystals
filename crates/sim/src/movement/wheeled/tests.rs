//! The FixedTurnRadiusMovement numbers alone: the signed speed, braking, the approach speed, backing up, and the
//! forward loop's circles. The scenario tests in `crates/sim/tests/vehicles/` cover a Seeker in a game.

use super::*;
use crate::defs::ObjectKind;

/// The Seeker's movement numbers (`factions/cults/units/seeker.md`).
fn seeker_movement() -> MovementAttrs {
    ObjectKind::Seeker.def().unit.as_ref().expect("a unit").movement
}

fn seeker(reverses: bool) -> Wheeled {
    let mover = Mover {
        reverses,
        ..Mover::default()
    };
    Wheeled::of(&seeker_movement(), &mover).expect("a FixedTurnRadiusMovement unit")
}

/// The signed speeds of the ticks from `speed` on, each towards `want`, until a tick changes nothing.
fn speeds(model: &Wheeled, mut speed: f32, want: f32) -> Vec<f32> {
    let mut out = Vec::new();
    loop {
        let next = model.next_speed(speed, want);
        if next == speed || out.len() > 100 {
            return out;
        }
        out.push(next);
        speed = next;
    }
}

#[test]
fn these_are_the_seeker_s_numbers() {
    assert_eq!(
        seeker(false),
        Wheeled {
            radius: 64.0,
            reverses: false,
            top: 4.0,
            accel: 0.25,
            start: 0.25,
            decel: 0.25
        }
    );
    // Backing up: ReverseMaxSpeed 1.5, ReverseAcceleration 0.125; Deceleration either way.
    assert_eq!(
        (seeker(true).top, seeker(true).accel, seeker(true).decel),
        (1.5, 0.125, 0.25)
    );
    // The other models have none.
    let walker = MovementAttrs::TurnRate {
        turn_rate: 1.0,
        acceleration: None,
        deceleration: None,
        max_speed: 4.0,
    };
    assert_eq!(Wheeled::of(&walker, &Mover::default()), None);
}

/// Acceptance (Speed). The speed comes before the move by it (module docs): 0.25, 0.5 … 4 su in the first sixteen ticks, 34 su
/// in all; braking, 3.75, 3.5 … 0, at rest in the 16th tick, 30 su on.
#[test]
fn from_rest_it_is_at_full_speed_in_its_sixteenth_tick_and_stops_in_sixteen() {
    let model = seeker(false);
    let up = speeds(&model, 0.0, f32::MAX);
    let want_up: Vec<f32> = (1..=16).map(|n| 0.25 * n as f32).collect();
    assert_eq!(up, want_up);
    assert_eq!(up.iter().sum::<f32>(), 34.0);
    let down = speeds(&model, 4.0, 0.0);
    let want_down: Vec<f32> = (0..16).rev().map(|n| 0.25 * n as f32).collect();
    assert_eq!(down, want_down);
    assert_eq!(down.iter().sum::<f32>(), 30.0);
}

/// `systems/units.md > UnitCollision > Collision Response (Un-sticking)`: a unit whose move met an obstacle restarts
/// from rest at the speed a frame's acceleration gives at the design's 16 frames a second
/// (`core/scale.md > Units in the design docs`): the Seeker's Acceleration, 256 su a second², a sixteenth of a second
/// long, 16 su a second at any rate of ticks. Unpressed, or pressed but already moving, it gains a tick's acceleration.
#[test]
fn a_blocked_unit_creeps_at_16_su_a_second_at_any_rate_of_ticks() {
    let ticks = crate::units::TICKS_PER_SECOND as f32;
    let accel = crate::units::per_sec2(256.0);
    let pressed = seeker(false).pressed(true);
    assert_eq!(pressed.next_speed(0.0, f32::MAX) * ticks, 16.0);
    assert_eq!(pressed.next_speed(0.0, f32::MAX), accel * ticks / 16.0);
    assert_eq!(seeker(false).pressed(false).next_speed(0.0, f32::MAX), accel);
    assert_eq!(pressed.next_speed(accel, f32::MAX), 2.0 * accel);
    // Never faster than it wants, nor than its top speed.
    assert_eq!(pressed.next_speed(0.0, 0.1), 0.1);
}

/// The approach speed is the highest from which braking by Deceleration stops the unit on the goal: from full speed
/// it brakes 34 su out (its step at full speed, then 3.75 + 3.5 + … + 0.25 = 30 su), and its last step, at most 0.25 su, lands
/// on the goal.
#[test]
fn the_approach_speed_brakes_in_time_and_lands_on_the_goal() {
    let model = seeker(false);
    assert_eq!(model.approach(1000.0), 4.0);
    assert_eq!(model.approach(34.0), 4.0);
    assert!(model.approach(33.0) < 4.0);
    assert_eq!(model.approach(30.0), 3.75);
    assert_eq!(model.approach(0.25), 0.25);
    assert_eq!(model.approach(0.0625), 0.0625);
    // Braking along it from 34 su out: one tick less of speed each tick, landing exactly.
    let (mut left, mut speed, mut ticks) = (34.0_f32, 4.0_f32, 0);
    while left > 0.0 {
        speed = model.next_speed(speed, model.approach(left));
        assert!(speed <= left + 1e-4, "it never passes the goal");
        left -= speed.min(left);
        ticks += 1;
        assert!(ticks < 40);
    }
    assert_eq!(ticks, 16);
    // From any distance it falls by at most Deceleration a tick.
    let mut dist = 200.0_f32;
    while dist > 0.0 {
        let next = (dist - model.approach(dist)).max(0.0);
        assert!(model.approach(dist) - model.approach(next) <= 0.25 + 1e-4, "at {dist}");
        dist = next;
    }
}

/// Acceptance (Reverse): the reverse speed goes down by ReverseAcceleration a tick to -1.5. A unit still rolling forward
/// when a Reverse begins brakes to rest first.
#[test]
fn backing_up_tops_at_reverse_max_speed_and_first_brakes_off_a_forward_speed() {
    let model = seeker(true);
    assert_eq!(
        speeds(&model, 0.0, f32::MAX),
        (1..=12).map(|n| -0.125 * n as f32).collect::<Vec<_>>()
    );
    assert_eq!(
        speeds(&model, 1.25, f32::MAX),
        [1.0, 0.75, 0.5, 0.25, 0.0]
            .into_iter()
            .chain((1..=12).map(|n| -0.125 * n as f32))
            .collect::<Vec<_>>()
    );
    // And forward, a unit still backing up brakes first.
    assert_eq!(
        speeds(&seeker(false), -0.75, 1.0),
        [-0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0]
    );
}

#[test]
fn the_sign_of_the_speed_is_the_side_of_the_facing_the_momentum_points_to() {
    let ahead = Vec2::new(0.0, 1.0);
    assert_eq!(speed_of(Vec2::new(0.0, 3.0), ahead), 3.0);
    assert_eq!(speed_of(Vec2::new(0.0, -3.0), ahead), -3.0);
    assert_eq!(speed_of(Vec2::ZERO, ahead), 0.0);
}

/// The forward loop: a waypoint inside the circle the unit turns on towards it can't be reached by turning, so it
/// steers straight on; one outside it, straight behind included, it turns towards.
#[test]
fn a_waypoint_inside_the_turning_circle_is_steered_past_straight_on() {
    let model = seeker(false);
    // Facing east (0): the right is south (+y on screen).
    let facing = 0.0;
    // 30 su to its right: within 64 su of the right circle's centre, (0, 64).
    assert_eq!(model.steer(facing, Vec2::new(0.0, 30.0)), (Vec2::new(30.0, 0.0), true));
    assert!(model.steer(facing, Vec2::new(10.0, -40.0)).1, "on its left");
    // Outside the circles: steered at.
    let ahead = Vec2::new(100.0, 0.0);
    assert_eq!(model.steer(facing, ahead), (ahead, false));
    let behind = Vec2::new(-20.0, 0.0);
    assert_eq!(
        model.steer(facing, behind),
        (behind, false),
        "straight behind is outside both"
    );
    let wide = Vec2::new(0.0, 130.0);
    assert_eq!(model.steer(facing, wide), (wide, false), "beyond the circle's far side");
    // Backing up the circles are the same, the way it drives the other.
    assert_eq!(
        seeker(true).steer(facing, Vec2::new(0.0, 30.0)),
        (Vec2::new(-30.0, 0.0), true)
    );
}
