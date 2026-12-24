//! `systems/controls/command_behaviors.md > Patrolling`: cycling between the two ends and engaging on the way, the
//! origin of a queued Patrol and failed legs.

use sc_sim::orders::Behaviour;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{MoveStatus, ObjectId, ObjectKind, OrderKind, PlayerId, SimEvent, Target, Tick, Vec2};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const PK: ObjectKind = ObjectKind::Peacekeeper; // round, 4.5 su a tick, Range 3, Sight 7
const GUARD: ObjectKind = ObjectKind::Guard; // round, 4.5 su a tick, Range 4, Sight 7

/// 32 × 24 open tiles: 2048 × 1536 su.
fn open() -> String {
    "................................\n".repeat(24)
}

/// A corridor one tile (64 su) wide and 26 long, y from 64 to 128.
const CORRIDOR: &str = "
    ~~~~~~~~~~~~~~~~~~~~~~~~~~
    ..........................
    ~~~~~~~~~~~~~~~~~~~~~~~~~~
";

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn ids(range: std::ops::RangeInclusive<u32>) -> Vec<ObjectId> {
    range.map(ObjectId).collect()
}

fn move_to(p: Vec2) -> OrderKind {
    OrderKind::Move(Target::Point(p))
}

fn exists(t: &TestSim, n: u32) -> bool {
    t.sim().object(id(n)).is_some()
}

fn pos(t: &TestSim, n: u32) -> Vec2 {
    t.sim().object(id(n)).expect("exists").pos
}

fn is_idle(t: &TestSim, n: u32) -> bool {
    t.sim().object(id(n)).unwrap().orders.as_ref().unwrap().is_idle()
}

fn current(t: &TestSim, n: u32) -> Option<OrderKind> {
    let orders = t.sim().object(id(n)).unwrap().orders.as_ref().unwrap();
    orders.current.as_ref().map(|active| active.order.kind)
}

fn behaviour(t: &TestSim, n: u32) -> Option<Behaviour> {
    let orders = t.sim().object(id(n)).unwrap().orders.as_ref().unwrap();
    orders.current.as_ref().map(|active| active.state.clone())
}

fn attack_ticks(t: &TestSim, attacker: u32) -> Vec<Tick> {
    t.events()
        .iter()
        .filter(|(_, e)| matches!(e, SimEvent::Attacked { attacker: a, .. } if *a == id(attacker)))
        .map(|&(tick, _)| tick)
        .collect()
}

/// The ticks in which a move of `unit` failed.
fn failed_moves(t: &TestSim, unit: u32) -> Vec<Tick> {
    t.events()
        .iter()
        .filter(|(_, e)| matches!(e, SimEvent::MoveFailed { unit: u } if *u == id(unit)))
        .map(|&(tick, _)| tick)
        .collect()
}

/// The ticks a walker of `speed` su a tick (its MaxSpeed) takes to walk `distance` su from the start of its stride
/// (`systems/units.md > StrideMovement`, the default stride: a cycle of 16 ticks covering 16 × `speed`, its ticks
/// 0.1 (four of them), 0.025 (four), 0.1 (four) and 0.025 (four) of it).
fn stride_ticks(distance: f32, speed: f32) -> Tick {
    const SHARES: [f32; 16] = [
        0.1, 0.1, 0.1, 0.1, 0.025, 0.025, 0.025, 0.025, 0.1, 0.1, 0.1, 0.1, 0.025, 0.025, 0.025, 0.025,
    ];
    let mut walked = 0.0;
    for tick in 1..10_000 {
        walked += 16.0 * speed * SHARES[(tick - 1) as usize % 16];
        if walked >= distance - 1.0 / 64.0 {
            return tick;
        }
    }
    panic!("{distance} su not walked in 10000 ticks");
}

