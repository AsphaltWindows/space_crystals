//! The DragMovement numbers alone: the thrust, the approach speed and the braking it plans. The scenario tests
//! in `crates/sim/tests/movement_drag/` cover a Drone in a game.

use super::*;
use crate::defs::ObjectKind;
use crate::units::{per_sec, per_sec2};

/// `factions/colonists/units/drone.md > UnitBaseAttributes[HoverVehicle]`, thrust and drag ×1.5 of [`WEAKER_DRONE`],
/// the same top speed.
const DRONE: MovementAttrs = MovementAttrs::Drag {
    forward_acceleration: per_sec2(230.4),
    omni_directional_acceleration: per_sec2(76.8),
    drag_ratio: per_sec(2.4),
    turn_rate: per_sec(4.0 * core::f32::consts::PI),
};

/// The Drone with two thirds of its thrust and drag and the same top speed: the reference [`DRONE`] is measured
/// against.
const WEAKER_DRONE: MovementAttrs = MovementAttrs::Drag {
    forward_acceleration: per_sec2(153.6),
    omni_directional_acceleration: per_sec2(51.2),
    drag_ratio: per_sec(1.6),
    turn_rate: per_sec(4.0 * core::f32::consts::PI),
};

fn drone(rugged: bool) -> Drag {
    Drag::of(&DRONE, 1.0, rugged).expect("a DragMovement unit")
}

/// The distance a unit covers braking from `speed` to rest with the thrust `brake`, and the ticks it takes:
/// `v ← v × keep − brake`.
fn braking(model: &Drag, brake: f32, mut speed: f32) -> (f32, u32) {
    let (mut dist, mut ticks) = (0.0, 0);
    loop {
        speed = speed * model.keep - brake;
        if speed <= 0.0 {
            return (dist, ticks);
        }
        dist += speed;
        ticks += 1;
    }
}

/// The unit's speed after each of `ticks` ticks from rest, facing east and wanting 4 su a tick east: steps 2 and 3
/// of the scheme.
fn from_rest(model: &Drag, ticks: usize) -> Vec<f32> {
    let mut v = Vec2::ZERO;
    let mut speeds = Vec::new();
    for _ in 0..ticks {
        let (thrust, reached) = model.thrust(Vec2::new(4.0, 0.0) - v * model.keep, Vec2::X);
        v = if reached {
            Vec2::new(4.0, 0.0)
        } else {
            v * model.keep + thrust
        };
        speeds.push(v.x);
    }
    speeds
}

/// The first distance from its goal at which a unit at top speed begins to brake: the approach speed falls below
/// the top speed there.
fn brakes_at(model: &Drag) -> f32 {
    (0..2000)
        .map(|step| step as f32 * 0.05)
        .rfind(|&dist| model.approach(dist) < model.top)
        .expect("it brakes somewhere")
}

/// The numbers here are the Drone's own, as its def gives them: a change of the design's numbers fails here first,
/// and the bounds below are measured again.
#[test]
fn these_are_the_drone_s_numbers() {
    let unit = ObjectKind::Drone.def().unit.as_ref().expect("a unit");
    assert_eq!(unit.movement, DRONE);
}

