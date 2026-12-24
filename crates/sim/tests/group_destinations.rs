//! Group destinations by the magic box (`systems/controls/commands.md > Group Destinations (Magic Box)`;
//! `docs/movement.md > 6.4`): a group clicked far outside its box arrives in its own shape, centred on
//! the click; clicked inside, it converges and bunches up, and nobody fails; a mixed group strings out, fast units
//! first; an offset destination off the unit's ground or off the map is retargeted; a single unit goes to the click as
//! before; a unit walled out of its spot by its own group has arrived within 3 grid units of it and gives up beyond.
//! Every `TestSim` checks the invariants I1–I7 after each tick (`docs/movement.md > 8`), and the runs replay to the
//! same state.

use sc_sim::defs::{HEAVY_INFANTRY_DIAMETER, LIGHT_INFANTRY_DIAMETER};
use sc_sim::testing::{ScenarioBuilder, TestSim};
const OCCUPIED_ARRIVAL_GU: f32 = sc_sim::tuning::movement::BUILTIN.occupied_arrival_gu;
use sc_sim::{MoveStatus, ObjectId, ObjectKind, OrderKind, PlayerId, SimEvent, Target, Vec2, gu};

const P1: PlayerId = PlayerId(1);
const PK: ObjectKind = ObjectKind::Peacekeeper; // round, 4.5 su a tick on average (144 su/s), in strides
const GUARD: ObjectKind = ObjectKind::Guard; // round, the Peacekeeper's speed
const ROCKETMAN: ObjectKind = ObjectKind::Rocketman; // round, 4 su per tick on average (128 su/s)

/// 16 × 12 open tiles: 1024 × 768 su.
const OPEN: &str = "
    ................
    ................
    ................
    ................
    ................
    ................
    ................
    ................
    ................
    ................
    ................
    ................
";

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

fn move_to(p: Vec2) -> OrderKind {
    OrderKind::Move(Target::Point(p))
}

/// Units `1..=n`.
fn ids(n: usize) -> Vec<ObjectId> {
    (1..=n as u32).map(ObjectId).collect()
}

/// Player 1's `units` spawn in tick 1 and get one order, `kind`, in tick 2. The sim is at tick 2: the order has
/// started.
fn ordered(map: &str, units: &[(ObjectKind, Vec2)], kind: OrderKind) -> TestSim {
    let mut t = ScenarioBuilder::new(map).start();
    for &(unit, at) in units {
        t.spawn_unit_at(1, unit, P1, at);
    }
    t.order_at(2, P1, &ids(units.len()), kind, false);
    t.run(2);
    t
}

/// Unit `id`'s own destination for its current order (`Order::slot`).
fn slot(t: &TestSim, id: u32) -> Option<Vec2> {
    let orders = t.sim().object(ObjectId(id)).unwrap().orders.as_ref().unwrap();
    orders.current.as_ref().expect("an order").order.slot
}

/// Steps until no unit of `1..=n` is moving; the tick each one stopped moving. Panics, with the map, after
/// `max_tick`.
fn run_until_done(t: &mut TestSim, n: usize, max_tick: u32) -> Vec<u32> {
    let mut done = vec![0; n];
    loop {
        for (i, tick) in done.iter_mut().enumerate() {
            if *tick == 0 && t.status(i as u32 + 1) != MoveStatus::Moving {
                *tick = t.sim().tick();
            }
        }
        if done.iter().all(|&tick| tick > 0) {
            return done;
        }
        assert!(t.sim().tick() < max_tick, "still moving\n{}", t.ascii(None));
        t.step();
    }
}

fn assert_nobody_failed(t: &TestSim) {
    let failed: Vec<_> = t
        .events()
        .iter()
        .filter(|(_, e)| matches!(e, SimEvent::MoveFailed { .. }))
        .collect();
    assert!(failed.is_empty(), "{failed:?}\n{}", t.ascii(None));
}

