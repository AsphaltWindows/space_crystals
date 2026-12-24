//! Unit orders (`systems/controls/commands.md > Unit Command`, `docs/movement.md > 3`): the order gate, the queue
//! rules, Stop and Hold, and the spawn and teleport checks that keep units apart and off blocked ground.

use sc_sim::orders::MAX_ORDER_UNITS;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, DebugCommand, MoveStatus, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, Reject, SimEvent,
    SpawnAt, Target, TickInputs, TilePos, Vec2,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

/// 12 × 8 tiles (768 × 512 su), with a pond on tiles (6..=7, 2..=3).
const MAP: &str = "
    ............
    ............
    ......~~....
    ......~~....
    ............
    ............
    ............
    ............
";

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

fn move_to(p: Vec2) -> OrderKind {
    OrderKind::Move(Target::Point(p))
}

fn order(player: PlayerId, units: &[u32], kind: OrderKind, queue: bool) -> PlayerCommand {
    PlayerCommand {
        player,
        command: Command::Order {
            units: units.iter().map(|&i| ObjectId(i)).collect(),
            kind,
            queue,
        },
    }
}

fn debug(command: DebugCommand) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Debug(command),
    }
}

fn spawn(kind: ObjectKind, owner: Option<PlayerId>, p: Vec2) -> PlayerCommand {
    debug(DebugCommand::Spawn {
        kind,
        owner,
        at: SpawnAt::Point(p),
        orientation: Default::default(),
    })
}

fn pos(t: &TestSim, id: u32) -> Vec2 {
    t.sim().object(ObjectId(id)).expect("exists").pos
}

/// Units 1 (player 1, at (100, 100)) and 2 (player 2, at (100, 300)), Peacekeepers, spawned in tick 1, plus a
/// crystal patch (id 3) on tile (10, 6), out of both units' sight. Auto-targeting is off: these tests are about
/// the orders, not the fight the two would pick.
fn two_units() -> TestSim {
    let mut t = ScenarioBuilder::new(MAP).start();
    t.without_auto_targeting();
    t.spawn_unit_at(1, ObjectKind::Peacekeeper, P1, v(100.0, 100.0))
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, v(100.0, 300.0))
        .debug_at(
            1,
            DebugCommand::Spawn {
                kind: ObjectKind::CrystalPatch,
                owner: None,
                at: SpawnAt::Tile(TilePos::new(10, 6)),
                orientation: Default::default(),
            },
        )
        .run(1);
    assert_eq!(t.sim().objects().count(), 3);
    t
}

/// Steps `t` with `cmd` and checks that the gate's verdict was `expected` and, for a rejection, that the command
/// changed nothing (compared with a copy that ran the tick without it).
fn apply(t: &mut TestSim, cmd: PlayerCommand, expected: Result<(), Reject>) {
    assert_eq!(t.sim().validate(&cmd), expected, "{cmd:?}");
    let mut without = t.sim().clone();
    without.step(&TickInputs::default());
    let tick = t.sim().tick() + 1;
    t.at(tick, cmd.player, cmd.command.clone()).step();
    if expected.is_err() {
        assert_eq!(t.sim().state_hash(), without.state_hash(), "{cmd:?}");
        assert_eq!(t.sim(), &without, "{cmd:?}");
    }
}

#[test]
fn orders_drop_units_that_are_gone_and_repeated_ids() {
    let mut t = two_units();
    t.spawn_unit_at(2, ObjectKind::Peacekeeper, P1, v(200.0, 100.0)) // id 4
        .debug_at(3, DebugCommand::Remove { id: ObjectId(4) })
        .run(2);
    let goal = v(300.0, 420.0);
    // 4 was removed, 99 never existed: dropped. 1 is named twice: one order.
    apply(&mut t, order(P1, &[1, 4, 1, 99, 1], move_to(goal), false), Ok(()));
    let orders = t.sim().object(ObjectId(1)).unwrap().orders.as_ref().unwrap();
    let current = orders.current.as_ref().expect("started in its own tick");
    assert_eq!((current.order.kind, current.order.slot), (move_to(goal), None));
    assert!(orders.queue.is_empty());
    // With no unit left, the order is rejected.
    apply(
        &mut t,
        order(P1, &[4, 99], OrderKind::Stop, false),
        Err(Reject::NoUnits),
    );
    apply(&mut t, order(P1, &[], OrderKind::Stop, false), Err(Reject::NoUnits));
    // A crystal patch takes no orders, whoever names it.
    apply(
        &mut t,
        order(P1, &[3], OrderKind::Stop, false),
        Err(Reject::NotOwned(ObjectId(3))),
    );
}

