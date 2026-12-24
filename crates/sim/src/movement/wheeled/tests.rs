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
            radius: 72.0,
            reverses: false,
            top: 9.0,
            accel: 0.28125,
            start: 0.28125,
            decel: 0.46875
        }
    );
    // Backing up: ReverseMaxSpeed 8, ReverseAcceleration 0.375; Deceleration either way.
    assert_eq!(
        (seeker(true).top, seeker(true).accel, seeker(true).decel),
        (8.0, 0.375, 0.46875)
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

/// Acceptance (Speed). The speed comes before the move by it (module docs): 0.28125, 0.5625 … 9 su in the first 32
/// ticks (288 su/s in a second), 148.5 su in all (0.28125 × 32 × 33 ÷ 2); braking by 0.46875 a tick from 9, 8.53125 …
/// 0.09375 in the first 19 ticks and at rest in the 20th (9 ÷ 0.46875 = 19.2), 81.9375 su on (9 × 19 − 0.46875 ×
/// 19 × 20 ÷ 2).
#[test]
fn from_rest_it_is_at_full_speed_in_its_thirty_second_tick_and_stops_in_twenty() {
    let model = seeker(false);
    let up = speeds(&model, 0.0, f32::MAX);
    let want_up: Vec<f32> = (1..=32).map(|n| 0.28125 * n as f32).collect();
    assert_eq!(up, want_up);
    assert_eq!(up.iter().sum::<f32>(), 148.5);
    let down = speeds(&model, 9.0, 0.0);
    let want_down: Vec<f32> = (1..=19).map(|n| 9.0 - 0.46875 * n as f32).chain([0.0]).collect();
    assert_eq!(down, want_down);
    assert_eq!(down.iter().sum::<f32>(), 81.9375);
}

/// `systems/units.md > UnitCollision > Collision Response (Un-sticking)`: a unit whose move met an obstacle restarts
/// from rest at the speed a frame's acceleration gives at the design's 16 frames a second
/// (`core/scale.md > Units in the design docs`): the Seeker's Acceleration, 288 su a second², a sixteenth of a second
/// long, 18 su a second at any rate of ticks. Unpressed, or pressed but already moving, it gains a tick's acceleration.
#[test]
fn a_blocked_unit_creeps_at_18_su_a_second_at_any_rate_of_ticks() {
    let ticks = crate::units::TICKS_PER_SECOND as f32;
    let accel = crate::units::per_sec2(288.0);
    let pressed = seeker(false).pressed(true);
    assert_eq!(pressed.next_speed(0.0, f32::MAX) * ticks, 18.0);
    assert_eq!(pressed.next_speed(0.0, f32::MAX), accel * ticks / 16.0);
    assert_eq!(seeker(false).pressed(false).next_speed(0.0, f32::MAX), accel);
    assert_eq!(pressed.next_speed(accel, f32::MAX), 2.0 * accel);
    // Never faster than it wants, nor than its top speed.
    assert_eq!(pressed.next_speed(0.0, 0.1), 0.1);
}

/// The approach speed is the highest from which braking by Deceleration stops the unit on the goal: far off it is
/// the top speed, and within a tick of braking (0.46875 su) of the goal it is the distance itself, landing on it.
#[test]
fn the_approach_speed_brakes_in_time_and_lands_on_the_goal() {
    let model = seeker(false);
    assert_eq!(model.approach(1000.0), 9.0);
    assert_eq!(model.approach(0.46875), 0.46875);
    assert_eq!(model.approach(0.0625), 0.0625);
    assert!(model.approach(20.0) < 9.0);
    // Braking along it from 100 su out: the speed follows the approach speed down, landing exactly.
    let (mut left, mut speed, mut ticks) = (100.0_f32, 9.0_f32, 0);
    while left > 0.0 {
        speed = model.next_speed(speed, model.approach(left));
        assert!(speed <= left + 1e-4, "it never passes the goal");
        left -= speed.min(left);
        ticks += 1;
        assert!(ticks < 60);
    }
    // From any distance it falls by at most Deceleration a tick.
    let mut dist = 200.0_f32;
    while dist > 0.0 {
        let next = (dist - model.approach(dist)).max(0.0);
        assert!(
            model.approach(dist) - model.approach(next) <= 0.46875 + 1e-4,
            "at {dist}"
        );
        dist = next;
    }
}

/// Acceptance (Reverse): the reverse speed goes down by ReverseAcceleration a tick to -8. A unit still rolling forward
/// when a Reverse begins brakes to rest first.
#[test]
fn backing_up_tops_at_reverse_max_speed_and_first_brakes_off_a_forward_speed() {
    let model = seeker(true);
    assert_eq!(
        speeds(&model, 0.0, f32::MAX),
        (1..=21).map(|n| -0.375 * n as f32).chain([-8.0]).collect::<Vec<_>>()
    );
    assert_eq!(
        speeds(&model, 1.25, f32::MAX),
        [0.78125, 0.3125, 0.0]
            .into_iter()
            .chain((1..=21).map(|n| -0.375 * n as f32))
            .chain([-8.0])
            .collect::<Vec<_>>()
    );
    // And forward, a unit still backing up brakes first.
    assert_eq!(
        speeds(&seeker(false), -0.75, 1.0),
        [-0.28125, 0.0, 0.28125, 0.5625, 0.84375, 1.0]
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
    // 30 su to its right: within 72 su of the right circle's centre, (0, 72).
    assert_eq!(
        model.steer(facing, Vec2::new(0.0, 30.0), 0.0),
        (Vec2::new(30.0, 0.0), true)
    );
    assert!(model.steer(facing, Vec2::new(10.0, -40.0), 0.0).1, "on its left");
    // Outside the circles: steered at.
    let ahead = Vec2::new(100.0, 0.0);
    assert_eq!(model.steer(facing, ahead, 0.0), (ahead, false));
    let behind = Vec2::new(-20.0, 0.0);
    assert_eq!(
        model.steer(facing, behind, 0.0),
        (behind, false),
        "straight behind is outside both"
    );
    let wide = Vec2::new(0.0, 150.0);
    assert_eq!(
        model.steer(facing, wide, 0.0),
        (wide, false),
        "beyond the circle's far side"
    );
    // Backing up the circles are the same, the way it drives the other.
    assert_eq!(
        seeker(true).steer(facing, Vec2::new(0.0, 30.0), 0.0),
        (Vec2::new(-30.0, 0.0), true)
    );
}