/// The brief's Patrol cycling and engaging (`> Patrolling`): the unit walks to and fro between where it stood and the
/// target location, and never completes. An enemy that comes into sight is engaged, as on an AttackMove, and the patrol
/// goes on when it is destroyed.
#[test]
fn a_patrol_cycles_and_engages() {
    let (a, b) = (v(300.0, 300.0), v(700.0, 300.0));
    let mut t = ScenarioBuilder::new(&open()).start();
    t.spawn_unit_at(1, PK, P1, a)
        .order_at(2, P1, &[id(1)], OrderKind::Patrol(b), false);
    let mut ends = Vec::new();
    t.run_until(2);
    while t.sim().tick() < 2 + 13 * 92 {
        t.step();
        let at = pos(&t, 1);
        if at == a || at == b {
            ends.push((t.sim().tick(), at));
        }
        assert_eq!(current(&t, 1), Some(OrderKind::Patrol(b)));
    }
    // In strides (`systems/units.md > StrideMovement`): a leg's 400 su are 5 cycles of 72 su and 40 su more, 89 ticks
    // (`stride_ticks`), so the first leg ends in tick 90. Standing at the end facing away, a unit turns about between
    // strides (`systems/units.md > StrideMovement > Rules`, Turning): by its TurnRate of a quarter pi a frame 4 ticks
    // for the half turn, the 4th its first step. It stands at the end in the 3 ticks after its arrival, and walks the
    // next leg's 89 ticks from the 4th: a leg from end to end takes 92.
    let leg = stride_ticks(400.0, 4.5);
    let mut expected: Vec<(Tick, Vec2)> = Vec::new();
    for n in 0..13 {
        let arrival = 1 + leg + n * (leg + 3);
        let end = if n % 2 == 0 { b } else { a };
        expected.extend((arrival..arrival + 4).map(|tick| (tick, end)));
    }
    assert_eq!(ends, expected);
    assert!(matches!(behaviour(&t, 1), Some(Behaviour::Patrol(p)) if p.origin == a && p.destination == b));

    // An Agent (Range 2, short of the Peacekeeper's 3) appears beside the route and holds there, out of its own range
    // of the route: the patrol turns on it.
    let now = t.sim().tick();
    t.spawn_unit_at(now + 1, ObjectKind::Agent, P2, v(500.0, 560.0))
        .order_at(now + 2, P2, &[id(2)], OrderKind::Hold, false);
    t.run_until(now + 2);
    while exists(&t, 2) {
        assert!(t.sim().tick() < now + 1200, "the Agent outlasts it\n{}", t.ascii(None));
        t.step();
    }
    assert!(attack_ticks(&t, 1).len() >= 9, "{:?}", attack_ticks(&t, 1));
    assert_eq!(attack_ticks(&t, 2), [] as [Tick; 0]);
    assert_eq!(current(&t, 1), Some(OrderKind::Patrol(b)));
    // And goes on: both ends again.
    let killed = t.sim().tick();
    let (mut at_a, mut at_b) = (false, false);
    while !(at_a && at_b) {
        assert!(
            t.sim().tick() < killed + 800,
            "the patrol didn't go on\n{}",
            t.ascii(None)
        );
        t.step();
        at_a |= pos(&t, 1) == a;
        at_b |= pos(&t, 1) == b;
    }
}

/// A unit shift-queued a Move to X, then a Patrol to Y, patrols between X and Y after reaching X, and never returns to
/// its original spot.
#[test]
fn a_queued_patrol_starts_from_where_the_order_before_it_ended() {
    let (start, x, y) = (v(200.0, 200.0), v(600.0, 200.0), v(600.0, 600.0));
    let mut t = ScenarioBuilder::new(&open()).start();
    t.spawn_unit_at(1, PK, P1, start)
        .order_at(2, P1, &[id(1)], move_to(x), false)
        .order_at(2, P1, &[id(1)], OrderKind::Patrol(y), true);
    // 400 su are 89 ticks of strides (`stride_ticks`): the move ordered in tick 2 arrives in tick 90, and the Patrol
    // starts in 91.
    let leg = stride_ticks(400.0, 4.5);
    t.run_until(1 + leg);
    assert_eq!((current(&t, 1), pos(&t, 1)), (Some(move_to(x)), x));
    let mut ends = Vec::new();
    // Five legs of 89 ticks of strides, and the turn at each end: 2 ticks to turn south and 3 to turn about, the last
    // of them also a first step (`systems/units.md > StrideMovement > Rules`, Turning): 92 ticks from end to end.
    while t.sim().tick() < 1 + leg + 5 * (leg + 3) + 4 {
        t.step();
        let at = pos(&t, 1);
        // At an end it stands for the ticks of its turn, so each end counts once.
        if (at == x || at == y) && ends.last() != Some(&at) {
            ends.push(at);
        }
        assert!(
            at.distance(start) >= 400.0,
            "it came back towards its original spot: {at}"
        );
    }
    // X first: the unit stands there turning south, then the five legs end at Y, X, Y, X and Y.
    assert_eq!(ends, [x, y, x, y, x, y]);
    assert!(matches!(behaviour(&t, 1), Some(Behaviour::Patrol(p)) if p.origin == x && p.destination == y));
}