#[test]
fn players_order_only_their_own_units() {
    let mut t = two_units();
    apply(
        &mut t,
        order(P1, &[1, 2], move_to(v(300.0, 300.0)), false),
        Err(Reject::NotOwned(ObjectId(2))),
    );
    apply(
        &mut t,
        order(P1, &[2], OrderKind::Hold, false),
        Err(Reject::NotOwned(ObjectId(2))),
    );
    apply(
        &mut t,
        order(PlayerId(7), &[1], OrderKind::Hold, false),
        Err(Reject::UnknownPlayer(PlayerId(7))),
    );
    apply(&mut t, order(P2, &[2], OrderKind::Hold, false), Ok(()));
    // Orders aren't debug commands: they work in a real match.
    let mut real = TestSim::with_config(ScenarioBuilder::new(MAP).build(), Default::default());
    real.run(1);
    assert_eq!(
        real.sim().validate(&order(P1, &[1], OrderKind::Stop, false)),
        Err(Reject::NoUnits)
    );
}

#[test]
fn an_order_names_at_most_max_order_units_ids() {
    let t = two_units();
    let ids = |n: usize| vec![1; n];
    assert_eq!(MAX_ORDER_UNITS, 1024);
    let at_most = order(P1, &ids(MAX_ORDER_UNITS), OrderKind::Stop, false);
    assert_eq!(t.sim().validate(&at_most), Ok(()));
    let too_many = order(P1, &ids(MAX_ORDER_UNITS + 1), OrderKind::Stop, false);
    assert_eq!(t.sim().validate(&too_many), Err(Reject::TooManyUnits));
}

/// A point past the map's edge is taken to the nearest point of the nearest edge tile: the order goes there. One that
/// isn't finite is refused.
#[test]
fn order_targets_must_exist_and_lie_on_the_map() {
    let mut t = two_units();
    for p in [
        v(f32::NAN, 10.0),
        v(10.0, f32::INFINITY),
        v(f32::NEG_INFINITY, f32::NAN),
    ] {
        for kind in [move_to(p), OrderKind::AttackMove(p), OrderKind::Patrol(p)] {
            apply(&mut t, order(P1, &[1], kind, false), Err(Reject::OffMap));
        }
    }
    let (east, south) = (768.0_f32.next_down(), 512.0_f32.next_down());
    for (p, onto) in [
        (v(-1.0, 10.0), v(0.0, 10.0)),
        (v(768.0, 10.0), v(east, 10.0)),
        (v(10.0, 512.0), v(10.0, south)),
        (v(-1e30, 1e30), v(0.0, south)),
    ] {
        for (kind, clamped) in [
            (move_to(p), move_to(onto)),
            (OrderKind::AttackMove(p), OrderKind::AttackMove(onto)),
            (OrderKind::Patrol(p), OrderKind::Patrol(onto)),
        ] {
            apply(&mut t, order(P1, &[1], kind, false), Ok(()));
            let orders = t.sim().object(ObjectId(1)).unwrap().orders.as_ref().unwrap();
            let current = orders.current.as_ref().expect("started in its own tick");
            assert_eq!(current.order.kind, clamped, "{p}");
        }
    }
    let missing = ObjectId(99);
    apply(
        &mut t,
        order(P1, &[1], OrderKind::Move(Target::Object(missing)), false),
        Err(Reject::UnknownObject(missing)),
    );
    apply(
        &mut t,
        order(P1, &[1], OrderKind::Attack(missing), false),
        Err(Reject::UnknownObject(missing)),
    );
    // `systems/controls/commands.md > Attack`: a destructible object only.
    apply(
        &mut t,
        order(P1, &[1], OrderKind::Attack(ObjectId(3)), false),
        Err(Reject::NotAttackable(ObjectId(3))),
    );
    apply(&mut t, order(P1, &[1], OrderKind::Attack(ObjectId(2)), false), Ok(()));
    apply(
        &mut t,
        order(P1, &[1], OrderKind::Move(Target::Object(ObjectId(2))), false),
        Ok(()),
    );
    // A target must be in the player's sight (`tests/behaviours_gate.rs` has the rest).
    apply(
        &mut t,
        order(P1, &[1], OrderKind::Move(Target::Object(ObjectId(3))), false),
        Err(Reject::NotVisible(ObjectId(3))),
    );
}