/// `systems/units.md > DragMovement`: top speed is where thrust and drag balance, `(Omni + Forward) / DragRatio`; a
/// HoverVehicle's DragRatio is doubled on Rugged terrain, which halves it. Only DragMovement units have the model, and
/// a mode that slows the unit scales its thrust.
#[test]
fn top_speed_is_where_thrust_and_drag_balance() {
    let (open, rugged) = (drone(false), drone(true));
    assert!((open.top - 4.0).abs() < 1e-4 && (rugged.top - 2.0).abs() < 1e-4);
    // A tick's drag leaves 1 − 0.075 of the velocity, and on Rugged terrain 1 − 2 × 0.075.
    assert!((open.keep - 0.925).abs() < 1e-6 && (rugged.keep - 0.85).abs() < 1e-6);
    assert_eq!(
        (rugged.forward, rugged.omni),
        (open.forward, open.omni),
        "the thrust is the same"
    );
    let slowed = Drag::of(&DRONE, 0.5, false).unwrap();
    assert!((slowed.top - 2.0).abs() < 1e-4 && (slowed.omni - 0.0375).abs() < 1e-6);
    // The top speed is kept: on either ground it is the one [`WEAKER_DRONE`] gives.
    for rugged in [false, true] {
        let before = Drag::of(&WEAKER_DRONE, 1.0, rugged).unwrap();
        assert!((drone(rugged).top - before.top).abs() < 1e-4);
    }
    let walker = MovementAttrs::TurnRate {
        turn_rate: 1.0,
        acceleration: None,
        deceleration: None,
        max_speed: 4.0,
    };
    assert_eq!(Drag::of(&walker, 1.0, false), None);
}

/// Step 3: omni-directional thrust any way, forward thrust along the facing only. Facing east, the unit gets
/// 0.3 eastwards, 0.075 westwards or sideways, and a wish within its reach exactly.
#[test]
fn the_thrust_is_omni_any_way_plus_forward_along_the_facing() {
    let model = drone(false);
    let near = |a: Vec2, b: Vec2| (a - b).length() < 1e-5;
    let (thrust, reached) = model.thrust(Vec2::new(5.0, 0.0), Vec2::X);
    assert!(near(thrust, Vec2::new(0.3, 0.0)) && !reached);
    let (thrust, reached) = model.thrust(Vec2::new(-5.0, 0.0), Vec2::X);
    assert!(
        near(thrust, Vec2::new(-0.075, 0.0)) && !reached,
        "no forward thrust backwards"
    );
    let (thrust, reached) = model.thrust(Vec2::new(0.0, 5.0), Vec2::X);
    assert!(near(thrust, Vec2::new(0.0, 0.075)) && !reached);
    // Forward and sideways at once: all the forward thrust, and the omni thrust on what is left.
    let (thrust, _) = model.thrust(Vec2::new(0.15, 3.0), Vec2::X);
    assert!(near(thrust, Vec2::new(0.15, 0.075)));
    for want in [Vec2::new(0.25, 0.05), Vec2::new(-0.025, 0.0375), Vec2::ZERO] {
        assert_eq!(model.thrust(want, Vec2::X), (want, true));
    }
}

/// The scheme from rest, facing the way it goes: `v ← v + 0.3 − 0.075 v` gives 0.3, 0.5775, 0.8342, …, and `4 × (1 −
/// 0.925ⁿ)` after `n` ticks: within 1 % of 4 after 60.
///
/// Measured: 66.4 % of its top speed after 14 ticks and 95.6 % after 40 (80.3 % after 20), where the baseline numbers
/// gave 51.2 % and 87.1 % (64.2 % after 20, 95.8 % after 60, within 1 % after 88).
#[test]
fn from_rest_the_speed_follows_the_scheme_to_its_equilibrium() {
    let model = drone(false);
    let speeds = from_rest(&model, 120);
    for (got, want) in speeds.iter().zip([0.3, 0.5775, 0.8341875, 1.0716234]) {
        assert!((got - want).abs() < 1e-4, "{speeds:?}");
    }
    let mut power = 1.0;
    for (n, &speed) in speeds.iter().enumerate() {
        power *= 0.925;
        assert!((speed - 4.0 * (1.0 - power)).abs() < 1e-3, "tick {}: {speed}", n + 1);
    }
    let within_1_percent = speeds.iter().position(|&s| s >= 3.96).expect("it gets there") + 1;
    assert_eq!(within_1_percent, 60);
    assert!(speeds.iter().all(|&s| s <= 4.0));
    // About 65 % after 14 ticks, close to full speed after 40.
    let share = |speeds: &[f32], tick: usize| speeds[tick - 1] / 4.0;
    assert!((0.65..=0.70).contains(&share(&speeds, 14)), "{}", share(&speeds, 14));
    assert!(share(&speeds, 40) >= 0.955, "{}", share(&speeds, 40));
    // Before it: 65 % only after 20 ticks and 96 % after 60.
    let before = from_rest(&Drag::of(&WEAKER_DRONE, 1.0, false).unwrap(), 120);
    assert!(share(&before, 14) < 0.53 && share(&before, 40) < 0.88, "{before:?}");
    assert!((0.64..=0.65).contains(&share(&before, 20)), "{before:?}");
    // On Rugged terrain: 2.
    let rugged = drone(true);
    let mut v = 0.0_f32;
    for _ in 0..120 {
        v = v * rugged.keep + 0.3;
    }
    assert!((v - 2.0).abs() < 0.02);
}

