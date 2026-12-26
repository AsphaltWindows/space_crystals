//! The SpeedTurnRadiusMovement numbers alone: the tread law, the signed speed, braking to a corner's speed, and the
//! speed the corner choice takes each turn at; and in a game, a tracked vehicle that backs slower than it drives,
//! which no type of the design is (`defs::test_defs`). The scenario tests in `crates/sim/tests/tracked/` cover a Hand
//! of Heaven in a game.

use super::*;
use crate::defs::ObjectKind;
use crate::math::PI;
const CORNER_SPEEDS: u32 = crate::tuning::movement::BUILTIN.corner_speeds;

/// The Hand of Heaven's movement numbers (`factions/cults/units/hand_of_heaven.md`).
fn hand_of_heaven(reverses: bool) -> Tracked {
    let movement = ObjectKind::HandOfHeaven.def().unit.as_ref().expect("a unit").movement;
    let mover = Mover {
        reverses,
        ..Mover::default()
    };
    Tracked::of(&movement, &mover).expect("a SpeedTurnRadiusMovement unit")
}

/// The tightest radius at the speed `v`, space units: the speed over the law's rate.
fn radius(model: &Tracked, v: f32) -> f32 {
    v / model.rate(v)
}

#[test]
fn these_are_the_hand_of_heaven_s_numbers() {
    let model = hand_of_heaven(false);
    assert!((model.spin - 15.0 / 7.0 / 32.0).abs() < 1e-6, "SpinRate {}", model.spin);
    assert_eq!(
        model,
        Tracked {
            spin: model.spin,
            max: 6.0,
            reverses: false,
            top: 6.0,
            accel: 0.1875,
            start: 0.1875,
            decel: 0.375
        }
    );
    // Backing up: ReverseMaxSpeed 6, the same Acceleration and Deceleration, the same law.
    let back = hand_of_heaven(true);
    assert_eq!((back.top, back.accel, back.decel, back.max), (6.0, 0.1875, 0.375, 6.0));
    let walker = MovementAttrs::TurnRate {
        turn_rate: 1.0,
        acceleration: None,
        deceleration: None,
        max_speed: 4.0,
    };
    assert_eq!(Tracked::of(&walker, &Mover::default()), None);
}

/// The law at the Hand of Heaven's numbers: SpinRate 15/7 radians a second (about 0.067 a tick), falling in a straight
/// line to none at MaxSpeed. Backing up, the same with the speed's size.
#[test]
fn the_tread_law_turns_it_less_the_faster_it_goes() {
    let model = hand_of_heaven(false);
    let degrees = |v: f32| model.rate(v) * 180.0 / PI;
    assert!((degrees(0.0) - 3.837).abs() < 0.05);
    assert!((degrees(3.0) - 1.918).abs() < 0.05 && (radius(&model, 3.0) - 89.6).abs() < 1e-2);
    assert!((degrees(4.8) - 0.767).abs() < 0.05 && (radius(&model, 4.8) - 358.4).abs() < 0.05);
    assert!((degrees(5.4) - 0.384).abs() < 0.05 && (radius(&model, 5.4) - 806.4).abs() < 0.2);
    assert_eq!(model.rate(6.0), 0.0);
    assert_eq!(model.rate(-3.0), model.rate(3.0));
    // 90° at SpinRate: in its 24th tick; 180° in place from rest in its 47th, about 1.47 s.
    assert_eq!((PI / 2.0 / model.rate(0.0)).ceil(), 24.0);
    assert_eq!((PI / model.rate(0.0)).ceil(), 47.0);
}

/// `systems/units.md > SpeedTurnRadiusMovement`, the law's example, the Artillery Rig: stopped it turns about 95° a
/// second, a full circle in about 3.8 s; at 80 su a second about 48°, its tightest radius then about 96 su; at its
/// MaxSpeed none.
#[test]
fn the_artillery_rig_turns_by_the_law_s_example() {
    let movement = ObjectKind::ArtilleryRig.def().unit.as_ref().expect("a unit").movement;
    let model = Tracked::of(&movement, &Mover::default()).expect("a SpeedTurnRadiusMovement unit");
    let per_second = |v: f32| model.rate(v) * 32.0 * 180.0 / PI;
    assert!((per_second(0.0) - 95.0).abs() < 0.5, "{}", per_second(0.0));
    let circle = 2.0 * PI / model.rate(0.0) / 32.0;
    assert!((circle - 3.8).abs() < 0.05, "a full circle in {circle} s");
    let half = model.max / 2.0;
    assert!((per_second(half) - 48.0).abs() < 0.5, "{}", per_second(half));
    assert!((radius(&model, half) - 96.0).abs() < 0.5, "{}", radius(&model, half));
    assert_eq!(model.rate(model.max), 0.0);
}