/// `systems/controls/commands.md > Unit Command`: without Shift the order replaces the queue, with Shift it is
/// appended.
#[test]
fn an_order_replaces_the_queue_and_a_queued_one_waits_its_turn() {
    let (a, b, c) = (v(96.0, 352.0), v(608.0, 352.0), v(96.0, 96.0));
    for queue in [false, true] {
        let mut t = ScenarioBuilder::new(MAP).start();
        t.spawn_unit_at(1, ObjectKind::Peacekeeper, P1, a)
            .order_at(2, P1, &[ObjectId(1)], move_to(b), false)
            .order_at(20, P1, &[ObjectId(1)], move_to(c), queue);
        t.run(20);
        let mut reached_b = false;
        let mut previous = pos(&t, 1);
        if !queue {
            // The new order is the unit's at once, but it is mid-stride: a stride doesn't turn
            // (`systems/units.md > StrideMovement > Rules`, Turning), so it walks the stride on, still on its row.
            assert_eq!(previous.y, a.y, "{previous}");
        }
        for _ in 0..800 {
            t.step();
            reached_b |= pos(&t, 1) == b;
            previous = pos(&t, 1);
        }
        assert_eq!(previous, c, "queue: {queue}");
        assert_eq!(reached_b, queue, "queue: {queue}");
        let unit = t.sim().object(ObjectId(1)).unwrap();
        assert!(unit.orders.as_ref().unwrap().is_idle());
        assert_eq!(unit.mover.as_ref().unwrap().status, MoveStatus::Arrived);
    }
}

/// `systems/controls/command_behaviors.md > StoppingBehavior`: the unit stops at once (infinite deceleration).
#[test]
fn stop_halts_the_unit_where_it_is() {
    let mut t = ScenarioBuilder::new(MAP).start();
    t.spawn_unit_at(1, ObjectKind::Peacekeeper, P1, v(96.0, 352.0))
        .order_at(2, P1, &[ObjectId(1)], move_to(v(608.0, 352.0)), false)
        .order_at(20, P1, &[ObjectId(1)], OrderKind::Stop, false);
    t.run(19);
    let stopped_at = pos(&t, 1);
    assert_eq!(
        stopped_at,
        v(96.0 + 72.0 + 14.40625, 352.0),
        "a cycle of 72 su (16 steps) and 2 more of its strides, 7.2 su each"
    );
    for _ in 0..100 {
        t.step();
        assert_eq!(pos(&t, 1), stopped_at);
    }
    let unit = t.sim().object(ObjectId(1)).unwrap();
    assert!(unit.orders.as_ref().unwrap().is_idle(), "Stop completed");
    assert_eq!(unit.mover.as_ref().unwrap().status, MoveStatus::Idle);
}

/// `systems/controls/command_behaviors.md > HoldingPosition`: never moves, never completes; orders queued behind it
/// wait.
#[test]
fn hold_stays_put_until_a_new_order_replaces_it() {
    let start = v(96.0, 352.0);
    let mut t = ScenarioBuilder::new(MAP).start();
    t.spawn_unit_at(1, ObjectKind::Peacekeeper, P1, start)
        .order_at(2, P1, &[ObjectId(1)], OrderKind::Hold, false)
        .order_at(3, P1, &[ObjectId(1)], move_to(v(608.0, 352.0)), true);
    for _ in 0..240 {
        t.step();
        assert_eq!(pos(&t, 1), start);
    }
    let orders = t.sim().object(ObjectId(1)).unwrap().orders.clone().unwrap();
    assert_eq!(orders.current.map(|a| a.order.kind), Some(OrderKind::Hold));
    assert_eq!(orders.queue.len(), 1, "the queued move waits behind Hold");
    // The unit faces east and turns north between strides, a quarter pi a tick: the second tick of the turn brings it
    // onto the way north and takes its first step.
    t.order_at(241, P1, &[ObjectId(1)], move_to(v(96.0, 96.0)), false)
        .run(3);
    assert_ne!(pos(&t, 1), start, "a new order ends Hold");
}