/// The documented bound: from top speed the Drone stops within 29 su and 20 ticks, braking with its
/// omni-directional thrust (`v ← 0.925 v − 0.075`); on Rugged terrain, from its 2 there, within 7 su and 9 ticks.
/// On its way to a goal it plans with [`PLANNED_BRAKE`] of that thrust, 30 su and 21 ticks, and begins to brake
/// a step before: 35 su from its goal.
///
/// Measured, 28.7 su in 20 ticks stopped, where [`WEAKER_DRONE`] gives 44.6 su in 31 ticks.
#[test]
fn the_stopping_distance_from_top_speed_is_within_the_documented_bound() {
    let model = drone(false);
    let (dist, ticks) = braking(&model, model.omni, 4.0);
    assert!(
        (28.0..=29.0).contains(&dist) && ticks <= 20,
        "{dist} su in {ticks} ticks"
    );
    let before = Drag::of(&WEAKER_DRONE, 1.0, false).unwrap();
    let (drifted, took) = braking(&before, before.omni, 4.0);
    assert!(
        (44.0..=45.0).contains(&drifted) && took == 31,
        "{drifted} su in {took} ticks, more than the Drone's drag allows"
    );
    assert!(dist < drifted * 0.65 && ticks < took, "less drift than the weaker drag");
    let (dist, ticks) = braking(&model, model.omni * PLANNED_BRAKE, 4.0);
    assert!(
        (29.0..=30.0).contains(&dist) && ticks <= 21,
        "{dist} su in {ticks} ticks"
    );
    // The plan itself: the first distance at which the approach speed is below top speed.
    let at = brakes_at(&model);
    assert!((33.0..=35.0).contains(&at), "a step of 8 and 27 su: {at}");
    assert!(at < brakes_at(&before), "it brakes earlier than with the weaker drag");
    let rugged = drone(true);
    let (dist, ticks) = braking(&rugged, rugged.omni, 2.0);
    assert!(dist <= 7.0 && ticks <= 9, "{dist} su in {ticks} ticks");
}

/// The approach speed is the highest speed the unit still stops from: a step at it and then braking covers the
/// distance exactly (short of top speed), it never falls faster than braking follows, and within one braking
/// tick of the goal it is the distance itself, so the unit lands on the goal.
#[test]
fn the_approach_speed_is_the_highest_the_unit_still_stops_from() {
    for model in [drone(false), drone(true), Drag::of(&DRONE, 0.5, false).unwrap()] {
        let brake = model.omni * PLANNED_BRAKE;
        let last = brake / model.keep;
        let mut before = 0.0;
        for step in 0..4000 {
            let dist = step as f32 * 0.025;
            let speed = model.approach(dist);
            assert!(speed >= before && speed <= model.top, "it only grows with the distance");
            before = speed;
            if dist <= last {
                assert_eq!(speed, dist.min(model.top));
                continue;
            }
            let (stops_in, _) = braking(&model, brake, speed);
            if speed < model.top {
                assert!((speed + stops_in - dist).abs() < 2e-3, "{dist}: {speed} + {stops_in}");
            } else {
                assert!(speed + stops_in <= dist + 2e-3);
            }
            // The next tick's speed is within reach of braking.
            let next = model.approach(dist - speed);
            assert!(next >= speed * model.keep - brake - 1e-4, "{dist}: {speed} then {next}");
        }
    }
}