/// A line ordered far outside its box arrives as the same line, centred on the click.
#[test]
fn a_line_ordered_far_away_arrives_as_the_same_line_centred_on_the_click() {
    // Five Peacekeepers 40 su apart: the box is x 100..260 on y 100, its centre (180, 100).
    let line: Vec<(ObjectKind, Vec2)> = (0..5).map(|i| (PK, v(100.0 + 40.0 * i as f32, 100.0))).collect();
    let click = v(700.0, 500.0);
    let mut t = ordered(OPEN, &line, move_to(click));
    let shift = click - v(180.0, 100.0);
    for (i, &(_, start)) in line.iter().enumerate() {
        assert_eq!(slot(&t, i as u32 + 1), Some(start + shift));
    }
    // 656 su at 4.5 su a tick, side by side: 146 ticks.
    run_until_done(&mut t, line.len(), 2 + 146 + 40);
    let ends: Vec<Vec2> = (1..=line.len() as u32).map(|id| t.pos(id)).collect();
    for (i, end) in ends.iter().enumerate() {
        assert_eq!(t.status(i as u32 + 1), MoveStatus::Arrived);
        assert_eq!(*end, line[i].1 + shift, "#{}", i + 1);
    }
    assert_eq!((ends[0] + ends[4]) / 2.0, click, "centred on the click");
    assert!(
        ends.windows(2).all(|pair| pair[1] - pair[0] == v(40.0, 0.0)),
        "{ends:?}"
    );
    assert_eq!(t.replay().run().state_hash(), t.sim().state_hash());
}

/// A click inside the box makes the group converge on it and bunch up; the crowd's arrival rules stop every unit
/// (`docs/movement.md > 6.5`, rule 1), and nobody fails.
#[test]
fn a_click_inside_the_box_makes_the_group_converge() {
    // Sixteen Peacekeepers 48 su apart in a square: the box is x 300..444, y 200..344.
    let square: Vec<(ObjectKind, Vec2)> = (0..16)
        .map(|i| (PK, v(300.0 + 48.0 * (i % 4) as f32, 200.0 + 48.0 * (i / 4) as f32)))
        .collect();
    let click = v(380.0, 260.0);
    let mut t = ordered(OPEN, &square, move_to(click));
    for id in 1..=16 {
        assert_eq!(slot(&t, id), None, "#{id} goes to the click itself");
    }
    run_until_done(&mut t, square.len(), 800);
    assert_nobody_failed(&t);
    for id in 1..=16 {
        assert_eq!(t.status(id), MoveStatus::Arrived, "#{id}\n{}", t.ascii(None));
    }
    // Bunched up: sixteen boxes of 24 su need a square of 96 su, so the farthest unit can't be much nearer than
    // 68 su; it started 116 su away. Everyone ends near the click, within `OCCUPIED_ARRIVAL_GU` of it.
    let farthest = |points: Vec<Vec2>| points.iter().map(|p| p.distance(click)).fold(0.0_f32, f32::max);
    let before = farthest(square.iter().map(|u| u.1).collect());
    let after = farthest((1..=16).map(|id| t.pos(id)).collect());
    assert!(
        before > 115.0 && after <= 96.0,
        "the farthest unit is {after} su from the click, {before} before"
    );
    assert_eq!(t.replay().run().state_hash(), t.sim().state_hash());
}

/// A group standing in a line has a box without area: a click on the line itself is inside it, and the line closes
/// up on the click.
#[test]
fn a_line_clicked_on_itself_closes_up() {
    let line: Vec<(ObjectKind, Vec2)> = (0..5).map(|i| (PK, v(100.0 + 40.0 * i as f32, 300.0))).collect();
    // On the middle unit, which is there already.
    let click = v(180.0, 300.0);
    let mut t = ScenarioBuilder::new(OPEN).start();
    for &(unit, at) in &line {
        t.spawn_unit_at(1, unit, P1, at);
    }
    // The two east of the click face their way, as a line that walked there would: facing east, as they spawn, they
    // walk their U-turn as a small loop (`TestSim::face`), and the near one goes round below, in the west one's place.
    t.run(1).face(4, std::f32::consts::PI).face(5, std::f32::consts::PI);
    t.order_at(2, P1, &ids(line.len()), move_to(click), false).run(1);
    assert!((1..=5).all(|id| slot(&t, id).is_none()));
    run_until_done(&mut t, line.len(), 200);
    assert_nobody_failed(&t);
    assert_eq!(t.pos(3), click);
    // Its neighbours close up to it, and the outer two stop at them, a step round them: each by the occupied
    // target rule, within `OCCUPIED_ARRIVAL_GU` of the click (`docs/movement.md > 6.5`, rule 1).
    for (id, &(_, start)) in (1..=5).zip(&line) {
        assert_eq!(t.status(id), MoveStatus::Arrived);
        let (before, after) = (start.distance(click), t.pos(id).distance(click));
        assert!(
            after <= before && after <= 96.0,
            "#{id} {after} su from the click\n{}",
            t.ascii(None)
        );
    }
    // Shoulder to shoulder with the middle unit: its neighbours touch it, their centres its width from the click, as
    // the units are round. Each slides round it (`docs/movement.md > 6.3`) and stops against it: the line has closed
    // up into a cluster on the click.
    for id in [2, 4] {
        let apart = t.pos(id).distance(click);
        assert!(
            (apart - LIGHT_INFANTRY_DIAMETER).abs() <= 1e-3,
            "#{id} at {}: shoulder to shoulder",
            t.pos(id)
        );
    }
}