/// `factions/gdo/units/prospector.md`: stopped the Prospector spins about 135° a second, about 68° at half speed, and
/// none at full speed.
#[test]
fn the_prospector_turns_by_the_law() {
    let movement = ObjectKind::Prospector.def().unit.as_ref().expect("a unit").movement;
    let model = Tracked::of(&movement, &Mover::default()).expect("a SpeedTurnRadiusMovement unit");
    let per_second = |v: f32| model.rate(v) * 32.0 * 180.0 / PI;
    assert!((per_second(0.0) - 135.0).abs() < 0.5, "{}", per_second(0.0));
    assert!(
        (per_second(model.max / 2.0) - 68.0).abs() < 0.5,
        "{}",
        per_second(model.max / 2.0)
    );
    assert_eq!(model.rate(model.max), 0.0);
}

/// The speed carries from tick to tick: up by Acceleration, down by Deceleration, backing up no faster than
/// ReverseMaxSpeed, and braking to rest before it sets off the other way.
#[test]
fn it_speeds_up_by_acceleration_and_brakes_by_deceleration() {
    let model = hand_of_heaven(false);
    assert_eq!(model.next_speed(0.0, 9.0), 0.1875);
    assert_eq!(model.next_speed(5.9, 9.0), 6.0);
    assert_eq!(model.next_speed(6.0, 3.0), 5.625);
    assert_eq!(model.next_speed(-0.75, 2.5), -0.375, "it brakes to rest first");
    let back = hand_of_heaven(true);
    assert_eq!(back.next_speed(-5.9, 9.0), -6.0);
    assert_eq!(back.next_speed(1.5, 9.0), 1.125, "moving forward, it brakes first");
}

/// Braking to a corner's speed: from the speed it allows now, Deceleration each tick brings the unit to the corner's
/// speed within the room it has, and never sooner than it must.
#[test]
fn it_brakes_in_time_for_a_corner() {
    let model = hand_of_heaven(false);
    for (room, corner) in [
        (0.0, 1.25),
        (3.0, 1.25),
        (10.0, 1.25),
        (12.0, 1.25),
        (30.0, 0.0),
        (7.0, 0.0),
        (100.0, 1.5),
    ] {
        let first = model.brake_to(room, corner);
        // Braking every tick from it: the moves until it is at the corner's speed.
        let (mut speed, mut way) = (first, 0.0);
        while speed > corner {
            way += speed;
            speed = (speed - model.decel).max(corner);
        }
        assert!(
            way <= room + 1e-4,
            "{first} su a tick takes {way} su to slow to {corner}, more than {room}"
        );
        // One more Deceleration than that, and it wouldn't be in time.
        let faster = (first + model.decel).min(model.top);
        if faster > first {
            let (mut speed, mut way) = (faster, 0.0);
            while speed > corner {
                way += speed;
                speed = (speed - model.decel).max(corner);
            }
            assert!(
                way > room,
                "{faster} su a tick would also slow to {corner} within {room}"
            );
        }
    }
    assert_eq!(model.brake_to(0.0, 1.25), 1.25);
    assert_eq!(model.brake_to(1000.0, 0.0), 6.0);
}

/// The speed the corner choice takes a turn at, where its arc fits (module docs): the one that makes the turn
/// soonest. From full speed, the sharper the turn the slower; a gentle curve within a tenth of MaxSpeed; a right
/// angle at a little over half of it and a turn about below half: from its top speed of 6 su a tick its Deceleration
/// takes 16 ticks and its Acceleration 32 back, so a turn keeps much of its speed. From rest it spins.
#[test]
fn the_corner_choice_slows_the_more_the_sharper_the_turn() {
    let model = hand_of_heaven(false);
    let at =
        |from: f32, degrees: f32| model.top * model.soonest(from, degrees * PI / 180.0) as f32 / CORNER_SPEEDS as f32;
    let from_full: Vec<f32> = [5.0, 15.0, 30.0, 45.0, 90.0, 135.0, 180.0]
        .iter()
        .map(|&d| at(model.max, d))
        .collect();
    println!("from full speed, 5° to 180°: {from_full:?}");
    assert!(from_full.windows(2).all(|pair| pair[0] >= pair[1]), "{from_full:?}");
    assert!(
        from_full[1] >= 0.9 * model.max,
        "a gentle curve within 10% of MaxSpeed: {from_full:?}"
    );
    assert!(
        (0.5 * model.max..=0.65 * model.max).contains(&from_full[4]),
        "a right angle at a little over half its top speed: {from_full:?}"
    );
    assert!(
        from_full[6] <= 0.5 * model.max,
        "a turn about below half its top speed: {from_full:?}"
    );
    for degrees in [10.0, 90.0, 180.0] {
        assert_eq!(at(0.0, degrees), 0.0, "from rest it spins first, {degrees}°");
    }
    // Backing up, the same law at its reverse speed: its ReverseMaxSpeed its MaxSpeed, as forward.
    let back = hand_of_heaven(true);
    let backing = back.top * back.soonest(1.25, PI / 2.0) as f32 / CORNER_SPEEDS as f32;
    assert!(backing > 0.0 && backing <= back.top, "{backing}");
    assert_eq!(backing, at(1.25, 90.0), "as forward");
}