/// A unit following the approach speed down from top speed lands exactly on its goal, at rest, without ever
/// passing it: every tick's wish is within its thrust, with the reserve of [`PLANNED_BRAKE`] for the rounding.
#[test]
fn braking_along_the_approach_speed_lands_exactly_on_the_goal() {
    let model = drone(false);
    // A goal nearer than the stopping distance from top speed is overrun: the unit was sent too late.
    let too_late = brakes_at(&model);
    for goal in [3.0_f32, 30.0, 34.7, 41.7, 77.3, 128.0, 500.0] {
        let (mut pos, mut v, mut ticks) = (0.0_f32, model.top, 0);
        while pos != goal {
            let want = model.approach((goal - pos).abs()).copysign(goal - pos);
            let (thrust, reached) = model.thrust(Vec2::new(want - v * model.keep, 0.0), Vec2::X);
            v = if reached { want } else { v * model.keep + thrust.x };
            pos = if reached && want == goal - pos { goal } else { pos + v };
            ticks += 1;
            assert!(ticks < 200, "goal {goal}: at {pos} with {v}");
            if goal > too_late {
                assert!(pos <= goal, "goal {goal}: overshot to {pos}");
                assert!(
                    reached || want >= model.top - 1e-3,
                    "goal {goal} at {pos}: {v} to {want}"
                );
            }
        }
        assert!(
            v.abs() <= model.omni / model.keep + 1e-5,
            "one tick of braking stops it: {v}"
        );
    }
}

/// Degenerate numbers still give finite speeds: nothing to brake with (drag alone stops the unit), and a drag
/// that takes everything.
#[test]
fn degenerate_numbers_give_finite_speeds() {
    assert_eq!(approach_speed(10.0, 0.9, 0.0, 8.0), 10.0 * (1.0 - 0.9));
    assert_eq!(approach_speed(10.0, 0.0, 0.2, 0.8), 0.8);
    assert_eq!(approach_speed(0.0, 0.9, 0.2, 8.0), 0.0);
}

/// `factions/gdo/units/hornet.md > Placeholder stats`, an air HoverCraft's.
const HORNET: MovementAttrs = MovementAttrs::Drag {
    forward_acceleration: per_sec2(204.8),
    omni_directional_acceleration: per_sec2(25.6),
    drag_ratio: per_sec(1.6),
    turn_rate: per_sec(128.0 * crate::math::PI / 180.0),
};

/// The Hornet's model, braking by drag alone if `drag_only`, as its base does, or with its thrust.
fn hornet(drag_only: bool) -> Drag {
    Drag::of(&HORNET, 1.0, false)
        .expect("a DragMovement unit")
        .braking_by_drag(drag_only)
}

/// A unit's drift without a goal from `speed` east, facing east ([`Drag::coast`] on open ground): the distance it
/// covers to rest and the ticks it moves.
fn drift(model: &Drag, speed: f32) -> (f32, u32) {
    use crate::ids::ObjectId;
    use crate::movement::MoveCounters;
    use crate::movement::space::Body;
    let start = Vec2::new(1000.0, 1000.0);
    let bodies = [Body {
        id: ObjectId(1),
        owner: None,
        pos: start,
        half: Vec2::splat(24.0),
        oriented: None,
        velocity: Vec2::ZERO,
        heading: Vec2::X,
        stationary: false,
        progress: None,
        arrived_with: None,
        yields: false,
        gathers: false,
        leads: true,
        leg_began: None,
        moved: 0,
        crushes: false,
        crushable: false,
    }];
    let mut counters = MoveCounters::default();
    let mut world = World {
        grid: None,
        layer: None,
        bodies: &bodies,
        me: 0,
        contact: crate::defs::ContactStep::Sideways,
        door: None,
        lanes: &mut Vec::new(),
        counters: &mut counters,
        mine: bodies[0],
    };
    let mut mover = Mover {
        momentum: Vec2::new(speed, 0.0),
        ..Mover::default()
    };
    let (mut pos, mut ticks) = (start, 0);
    loop {
        model.coast(&mut pos, 0.0, &mut mover, &mut world, &mut Vec::new());
        if mover.velocity == Vec2::ZERO {
            return (pos.x - start.x, ticks);
        }
        assert_eq!(pos.y, start.y, "straight on");
        ticks += 1;
        assert!(ticks < 1000, "it comes to rest");
    }
}