/// `docs/movement.md > 3`: spawns and teleports keep a unit's shape off blocked tiles, inside the map and clear of
/// the other units of its layer; a blocking footprint can't be put on a unit. Touching is free.
#[test]
fn spawns_and_teleports_keep_units_apart_and_on_open_ground() {
    let mut t = ScenarioBuilder::new(MAP).start();
    t.without_auto_targeting();
    t.spawn_unit_at(1, ObjectKind::Peacekeeper, P1, v(100.0, 100.0)).run(1);
    let sim = t.sim();
    let check = |kind, p| sim.validate(&spawn(kind, Some(P1), p));
    // Peacekeepers and Guards are round (`systems/units.md > Unit > Silhouette`): touching with their centres their two
    // radii apart.
    assert_eq!(
        check(ObjectKind::Peacekeeper, v(110.0, 100.0)),
        Err(Reject::Occupied(ObjectId(1)))
    );
    assert_eq!(check(ObjectKind::Peacekeeper, v(127.0, 100.0)), Ok(()), "touching");
    assert_eq!(
        check(ObjectKind::Guard, v(133.5, 100.0)),
        Err(Reject::Occupied(ObjectId(1)))
    );
    assert_eq!(check(ObjectKind::Guard, v(134.0, 100.0)), Ok(()), "touching");
    assert_eq!(
        check(ObjectKind::Peacekeeper, v(100.0, 126.0)),
        Err(Reject::Occupied(ObjectId(1)))
    );
    // The pond covers x 384..512, y 128..256.
    assert_eq!(check(ObjectKind::Peacekeeper, v(448.0, 192.0)), Err(Reject::Blocked));
    assert_eq!(check(ObjectKind::Peacekeeper, v(371.0, 150.0)), Err(Reject::Blocked));
    assert_eq!(check(ObjectKind::Peacekeeper, v(370.5, 150.0)), Ok(()), "touching");
    // The map's edge.
    assert_eq!(check(ObjectKind::Peacekeeper, v(5.0, 300.0)), Err(Reject::Blocked));
    assert_eq!(check(ObjectKind::Peacekeeper, v(13.5, 300.0)), Ok(()));
    assert_eq!(check(ObjectKind::Guard, v(300.0, 500.0)), Err(Reject::Blocked));
    // A crystal patch on the unit's tile, or a station over it.
    let patch = |x, y| {
        debug(DebugCommand::Spawn {
            kind: ObjectKind::CrystalPatch,
            owner: None,
            at: SpawnAt::Tile(TilePos::new(x, y)),
            orientation: Default::default(),
        })
    };
    assert_eq!(sim.validate(&patch(1, 1)), Err(Reject::Occupied(ObjectId(1))));
    assert_eq!(
        sim.validate(&patch(2, 1)),
        Ok(()),
        "the unit's box ends at x = 113.5, inside tile 1"
    );

    // Teleports: the same rules, except that a unit never blocks itself.
    t.spawn_unit_at(2, ObjectKind::Guard, P2, v(300.0, 400.0)).run(1);
    let teleport = |id: u32, p| {
        debug(DebugCommand::SetPosition {
            id: ObjectId(id),
            pos: p,
        })
    };
    apply(&mut t, teleport(1, v(448.0, 192.0)), Err(Reject::Blocked));
    apply(&mut t, teleport(1, v(310.0, 400.0)), Err(Reject::Occupied(ObjectId(2))));
    apply(&mut t, teleport(1, v(104.0, 100.0)), Ok(()));
    assert_eq!(pos(&t, 1), v(104.0, 100.0));

    // A patch spawned in the tick blocks a unit spawned after it in the same tick, before the grids catch up.
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, patch(8, 6).command)
        .spawn_unit_at(tick, ObjectKind::Peacekeeper, P1, v(8.5 * 64.0, 6.5 * 64.0))
        .step();
    let spawned: Vec<_> = t
        .events()
        .iter()
        .filter(|(at, e)| *at == tick && matches!(e, SimEvent::Spawned(_)))
        .collect();
    assert_eq!(spawned.len(), 1, "only the patch: {spawned:?}");
}