/// Every unit goes at its own speed, so a mixed group strings out on the way and its fast units arrive first; then it
/// stands in its old shape again.
#[test]
fn a_mixed_group_strings_out_and_its_fast_units_arrive_first() {
    // Peacekeepers (72 su a stride of 16 ticks) and Rocketmen (64 su) by turns, in a column 60 su apart; 800 su east.
    let column: Vec<(ObjectKind, Vec2)> = (0..6)
        .map(|i| {
            (
                if i % 2 == 0 { PK } else { ROCKETMAN },
                v(100.0, 100.0 + 60.0 * i as f32),
            )
        })
        .collect();
    let mut t = ordered(OPEN, &column, move_to(v(900.0, 250.0)));
    let (fast, slow): (Vec<u32>, Vec<u32>) = (1..=6).partition(|id| id % 2 == 1);
    // After 150 ticks, 9 strides and 6 ticks of the stride's first part: the Peacekeepers 648 + 43.2 su, the Rocketmen
    // 576 + 38.4 su, a gap of 76.8 su.
    t.run_until(151);
    let x = |ids: &[u32]| ids.iter().map(|&id| t.pos(id).x).collect::<Vec<f32>>();
    let slowest_fast = x(&fast).into_iter().fold(f32::MAX, f32::min);
    let fastest_slow = x(&slow).into_iter().fold(f32::MIN, f32::max);
    assert!(
        slowest_fast - fastest_slow >= 70.0,
        "strung out by 76.8 su after 150 ticks\n{}",
        t.ascii(None)
    );
    // 800 su: the Peacekeepers in 11 strides, 792 su, and the stride's first step in tick 179; the Rocketmen in 12
    // strides, 768 su, and 32 su of the next in tick 205 at the latest.
    let done = run_until_done(&mut t, column.len(), 2 + 400 + 40);
    let last_fast = fast.iter().map(|&id| done[id as usize - 1]).max().unwrap();
    let first_slow = slow.iter().map(|&id| done[id as usize - 1]).min().unwrap();
    assert!(last_fast < first_slow, "arrival ticks {done:?}");
    for (i, &(_, start)) in column.iter().enumerate() {
        assert_eq!(t.status(i as u32 + 1), MoveStatus::Arrived);
        // The box bounds the silhouettes, y 88 (the first one's top) to 412: its centre is (100, 250), the click's.
        assert_eq!(t.pos(i as u32 + 1), start + v(800.0, 0.0));
    }
}

/// An offset destination on a cliff moves to the nearest point the unit can stand on, and one beyond the map's edge is
/// clamped inside the map. The units arrive there.
#[test]
fn an_offset_destination_on_a_cliff_or_off_the_map_is_retargeted() {
    // A cliff on tiles (14, 4..=5): x 896..960, y 256..384.
    let map = "
        ................
        ................
        ................
        ................
        ..............c.
        ..............c.
        ................
        ................
    ";
    // The box is x 100..300 on y 300, its centre (200, 300); the click moves the line by (750, 0).
    let line = [(PK, v(100.0, 300.0)), (PK, v(200.0, 300.0)), (PK, v(300.0, 300.0))];
    let mut t = ordered(map, &line, move_to(v(950.0, 300.0)));
    // (850, 300) is open; (950, 300) is on the cliff, 10 su from its east edge; (1050, 300) is off the map: each
    // moves to where the round Peacekeeper stands a radius off the cliff and inside the map's edge.
    let radius = LIGHT_INFANTRY_DIAMETER / 2.0;
    let slots = [v(850.0, 300.0), v(960.0 + radius, 300.0), v(1024.0 - radius, 300.0)];
    for (i, &expected) in slots.iter().enumerate() {
        assert_eq!(slot(&t, i as u32 + 1), Some(expected));
    }
    run_until_done(&mut t, line.len(), 800);
    for (i, &expected) in slots.iter().enumerate() {
        assert_eq!(
            (t.status(i as u32 + 1), t.pos(i as u32 + 1)),
            (MoveStatus::Arrived, expected)
        );
    }
}

