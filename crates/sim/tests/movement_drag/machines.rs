//! The Robo Portal's three machines on the move: the Drone's start, the Observer beside it in the air, and the
//! Transporter's speed, turn and drift (`factions/colonists/units/drone.md > UnitBaseAttributes[HoverVehicle]`,
//! `factions/colonists/units/observer.md > Placeholder stats`, `factions/colonists/units/transporter.md > Placeholder
//! stats`).

use super::*;

const OBSERVER: ObjectKind = ObjectKind::Observer;
const TRANSPORTER: ObjectKind = ObjectKind::Transporter;
/// The Transporter's equilibrium of thrust and drag, space units per tick (160 su/s).
const TRANSPORTER_TOP: f32 = 5.0;

fn facing(t: &TestSim, n: u32) -> f32 {
    t.sim().object(ObjectId(n)).unwrap().facing
}

/// From rest, facing its way, a Drone passes 90 % of its top speed (192 su/s) in its 29th tick, 0.91 s: measured,
/// 89.7 % after 28 ticks and 92.6 % after 32, a second.
#[test]
fn a_drone_reaches_nine_tenths_of_its_top_speed_in_about_a_second() {
    let mut t = flat(24, 5).spawn(DRONE, Some(P1), SpawnAt::Point(centre(1, 2))).start();
    move_to(&mut t, 1, centre(22, 2));
    let speeds: Vec<f32> = (0..32).map(|_| step(&mut t).x).collect();
    let share = |tick: usize| speeds[tick - 1] / TOP;
    assert!(share(28) < 0.9 && share(29) >= 0.9, "90 % in its 29th tick: {speeds:?}");
    assert!((0.92..0.93).contains(&share(32)), "92.6 % after a second: {speeds:?}");
}

/// The Observer has the Drone's movement in the air: beside a Drone, both facing east and ordered west, it turns
/// as fast, 22.5° a tick (720°/s, half a circle in 8 ticks), covers the same step every tick, and reaches the same
/// top speed, 6 su a tick (192 su/s).
#[test]
fn an_observer_keeps_pace_with_a_drone_and_turns_as_fast() {
    let mut t = flat(40, 7)
        .spawn(DRONE, Some(P1), SpawnAt::Point(centre(38, 2)))
        .spawn(OBSERVER, Some(P1), SpawnAt::Point(centre(38, 4)))
        .start();
    for (n, row) in [(1, 2), (2, 4)] {
        let west = OrderKind::Move(Target::Point(centre(2, row)));
        t.order_at(1, P1, &[ObjectId(n)], west, false);
    }
    let mut steps = Vec::new();
    for tick in 1..=120 {
        let from = (t.pos(1), t.pos(2));
        t.step();
        let (drone, observer) = (t.pos(1) - from.0, t.pos(2) - from.1);
        assert!(
            (drone - observer).length() < 1e-4,
            "tick {tick}: the same step: {drone} and {observer}"
        );
        let (a, b) = (facing(&t, 1).abs(), facing(&t, 2).abs());
        assert!((a - b).abs() < 1e-4, "tick {tick}: the same facing: {a} and {b}");
        if tick <= 8 {
            let turned = core::f32::consts::FRAC_PI_8 * tick as f32;
            assert!((b - turned).abs() < 1e-4, "tick {tick}: 22.5° a tick: {b}");
        }
        steps.push(-observer.x);
    }
    let top = steps[steps.len() - 1];
    assert!((top - TOP).abs() < TOP * 0.01, "its top speed, 6: {steps:?}");
}

/// The Transporter has the Drone's floatiness at its lower top speed: facing east and ordered west, it turns half a
/// circle in 16 ticks, 0.5 s (11.25° a tick, 360°/s), then reaches 5 su a tick (160 su/s); stopped at that speed,
/// it drifts by its drag alone, keeping 0.922 of its speed a tick as the Drone's drag does (the same DragRatio): a
/// near stop in a second, measured 7.4 % of its speed left after 32 ticks, and at rest after 40, 1.25 s.
#[test]
fn a_transporter_travels_at_160_turns_half_a_circle_in_half_a_second_and_drifts_to_a_stop() {
    let mut t = flat(40, 5)
        .spawn(TRANSPORTER, Some(P1), SpawnAt::Point(centre(36, 2)))
        .start();
    move_to(&mut t, 1, centre(2, 2));
    for tick in 1..=16 {
        step(&mut t);
        let turned = core::f32::consts::PI / 16.0 * tick as f32;
        assert!(
            (facing(&t, 1).abs() - turned).abs() < 1e-4,
            "tick {tick}: 11.25° a tick: {}",
            facing(&t, 1)
        );
    }
    let speeds: Vec<f32> = (0..100).map(|_| -step(&mut t).x).collect();
    let top = speeds[speeds.len() - 1];
    assert!(
        (top - TRANSPORTER_TOP).abs() < TRANSPORTER_TOP * 0.01,
        "its top speed, 5: {speeds:?}"
    );
    assert!(
        speeds.iter().all(|&v| v <= TRANSPORTER_TOP + 1e-4),
        "never past it: {speeds:?}"
    );
    t.order_at(t.sim().tick() + 1, P1, &[ObjectId(1)], OrderKind::Stop, false);
    let mut drift = vec![top];
    for _ in 0..64 {
        let d = step(&mut t);
        assert_eq!(t.mover(1).goal, MoveGoal::None);
        if d == Vec2::ZERO {
            break;
        }
        drift.push(d.length());
    }
    assert_eq!(t.mover(1).locomotion, Locomotion::Stationary, "at rest: {drift:?}");
    for pair in drift.windows(2) {
        assert!((pair[1] / pair[0] - KEEP).abs() < 1e-3, "its drag alone: {drift:?}");
    }
    let ticks = drift.len() - 1;
    assert!(drift[32] < TRANSPORTER_TOP * 0.08, "a near stop in a second: {drift:?}");
    assert!(
        (38..=40).contains(&ticks),
        "at rest in 1.25 s: {ticks} ticks, {drift:?}"
    );
}