/// The numbers here are the Hornet's own, and its base, the HoverCraft, brakes by drag alone, where the
/// HoverVehicle, the ground hover units' base, brakes with its thrust (`UnitBaseDef::brakes_by_drag`).
#[test]
fn these_are_the_hornet_s_numbers_and_its_base_brakes_by_drag() {
    let unit = ObjectKind::Hornet.def().unit.as_ref().expect("a unit");
    assert_eq!(unit.movement, HORNET);
    assert!(unit.base_def().brakes_by_drag);
    let drone = ObjectKind::Drone.def().unit.as_ref().expect("a unit");
    assert!(
        !drone.base_def().brakes_by_drag,
        "a ground hover unit brakes with its thrust"
    );
    assert!((hornet(true).top - 4.5).abs() < 1e-4);
}

/// `systems/units.md > DragMovement`. From top speed a Hornet without a goal drifts to rest by its drag alone, `v ←
/// 0.95 v`, about as far as its DragRatio gives (`v × keep / (1 − keep)`, 85.5 su): 84.5 su in 87 ticks, until a
/// frame's thrust at the design's 16 frames a second, 0.05 su a tick (`super::super::creep_speed`), holds it still.
/// Braking with its thrust, as a ground hover unit does (`v ← 0.95 v − 0.025`), it would stop within 63 su in 44 ticks;
/// and the Drone still does, within 29 su in 20 ticks.
#[test]
fn an_air_hovercraft_drifts_to_rest_by_drag_alone() {
    let model = hornet(true);
    let (dist, ticks) = drift(&model, 4.5);
    let by_drag = 4.5 * model.keep / (1.0 - model.keep);
    assert!(
        (84.0..=86.0).contains(&dist) && dist <= by_drag,
        "{dist} su in {ticks} ticks"
    );
    // It moves while what its drag leaves is more than that thrust takes.
    let hold = super::super::creep_speed(model.omni);
    let moving = std::iter::successors(Some(4.5 * model.keep), |v| Some(v * model.keep))
        .take_while(|&v| v > hold)
        .count();
    assert_eq!((ticks, moving), (87, 87), "{dist} su");
    let (thrust_dist, thrust_ticks) = drift(&hornet(false), 4.5);
    assert!(
        (62.0..=64.0).contains(&thrust_dist) && thrust_ticks == 44,
        "{thrust_dist} su in {thrust_ticks} ticks"
    );
    let (drone_dist, drone_ticks) = drift(&drone(false), 4.0);
    assert!(
        drone_dist <= 29.0 && drone_ticks <= 20,
        "{drone_dist} su in {drone_ticks} ticks"
    );
}