/// Lining up units horizontally and right-clicking between two of them makes the group converge; right-clicking a few
/// tiles above the line moves the line there, keeping its shape. The box bounds the units' silhouettes, so the line's
/// box is as high as its units.
#[test]
fn a_line_clicked_between_two_units_converges_and_clicked_above_keeps_its_shape() {
    // Five Peacekeepers 40 su apart on y 300: the box is x 88..272, y 288..312, its centre (180, 300).
    let line: Vec<(ObjectKind, Vec2)> = (0..5).map(|i| (PK, v(100.0 + 40.0 * i as f32, 300.0))).collect();
    // Between the second and the third unit, a little below their centres.
    let between = v(160.0, 305.0);
    let mut t = ordered(OPEN, &line, move_to(between));
    assert!((1..=5).all(|id| slot(&t, id).is_none()), "everyone goes to the click");
    run_until_done(&mut t, line.len(), 200);
    assert_nobody_failed(&t);
    for (id, &(_, start)) in (1..=5).zip(&line) {
        assert_eq!(t.status(id), MoveStatus::Arrived);
        // Within a tile of the click. No unit ends farther from it than it began, except the third, which began 21
        // su from it and ends 51 su away: the second took the click, and the third went round it by its contact step, a
        // whole width (`docs/movement.md > 6.3`). The group still converges.
        let (before, after) = (start.distance(between), t.pos(id).distance(between));
        assert!(
            after <= before.max(64.0) && after <= 64.0,
            "#{id} {after} su from the click"
        );
    }
    let width = |t: &TestSim| t.pos(5).x - t.pos(1).x;
    assert!(width(&t) < 110.0, "the line closed up from 160 su to {}", width(&t));

    // Three tiles above the line: outside the box, so the line moves by one vector.
    let above = v(180.0, 108.0);
    let mut t = ordered(OPEN, &line, move_to(above));
    for (id, &(_, start)) in (1..=5).zip(&line) {
        assert_eq!(slot(&t, id), Some(start + v(0.0, -192.0)));
    }
    run_until_done(&mut t, line.len(), 100);
    for (id, &(_, start)) in (1..=5).zip(&line) {
        assert_eq!(
            (t.status(id), t.pos(id)),
            (MoveStatus::Arrived, start + v(0.0, -192.0)),
            "#{id}"
        );
    }
}

/// Move a line of units so that one unit's offset spot falls in water: that unit stops at the nearest shore; the others
/// take their offset spots.
#[test]
fn a_unit_whose_offset_spot_is_in_water_stops_at_the_nearest_shore() {
    // A pond on tiles (10..=12, 3..=5): x 640..832, y 192..384.
    let map = "
        ................
        ................
        ................
        ..........~~~...
        ..........~~~...
        ..........~~~...
        ................
        ................
    ";
    // The box's centre is (200, 300); the click moves the line by (500, 0).
    let line = [(PK, v(90.0, 300.0)), (PK, v(200.0, 300.0)), (PK, v(310.0, 300.0))];
    let mut t = ordered(map, &line, move_to(v(700.0, 300.0)));
    // (700, 300) is in the pond, 60 su from its west shore and 84 from its south shore: the unit stands against
    // the west shore, a radius off it. (590, 300) is open ground, more than a width from that; (810, 300) is in the
    // pond, 22 su from its east shore.
    let radius = LIGHT_INFANTRY_DIAMETER / 2.0;
    let slots = [v(590.0, 300.0), v(640.0 - radius, 300.0), v(832.0 + radius, 300.0)];
    for (i, &expected) in slots.iter().enumerate() {
        assert_eq!(slot(&t, i as u32 + 1), Some(expected));
    }
    run_until_done(&mut t, line.len(), 400);
    assert_nobody_failed(&t);
    for (i, &expected) in slots.iter().enumerate() {
        assert_eq!(
            (t.status(i as u32 + 1), t.pos(i as u32 + 1)),
            (MoveStatus::Arrived, expected)
        );
    }
}

