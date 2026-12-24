//! The infantry's and the Drone's speeds in a game (`systems/units.md > Infantry relationships > Base range and speed
//! tiers`, `factions/colonists/units/drone.md > UnitBaseAttributes[HoverVehicle]`). A StrideMovement unit covers 16
//! ticks × MaxSpeed in each stride cycle of 16 ticks (`systems/units.md > StrideMovement`), so after whole cycles its
//! distance is exact whatever the steps inside a cycle. Each walk starts with the unit facing its way, so no turn costs
//! a tick.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{ObjectId, ObjectKind, Vec2};

use crate::unit_moves::{OPEN, P1, move_to, mover, pos, run_to_arrival, v};

/// A walk's length: 9 grid units of 64 su.
const NINE_GRID_UNITS: f32 = 9.0 * 64.0;
/// A stride cycle's ticks.
const CYCLE: u32 = 16;

/// Spawns each of `kinds` in its own lane, facing east, ordered to the point `NINE_GRID_UNITS` east of its start, and
/// returns the sim, run to the tick the units are moving (the order is given in tick 2).
fn lanes(kinds: &[ObjectKind]) -> TestSim {
    let mut t = ScenarioBuilder::new(OPEN).start();
    for (i, kind) in kinds.iter().enumerate() {
        let y = 100.0 + 100.0 * i as f32;
        t.spawn_unit_at(1, *kind, P1, v(100.0, y)).order_at(
            2,
            P1,
            &[ObjectId(i as u32 + 1)],
            move_to(v(100.0 + NINE_GRID_UNITS, y)),
            false,
        );
    }
    t.run(1);
    for i in 0..kinds.len() {
        t.face(i as u32 + 1, 0.0);
    }
    t
}

/// The ticks a unit spends walking: spawned in tick 1, ordered in tick 2, it moves in ticks 2, 3, ….
fn ticks_walking(arrived_in: u32) -> u32 {
    arrived_in - 1
}

/// Whole stride cycles of `max_speed` (su a tick) that cover [`NINE_GRID_UNITS`]: 576 / (16 × `max_speed`). The unit
/// covers 16 × `max_speed` in each cycle, so it has not arrived after one cycle fewer and has by the last.
fn cycles_to_walk(max_speed: f32) -> u32 {
    let cycles = NINE_GRID_UNITS / (CYCLE as f32 * max_speed);
    assert_eq!(
        cycles,
        cycles.round(),
        "9 grid units are whole cycles of {max_speed} su a tick"
    );
    cycles as u32
}

/// Peacekeeper 144 su/s (4.5 su a tick), Grenadier 192 su/s (6) and Gunner 128 su/s (4): `cycles_to_walk` gives 8, 6
/// and 9 cycles, 128, 96 and 144 ticks, 4 s, 3 s and 4.5 s at 32 ticks a second.
#[test]
fn nine_grid_units_take_four_seconds_for_a_peacekeeper_three_for_a_grenadier_and_four_and_a_half_for_a_gunner() {
    for (kind, max_speed) in [
        (ObjectKind::Peacekeeper, 4.5),
        (ObjectKind::Grenadier, 6.0),
        (ObjectKind::Gunner, 4.0),
    ] {
        let mut t = lanes(&[kind]);
        let ticks = ticks_walking(run_to_arrival(&mut t, 1, 400));
        let cycles = cycles_to_walk(max_speed);
        assert!(
            CYCLE * (cycles - 1) < ticks && ticks <= CYCLE * cycles,
            "{kind:?} walked 9 grid units in {ticks} ticks, between {} and {}",
            CYCLE * (cycles - 1),
            CYCLE * cycles
        );
        assert_eq!(kind.def().unit.as_ref().unwrap().movement.max_speed(), max_speed);
    }
}