/// Backing up from rest onto a leg square to the way it backs, a tracked vehicle 80 × 56 su whose ReverseMaxSpeed, 28
/// su a second, is well below its MaxSpeed, 160 (Placeholder (not in the design: every tracked vehicle of the design
/// backs as fast as it drives, and from rest spins first); the Demolisher's kind given these numbers) backs as it
/// turns, as its corner choice has it, rather than spinning first: on the arc of that choice's speed, planned from
/// where it stands, which it gathers speed on (`movement::turns`, `Tracked::arc`). Every move against its facing, the
/// one turn planned, no rejoin and no new path: unplanned, its turn would take it some 13 su off its leg.
#[test]
fn backing_slower_than_it_drives_from_rest_square_to_its_way_it_drives_the_planned_arc_of_its_turn() {
    use crate::defs::MovementModel;
    use crate::ids::{ObjectId, PlayerId};
    use crate::orders::OrderKind;
    use crate::units::{per_sec, per_sec2};
    let mut def = ObjectKind::Demolisher.def().clone();
    def.footprint = crate::defs::Footprint::Silhouette { w: 80.0, h: 56.0 };
    let unit = def.unit.as_mut().expect("a unit");
    let MovementAttrs::SpeedTurnRadius { spin_factor, .. } = unit.movement else {
        panic!("SpeedTurnRadiusMovement")
    };
    unit.movement = MovementAttrs::SpeedTurnRadius {
        track_width: 44.0,
        length: 80.0,
        spin_factor,
        acceleration: Some(per_sec2(76.8)),
        deceleration: Some(per_sec2(256.0)),
        max_speed: per_sec(160.0),
        reverse_max_speed: per_sec(28.0),
    };
    let _def = crate::defs::test_defs::TestDef::set(def);
    let start = crate::TilePos::new(10, 10).center();
    let mut t = crate::testing::ScenarioBuilder::new(&vec![".".repeat(20); 20].join("\n"))
        .spawn(
            ObjectKind::Demolisher,
            Some(PlayerId(1)),
            crate::scenario::SpawnAt::Point(start),
        )
        .start();
    t.without_auto_targeting();
    let goal = start + Vec2::new(0.0, -400.0);
    t.order_at(1, PlayerId(1), &[ObjectId(1)], OrderKind::Reverse(goal), false);
    let at = (crate::movement::MOVEMENT_MODELS.iter())
        .position(|&m| m == MovementModel::SpeedTurnRadius)
        .expect("a model");
    let (mut turns, mut rejoins, mut repaths) = (0, 0, 0);
    loop {
        assert!(t.sim().tick() < 2000, "it arrives by tick 2000");
        let (from, facing) = (t.pos(1), t.sim().object(ObjectId(1)).expect("the unit").facing);
        t.step();
        let moved = t.pos(1) - from;
        assert!(
            moved.dot(crate::math::facing_vector(facing)) <= 1e-4,
            "tick {}: backwards",
            t.sim().tick()
        );
        let moves = t.sim().move_counters();
        let (planned, deviations) = (moves.turn_waypoints, moves.deviations);
        turns += planned.begun[at] + planned.later[at] + planned.first[at] + planned.cut[at] + planned.creep[at];
        rejoins += deviations.rejoins[at];
        repaths += deviations.repaths_far[at] + deviations.repaths_line_cut[at];
        if !matches!(t.status(1), crate::mover::MoveStatus::Moving) {
            break;
        }
    }
    assert_eq!(t.status(1), crate::mover::MoveStatus::Arrived);
    assert!(t.pos(1).distance(goal) < 1.0, "on the point: {}", t.pos(1));
    assert_eq!(
        (turns, rejoins, repaths),
        (1, 0, 0),
        "turns planned, rejoins, new paths"
    );
}