/// Its approach plans the same braking: no thrust against its motion, then the frame's thrust that holds it still
/// ([`Drag::braking`]), which lands it ([`Drag::lands`]). It begins to slow about 89 su before its goal, where braking
/// with its thrust would begin some 68 su before; following the plan down from top speed, every tick's wish is what
/// its drag keeps of its speed, or more, and it lands exactly on the goal at a speed a frame's thrust holds still,
/// after as many ticks of slowing as its drift takes to rest, give or take two (89 and 87): its last crawl lasts as
/// long a second at any rate of ticks. A goal nearer than that is overrun from top speed, but not from rest.
#[test]
fn braking_by_drag_alone_plans_no_thrust_against_the_motion() {
    let model = hornet(true);
    let at = brakes_at(&model);
    assert!((88.0..=90.0).contains(&at), "{at}");
    let by_thrust = brakes_at(&hornet(false));
    assert!((66.0..=70.0).contains(&by_thrust), "{by_thrust}");
    let a_frame_s = super::super::creep_speed(model.omni);
    let (_, drifting) = drift(&model, model.top);
    for goal in [3.0_f32, 30.0, 89.9, 120.0, 400.0] {
        let mut v = if goal > at { model.top } else { 0.0 };
        let (mut pos, mut ticks, mut slowing) = (0.0_f32, 0, 0_u32);
        while pos != goal {
            let want = model.approach(goal - pos);
            assert!(want <= model.top && pos < goal, "goal {goal}: at {pos} with {v}");
            if v > 0.0 {
                assert!(
                    want >= v * model.keep - 1e-3,
                    "goal {goal} at {pos}: {v} to {want}, braking by thrust"
                );
            }
            let change = Vec2::new(want - v * model.keep, 0.0);
            let (thrust, reached) = model.thrust(change, Vec2::X);
            let reached = reached || model.lands(Vec2::new(want, 0.0), change, Vec2::X);
            v = if reached { want } else { v * model.keep + thrust.x };
            pos = if reached && want == goal - pos { goal } else { pos + v };
            ticks += 1;
            if v < model.top {
                slowing += 1;
            }
            assert!(ticks < 200, "goal {goal}: at {pos} with {v}");
        }
        assert!(
            v <= a_frame_s / model.keep + 1e-5,
            "goal {goal}: a frame's thrust holds it still at {v}"
        );
        if goal > at {
            assert!(
                slowing.abs_diff(drifting) <= 2,
                "goal {goal}: {slowing} ticks of slowing, {drifting} of drift"
            );
        }
    }
    // The plan of the thrust braking, with no braking thrust: its last step, at a frame's thrust, and the drag alone.
    let hold = super::super::creep_speed(model.omni) * PLANNED_BRAKE;
    assert_eq!(
        model.approach(200.0),
        braking_approach(200.0, model.keep, 0.0, hold, model.top)
    );
    assert_eq!(
        approach_speed(50.0, 0.9, 0.1, 9.0),
        braking_approach(50.0, 0.9, 0.1, 0.1, 9.0)
    );
}

/// The Lancer's thrust and drag (`factions/colonists/units/lancer.md`): thrust 448 + 32 su/s² over a drag of 1.5 a
/// second (a share of 0.046875 a tick) tops out at exactly 320 su/s (10 su a tick), and 305 su/s after 64 ticks from
/// rest (10 × (1 − 0.953125⁶⁴)); thrusting sideways only, with the 32 su/s², it tops out at 32 ÷ 1.5, about 21.3 su/s.
#[test]
fn the_lancer_tops_out_at_320_su_a_second_forward_and_about_21_sideways() {
    let movement = ObjectKind::Lancer.def().unit.as_ref().expect("a unit").movement;
    let model = Drag::of(&movement, 1.0, false).expect("a DragMovement unit");
    assert!((model.top - 10.0).abs() < 1e-4, "{}", model.top);
    assert!((model.top * 32.0 - 320.0).abs() < 1e-2);
    let sideways = model.omni / (1.0 - model.keep);
    assert!((sideways * 32.0 - 32.0 / 1.5).abs() < 1e-2, "{}", sideways * 32.0);
    let speed = (0..64).fold(0.0_f32, |v, _| v * model.keep + model.forward + model.omni);
    assert!((speed * 32.0 - 305.0).abs() < 1.0, "{}", speed * 32.0);
}