/// With one end of a patrol blocked by Hold Position units, the unit gives up that leg, turns around, and keeps
/// patrolling the reachable part.
#[test]
fn a_failed_patrol_leg_counts_as_arrived_and_the_unit_turns_around() {
    let (origin, far) = (v(100.0, 96.0), v(1400.0, 96.0));
    let mut t = ScenarioBuilder::new(CORRIDOR).start();
    t.spawn_unit_at(1, PK, P1, origin)
        .spawn_unit_at(1, GUARD, P1, v(700.0, 96.0))
        .order_at(2, P1, &[id(2)], OrderKind::Hold, false)
        .order_at(2, P1, &[id(1)], OrderKind::Patrol(far), false);
    let mut back_at_origin = Vec::new();
    t.run_until(2);
    while t.sim().tick() < 2400 {
        t.step();
        if pos(&t, 1) == origin {
            back_at_origin.push(t.sim().tick());
        }
        assert_eq!(current(&t, 1), Some(OrderKind::Patrol(far)), "tick {}", t.sim().tick());
    }
    let failed = failed_moves(&t, 1);
    assert!(failed.len() >= 2, "it gave up the blocked leg each time: {failed:?}");
    // After each failed leg it walked all the way back: an arrival, which starts the count afresh.
    assert!(back_at_origin.len() >= 2, "{back_at_origin:?}");
    assert!(back_at_origin[0] > failed[0] && failed[1] > back_at_origin[0]);
    assert!(matches!(behaviour(&t, 1), Some(Behaviour::Patrol(p)) if p.failed_legs <= 1));
    assert_eq!(pos(&t, 2), v(700.0, 96.0), "the Guard on Hold never moved");
}

/// A unit boxed in on both sides stops patrolling after two failed legs, and is idle.
#[test]
fn two_failed_patrol_legs_in_a_row_end_the_patrol() {
    let (origin, far) = (v(100.0, 96.0), v(1500.0, 96.0));
    let mut t = ScenarioBuilder::new(CORRIDOR).start();
    t.spawn_unit_at(1, PK, P1, origin)
        .order_at(2, P1, &[id(1)], OrderKind::Patrol(far), false);
    // When it is in the middle, 684 su on, Guards on Hold plug the corridor on both sides of it.
    t.spawn_unit_at(153, GUARD, P1, v(600.0, 96.0))
        .spawn_unit_at(153, GUARD, P1, v(1000.0, 96.0))
        .order_at(154, P1, &ids(2..=3), OrderKind::Hold, false);
    t.run_until(153);
    // 152 steps (ticks 2 to 153): 9 cycles of 72 su and 8 steps, 4 of 7.2 su and 4 of 1.8: 684 su.
    assert_eq!(pos(&t, 1), v(100.0 + 9.0 * 72.0 + 36.0, 96.0));
    while !is_idle(&t, 1) {
        assert!(t.sim().tick() < 1600, "the patrol never ends\n{}", t.ascii(None));
        t.step();
    }
    let failed = failed_moves(&t, 1);
    assert_eq!(failed.len(), 2, "one leg each way: {failed:?}");
    assert_eq!(t.sim().tick(), failed[1] + 1, "the Patrol ends with the second");
    // Against the western Guard, where it slid round its edge to the corridor's side: both are round.
    let stopped = pos(&t, 1);
    let radii = GUARD.def().radius().unwrap() + PK.def().radius().unwrap();
    assert!(
        stopped.x > 600.0 && (stopped.distance(v(600.0, 96.0)) - radii).abs() < 1.0,
        "against the western Guard: {stopped}"
    );
    assert_eq!(t.status(1), MoveStatus::Failed);
    t.run(100);
    assert!(is_idle(&t, 1));
    assert_eq!(pos(&t, 1), stopped);
}
