//! The give-up schedule: stuck after 1.5 s, three re-route attempts after waits of 0.5 s,
//! 1 s and 2 s, then give up; a unit blocked for less than that carries on.

use super::*;

/// Box a unit in completely: it stops trying and its order completes after about 7 s. Eight enemy units stand around
/// it. It is stuck 1.5 s after the order, looks for another route after waits of 0.5, 1 and 2 s, and gives up 1.5 s
/// after the third attempt: 208 ticks, 6.5 s.
#[test]
fn a_boxed_in_unit_gives_up_after_about_seven_seconds() {
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.without_auto_targeting();
    let at = v(500.0, 300.0);
    t.spawn_unit_at(1, PK, P1, at);
    for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
        t.spawn_unit_at(1, PK, P2, at + v(24.0 * dx as f32, 24.0 * dy as f32));
    }
    t.order_at(2, P1, &[ObjectId(1)], move_to(v(900.0, 300.0)), false)
        .run(2);
    let mut repaths = Vec::new();
    while t.status(1) == MoveStatus::Moving {
        assert!(t.sim().tick() < 400, "{}", t.ascii(None));
        let left = t.mover(1).repaths_left;
        t.step();
        if t.mover(1).repaths_left < left {
            repaths.push(t.sim().tick() - 2);
        }
    }
    let waits = REPATH_WAITS;
    let first = STUCK_TICKS + waits[0];
    assert_eq!(repaths, [first, first + waits[1], first + waits[1] + waits[2]]);
    assert_eq!(repaths, [64, 96, 160]);
    let gave_up = t.sim().tick() - 2;
    assert_eq!(gave_up, GIVE_UP_TICKS, "208 ticks: 6.5 s");
    assert_eq!((t.status(1), t.pos(1)), (MoveStatus::Failed, at));
    assert!(
        t.events()
            .contains(&(t.sim().tick(), SimEvent::MoveFailed { unit: ObjectId(1) }))
    );
    t.step();
    assert!(is_idle(&t, 1), "its order completed");
}

/// Block a unit briefly (under 1.5 s): it continues without re-routing. An enemy unit plugs a corridor and is taken
/// away 0.625 s after the walker ran into it.
#[test]
fn a_unit_blocked_for_less_than_the_stuck_time_carries_on_without_re_routing() {
    let mut t = ScenarioBuilder::new(CORRIDOR).start();
    t.without_auto_targeting();
    let goal = v(900.0, 96.0);
    t.spawn_unit_at(1, PK, P1, v(100.0, 96.0))
        .spawn_unit_at(1, GUARD, P2, v(500.0, 96.0))
        .order_at(2, P1, &[ObjectId(1)], move_to(goal), false)
        .run(3);
    // 370 su to the Guard, whose box begins at x 482: the walker finds no way forward from about tick 84 on.
    while t.mover(1).blocked_ticks == 0 {
        assert!(t.sim().tick() < 220);
        t.step();
    }
    let blocked = t.sim().tick();
    assert!(t.pos(1).x > 460.0, "against the Guard: {}", t.pos(1));
    let wait = STUCK_TICKS - 8;
    t.debug_at(blocked + wait, DebugCommand::Remove { id: ObjectId(2) });
    // 430 su more: 5 strides of 72 su, 80 ticks, then 28.8, 7.2 and 28.8 su in 12 ticks and the last 5.2 su in 3: 95
    // ticks.
    let done = run_until_done(&mut t, &[ObjectId(1)], blocked + wait + 95 + 8);
    assert_eq!((t.pos(1), t.status(1)), (goal, MoveStatus::Arrived));
    assert_eq!(t.mover(1).repaths_left, MAX_REPATHS, "it never re-routed");
    assert!(done >= blocked + wait + 79, "it waited: tick {done}");
    assert_eq!(failures(&t), 0);
}