/// The Psion's 192 su/s is the Grenadier's: they walk the same ground and arrive together. The Legionnaire's 176 su/s
/// is less: after the Grenadier's 6 cycles of 16 ticks it has covered 16 × 6 × 5.5 = 528 su of the 576.
#[test]
fn a_psion_keeps_pace_with_a_grenadier_and_pulls_ahead_of_a_legionnaire() {
    let mut t = lanes(&[ObjectKind::Psion, ObjectKind::Grenadier, ObjectKind::RifleLegionnaire]);
    let cycles = cycles_to_walk(6.0);
    t.run_until(1 + CYCLE * cycles);
    let travelled = |t: &TestSim, id: u32| pos(t, id).x - 100.0;
    assert_eq!(
        (mover(&t, 1).status, mover(&t, 2).status),
        (sc_sim::MoveStatus::Arrived, sc_sim::MoveStatus::Arrived),
        "the Psion and the Grenadier arrive together"
    );
    let legionnaire = 16.0 * cycles as f32 * 5.5;
    assert!(
        (travelled(&t, 3) - legionnaire).abs() < 0.1,
        "the Legionnaire has covered {} su, {legionnaire} expected",
        travelled(&t, 3)
    );
    assert!(travelled(&t, 1) > travelled(&t, 3) + 40.0);
}

/// The Field Engineer, the Drone Operator and the Peacekeeper all move at 144 su/s with the same stride: ordered to
/// the same distance together they arrive in the same tick.
#[test]
fn a_field_engineer_a_drone_operator_and_a_peacekeeper_arrive_together() {
    let mut t = lanes(&[
        ObjectKind::FieldEngineer,
        ObjectKind::DroneOperator,
        ObjectKind::Peacekeeper,
    ]);
    let mut arrived = [None; 3];
    for _ in 0..400 {
        t.step();
        for (i, slot) in arrived.iter_mut().enumerate() {
            if slot.is_none() && mover(&t, i as u32 + 1).status == sc_sim::MoveStatus::Arrived {
                *slot = Some(t.sim().tick());
            }
        }
        if arrived.iter().all(Option::is_some) {
            break;
        }
    }
    assert!(arrived.iter().all(Option::is_some), "all three arrive: {arrived:?}");
    assert!(arrived[0] == arrived[1] && arrived[1] == arrived[2], "{arrived:?}");
}

/// The Drone thrusts along its facing with all its thrust: each tick `v ← v × keep + a`, so after `n` ticks of
/// moving its speed is `top × (1 − keep^n)`, with `keep` the drag a tick keeps, (1 − 0.15)^(1/2) at 32 ticks a second
/// (`movement::drag`). After 14 ticks, 7 frames at 16 fps, that is `top × (1 − 0.85^7)`, about 68% of its top speed;
/// after 60 ticks `top × (1 − 0.85^30)`, within a hundredth of its top speed. Its top speed is the Agent's.
#[test]
fn a_drone_reaches_its_top_speed_the_agents_in_the_drags_time() {
    let top = ObjectKind::Agent.def().unit.as_ref().unwrap().movement.max_speed();
    let drone_top = ObjectKind::Drone.def().unit.as_ref().unwrap().movement.max_speed();
    assert!(
        (drone_top - top).abs() < 1e-5,
        "the Drone's top speed {drone_top} is the Agent's {top}"
    );

    let mut t = ScenarioBuilder::new(OPEN).start();
    t.spawn_unit_at(1, ObjectKind::Drone, P1, v(100.0, 100.0)).order_at(
        2,
        P1,
        &[ObjectId(1)],
        move_to(v(1000.0, 100.0)),
        false,
    );
    t.run(1);
    t.face(1, 0.0);
    // The order is acted on in tick 2: the unit has moved once after it.
    t.run(14);
    let speed = |t: &TestSim| -> f32 { mover(t, 1).velocity.length() };
    let expected_14 = top * (1.0 - sc_sim::math::pow(0.85, 7.0));
    assert!(
        (speed(&t) - expected_14).abs() < 0.01 * top,
        "{} su a tick after 14 ticks, {expected_14} expected",
        speed(&t)
    );
    t.run(46);
    let expected_60 = top * (1.0 - sc_sim::math::pow(0.85, 30.0));
    assert!(
        (speed(&t) - expected_60).abs() < 0.01 * top,
        "{} su a tick after 60 ticks, {expected_60} expected",
        speed(&t)
    );
    let _: Vec2 = pos(&t, 1);
}