/// A single unit goes to the click itself, exactly as before the magic box, for Move, AttackMove and Patrol alike;
/// ordered together, units get their own destinations for each of them.
#[test]
fn a_single_unit_goes_to_the_click_as_before() {
    let click = v(500.0, 100.0);
    let mut t = ordered(OPEN, &[(PK, v(100.0, 100.0))], move_to(click));
    assert_eq!(slot(&t, 1), None);
    // 400 su in strides of 72 su, 16 ticks (`systems/units.md > StrideMovement`): 5 strides in ticks 2 to 81, then
    // 36 su in 8 ticks and the last 4 su in tick 90 (as `unit_moves.rs` has it).
    let done = run_until_done(&mut t, 1, 400);
    assert_eq!((done[0], t.pos(1), t.status(1)), (90, click, MoveStatus::Arrived));
    // AttackMove and Patrol have no behaviour yet, so the orders are looked at in the queue, behind a move.
    let queued = |units: &[(ObjectKind, Vec2)]| {
        let mut t = ScenarioBuilder::new(OPEN).start();
        for &(unit, at) in units {
            t.spawn_unit_at(1, unit, P1, at);
        }
        let all = ids(units.len());
        t.order_at(2, P1, &all, move_to(v(900.0, 700.0)), false)
            .order_at(2, P1, &all, OrderKind::AttackMove(v(500.0, 400.0)), true)
            .order_at(2, P1, &all, OrderKind::Patrol(v(300.0, 600.0)), true);
        t.run(2);
        (1..=units.len() as u32)
            .map(|id| {
                let orders = t.sim().object(ObjectId(id)).unwrap().orders.as_ref().unwrap();
                orders.queue.iter().map(|order| order.slot).collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(queued(&[(PK, v(100.0, 100.0))]), [[None, None]]);
    // Two units: the box's centre is (120, 100).
    assert_eq!(
        queued(&[(PK, v(100.0, 100.0)), (PK, v(140.0, 100.0))]),
        [
            [Some(v(480.0, 400.0)), Some(v(280.0, 600.0))],
            [Some(v(520.0, 400.0)), Some(v(320.0, 600.0))]
        ]
    );
}

/// A unit walled out of its magic-box spot by its own group, whose units arrived before it and don't make way for it,
/// counts as arrived within `OCCUPIED_ARRIVAL_GU` (3 grid units) of its spot, and gives up beyond it. Seven Guards in a
/// column along a dead-end corridor a tile wide, too narrow for two abreast, clicked beyond its end: every offset spot
/// lies in the water and becomes the corridor's end, so the whole group crowds one spot. The Guards stack up behind
/// the first to get there, each against the one before; round and narrower than the corridor, they nest against its
/// sides in turn, nearer than they are wide. Measured: the fifth and the sixth stop 149 and 190 su short of the spot
/// (2.33 and 2.97 grid units) and have arrived, the seventh 225 su short (3.5) re-routes and gives up.
#[test]
fn a_unit_walled_out_of_its_spot_by_its_own_group_arrives_within_three_grid_units() {
    // The corridor: y 64..128, from the map's west edge to x 768, water beyond.
    let map = "
        ~~~~~~~~~~~~~~~~
        ............~~~~
        ~~~~~~~~~~~~~~~~
    ";
    let column: Vec<(ObjectKind, Vec2)> = (0..7).map(|i| (GUARD, v(100.0 + 45.0 * i as f32, 96.0))).collect();
    let mut t = ordered(map, &column, move_to(v(900.0, 96.0)));
    let end = v(768.0 - HEAVY_INFANTRY_DIAMETER / 2.0, 96.0);
    for id in 1..=7 {
        assert_eq!(slot(&t, id), Some(end), "#{id}");
    }
    run_until_done(&mut t, column.len(), 800);
    let short_of_it: Vec<f32> = (1..=7).map(|id| t.pos(id).distance(end)).collect();
    for (id, &short) in (1..=7).zip(&short_of_it) {
        let expected = if short <= gu(OCCUPIED_ARRIVAL_GU) {
            MoveStatus::Arrived
        } else {
            MoveStatus::Failed
        };
        assert_eq!(t.status(id), expected, "#{id}, {short} su short\n{}", t.ascii(None));
    }
    // Two walled out more than 2 grid units short and arrived all the same; and one beyond 3.
    let arrived_beyond_two = (1..=7)
        .zip(&short_of_it)
        .filter(|&(id, &short)| short > gu(2.0) && t.status(id) == MoveStatus::Arrived);
    assert_eq!(arrived_beyond_two.count(), 2, "{short_of_it:?}");
    let failed = (1..=7).filter(|&id| t.status(id) == MoveStatus::Failed);
    assert_eq!(failed.count(), 1, "{short_of_it:?}");
    assert_eq!(t.replay().run().state_hash(), t.sim().state_hash());
}
