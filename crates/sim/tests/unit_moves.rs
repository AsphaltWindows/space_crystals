//! Unit moves (`systems/controls/command_behaviors.md > MovingToLocation`, `docs/movement.md > 4–6`): a unit follows
//! its smoothed path at its top speed, arrives exactly, goes around walls and cliffs, plays queued orders back to back,
//! sends a group's units to their own destinations, replans when the ground changes, and stays deterministic across a
//! save and between runs. Units in each other's way are in `movement_collision/`. Every `TestSim` checks the invariants
//! I1–I7 after each tick (`docs/movement.md > 8`).

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    DebugCommand, MoveStatus, Mover, ObjectId, ObjectKind, OrderKind, PlayerId, Sim, SpawnAt, Target, TickInputs,
    TilePos, Vec2, nav,
};

pub(crate) const P1: PlayerId = PlayerId(1);
pub(crate) const PK: ObjectKind = ObjectKind::Peacekeeper; // round, 4.5 su a tick
const GUARD: ObjectKind = ObjectKind::Guard; // round, 4.5 su a tick

/// 16 × 12 open tiles: 1024 × 768 su.
pub(crate) const OPEN: &str = "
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

pub(crate) fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

pub(crate) fn move_to(p: Vec2) -> OrderKind {
    OrderKind::Move(Target::Point(p))
}

pub(crate) fn pos(t: &TestSim, id: u32) -> Vec2 {
    t.sim().object(ObjectId(id)).expect("exists").pos
}

pub(crate) fn mover(t: &TestSim, id: u32) -> Mover {
    t.sim()
        .object(ObjectId(id))
        .expect("exists")
        .mover
        .clone()
        .expect("a unit")
}

/// `docs/movement.md > 3`, I2: every unit's box is clear of blocked tiles on its grid.
#[track_caller]
fn assert_on_open_ground(sim: &Sim) {
    for o in sim.objects() {
        let def = o.kind.def();
        let (Some(unit), Some(silhouette)) = (&def.unit, def.silhouette()) else {
            continue;
        };
        let class = unit.nav_class().expect("a ground unit");
        let grid = sim.nav().grid(class, nav::size_class(silhouette)).expect("built");
        assert!(
            nav::box_clear(grid, silhouette / 2.0, o.pos),
            "tick {}: #{} at {} is on blocked ground",
            sim.tick(),
            o.id.0,
            o.pos
        );
    }
}

/// Steps until unit `id` arrives, checking I2 every tick; the tick it arrives in.
pub(crate) fn run_to_arrival(t: &mut TestSim, id: u32, max_ticks: u32) -> u32 {
    for _ in 0..max_ticks {
        t.step();
        assert_on_open_ground(t.sim());
        if mover(t, id).status == MoveStatus::Arrived {
            return t.sim().tick();
        }
    }
    panic!("#{id} didn't arrive within {max_ticks} ticks: {:?}", mover(t, id));
}

/// `docs/movement.md > 6.1`: a unit spawned in tick 1 and ordered in tick 2 moves in ticks 2, 3, …, in a straight
/// line by its stride's steps (`systems/units.md > StrideMovement`: the default stride, a cycle of 0.5 s, 16 ticks at
/// 32 frames a second, covering 16 × MaxSpeed, 72 su for 144 su/s; its four equal parts cover 40%, 10%, 40% and 10% of
/// it, four ticks each, each step the difference of the distances covered from the cycle's start rounded to 1/64 su: a
/// Peacekeeper's 7.203125, 7.203125, 7.1875 and 7.203125 su, then 1.796875 four times), and stops exactly on the
/// goal in the tick its steps first sum to the distance, facing the way it went. Each is turned toward its goal first
/// ([`TestSim::face`]), so it walks dead straight and starts each stride at once.
#[test]
fn a_straight_move_takes_ceil_distance_over_speed_ticks() {
    let mut t = ScenarioBuilder::new(OPEN).start();
    let (pk_goal, guard_goal) = (v(500.0, 100.0), v(400.0, 533.0));
    t.spawn_unit_at(1, PK, P1, v(100.0, 100.0))
        .spawn_unit_at(1, GUARD, P1, v(100.0, 300.0))
        .order_at(2, P1, &[ObjectId(1)], move_to(pk_goal), false)
        .order_at(2, P1, &[ObjectId(2)], move_to(guard_goal), false);
    t.run(1);
    t.face(2, libm::atan2f(233.0, 300.0)).run(1);
    assert_eq!(
        pos(&t, 1),
        v(107.203125, 100.0),
        "the order acts in its own tick, its stride's first step"
    );
    assert!((mover(&t, 1).velocity - v(7.203125, 0.0)).length() < 1e-4);
    // 400 su in strides of 72 su: 5 strides in ticks 2 to 81, 360 su, then the next stride's first two parts, eight
    // ticks, 36 su, in ticks 82 to 89, 496 su from the start; the last 4 su of the third part's first step in tick 90.
    t.run_until(89);
    assert!((pos(&t, 1) - v(496.0, 100.0)).length() < 1e-3, "{}", pos(&t, 1));
    assert_eq!(mover(&t, 1).status, MoveStatus::Moving);
    t.step();
    assert_eq!((pos(&t, 1), mover(&t, 1).status), (pk_goal, MoveStatus::Arrived));
    // Its order completes in the next tick's phase 5a.
    t.step();
    assert!(t.sim().object(ObjectId(1)).unwrap().orders.as_ref().unwrap().is_idle());

    // The Guard, the same stride: 379.85 su in 5 strides of 72 su, ticks 2 to 81, 360 su, then the steps of the first
    // part, 7.203125 and 7.203125 su, and the last 5.44 su of the third in tick 84.
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.spawn_unit_at(1, GUARD, P1, v(100.0, 300.0))
        .order_at(2, P1, &[ObjectId(1)], move_to(guard_goal), false);
    t.run(1);
    t.face(1, libm::atan2f(233.0, 300.0)).run_until(83);
    assert_eq!(mover(&t, 1).status, MoveStatus::Moving);
    t.step();
    let guard = t.sim().object(ObjectId(1)).unwrap();
    assert_eq!(
        (guard.pos, guard.mover.as_ref().unwrap().status),
        (guard_goal, MoveStatus::Arrived)
    );
    // Facing the way of its last step, 0.85 su from where its float steps left it: within 1e-4 radians of the line.
    let expected = libm::atan2f(233.0, 300.0);
    assert!((guard.facing - expected).abs() < 1e-4, "{} vs {expected}", guard.facing);
    t.run(20);
    assert_eq!(pos(&t, 1), guard_goal, "it stays");
}

/// A water wall from the top edge down to the last row: the unit goes around its south end.
#[test]
fn moves_go_around_walls() {
    let mut t = ScenarioBuilder::new(
        "
        .......~........
        .......~........
        .......~........
        .......~........
        .......~........
        .......~........
        .......~........
        ................
        ",
    )
    .start();
    let goal = v(736.0, 224.0);
    t.spawn_unit_at(1, PK, P1, v(224.0, 224.0))
        .order_at(2, P1, &[ObjectId(1)], move_to(goal), false);
    t.run(2);
    assert!(mover(&t, 1).path.len() > 2, "{:?}", mover(&t, 1).path);
    let mut passed_below = false;
    while mover(&t, 1).status != MoveStatus::Arrived {
        assert!(t.sim().tick() < 800, "no arrival: {:?}", mover(&t, 1));
        t.step();
        assert_on_open_ground(t.sim());
        let p = pos(&t, 1);
        passed_below |= (448.0..=512.0).contains(&p.x) && p.y >= 448.0 + sc_sim::defs::LIGHT_INFANTRY_DIAMETER / 2.0;
    }
    assert!(passed_below);
    assert_eq!(pos(&t, 1), goal);
}

/// A cliff plateau one level up with a one-tile ramp on its west side, tile (4, 5). A unit east of it climbs to
/// the top through the ramp.
#[test]
fn moves_climb_the_plateau_through_its_entrance() {
    let mut t = ScenarioBuilder::new(
        "
        ................
        ................
        ....cccccccc....
        ....c......c....
        ....c......c....
        ...........c....
        ....c......c....
        ....cccccccc....
        ................
        ................

        00000000000000000
        00000000000000000
        00000000000000000
        00000111111100000
        00000111111100000
        00000111111100000
        00000111111100000
        00000111111100000
        00000000000000000
        00000000000000000
        00000000000000000
        ",
    )
    .start();
    let goal = v(480.0, 288.0); // tile (7, 4), on top
    t.spawn_unit_at(1, PK, P1, v(864.0, 352.0)) // tile (13, 5), east of the plateau
        .order_at(2, P1, &[ObjectId(1)], move_to(goal), false)
        .run(1);
    let mut through_ramp = false;
    while mover(&t, 1).status != MoveStatus::Arrived {
        assert!(t.sim().tick() < 1200, "no arrival: {:?}", mover(&t, 1));
        t.step();
        assert_on_open_ground(t.sim());
        through_ramp |= TilePos::containing(pos(&t, 1)) == TilePos::new(4, 5);
    }
    assert!(through_ramp);
    assert_eq!(pos(&t, 1), goal);
    assert_eq!(t.sim().map().height_at(goal), 1.0);
}

/// `systems/controls/commands.md > Unit Command`: Shift-queued moves are visited in order, each leg setting off at its
/// stride's first step after the turn the corner takes (`systems/units.md > StrideMovement`).
#[test]
fn queued_moves_are_visited_in_order() {
    let stops = [v(400.0, 100.0), v(400.0, 500.0), v(100.0, 500.0)];
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.spawn_unit_at(1, PK, P1, v(100.0, 100.0))
        .order_at(2, P1, &[ObjectId(1)], move_to(stops[0]), false)
        .order_at(2, P1, &[ObjectId(1)], move_to(stops[1]), true)
        .order_at(3, P1, &[ObjectId(1)], move_to(stops[2]), true);
    t.run(1);
    let mut reached = Vec::new();
    let mut previous = pos(&t, 1);
    let mut stood = Vec::new();
    for _ in 0..800 {
        t.step();
        let p = pos(&t, 1);
        if let Some(i) = stops.iter().position(|s| *s == p)
            && reached.last() != Some(&i)
        {
            reached.push(i);
        }
        if reached.len() == 3 {
            break;
        }
        if p == previous {
            stood.push(t.sim().tick());
        }
        previous = p;
    }
    assert_eq!(reached, [0, 1, 2]);
    // From tick 2, a Peacekeeper's strides of 72 su, 16 ticks (`a_straight_move_takes_ceil_distance_over_speed_ticks`):
    // 300 su in 4 strides, 288 su, then 7.203125 and the last 4.8 su, ticks 2 to 67. A 90° corner takes two turns of
    // 45° (`systems/units.md > StrideMovement`, turning only between strides): the first a tick it stands in (tick 68),
    // the second together with the first step of the next stride, so each leg starts two ticks after the last ended.
    // 400 su in 5 strides and 9 ticks, 89 ticks, ticks 69 to 157; the corner, tick 158; 300 su in 66 ticks, 159 to 224.
    assert_eq!(
        stood,
        [68, 158],
        "it stands only for the first of each corner's two turns"
    );
    assert_eq!(t.sim().tick(), 224);
}

/// `docs/movement.md > 6.4` (`systems/controls/commands.md > Group Destinations (Magic Box)`): units ordered
/// together to a point outside their box each get their own destination, their offset from the box's centre kept
/// around the click, and arrive on it, apart.
#[test]
fn a_group_keeps_its_shape_around_the_click() {
    let mut t = ScenarioBuilder::new(OPEN).start();
    let starts = [v(100.0, 100.0), v(140.0, 100.0), v(100.0, 140.0), v(140.0, 140.0)];
    for p in starts {
        t.spawn_unit_at(1, PK, P1, p);
    }
    let click = v(600.0, 400.0);
    let ids: Vec<ObjectId> = (1..=4).map(ObjectId).collect();
    t.order_at(2, P1, &ids, move_to(click), false);
    t.run(2);
    let slots: Vec<Option<Vec2>> = ids
        .iter()
        .map(|id| {
            let orders = t.sim().object(*id).unwrap().orders.as_ref().unwrap();
            orders.current.as_ref().unwrap().order.slot
        })
        .collect();
    // The box is x 100..140, y 100..140, its centre (120, 120).
    let shift = click - v(120.0, 120.0);
    assert_eq!(slots, starts.map(|p| Some(p + shift)));
    t.run(400);
    let ends: Vec<Vec2> = (1..=4).map(|id| pos(&t, id)).collect();
    for (i, a) in ends.iter().enumerate() {
        assert_eq!(mover(&t, i as u32 + 1).status, MoveStatus::Arrived);
        assert_eq!(Some(*a), slots[i]);
        // The square of 40 su is centred on the click.
        assert!(a.distance(click) <= 20.0 * 2f32.sqrt() + 1e-3, "{a}");
        for b in &ends[i + 1..] {
            assert!(
                (a.x - b.x).abs() >= 24.0 || (a.y - b.y).abs() >= 24.0,
                "{a} and {b} overlap"
            );
        }
    }
}

/// `systems/controls/command_behaviors.md > MovingToLocation > Unreachable target location`, Verification
#[test]
fn a_goal_on_a_plateau_without_a_ramp_ends_at_the_closest_spot_below() {
    // A plateau one level up, tiles (5..=10, 3..=6), ringed by cliffs on every side.
    let mut t = ScenarioBuilder::new(
        "
        ................
        ................
        ....cccccccc....
        ....c......c....
        ....c......c....
        ....c......c....
        ....c......c....
        ....cccccccc....
        ................
        ................

        00000000000000000
        00000000000000000
        00000000000000000
        00000111111100000
        00000111111100000
        00000111111100000
        00000111111100000
        00000111111100000
        00000000000000000
        00000000000000000
        00000000000000000
        ",
    )
    .start();
    let goal = v(608.0, 416.0); // tile (9, 6), on top, two tiles from the ground south of the cliff
    t.spawn_unit_at(1, PK, P1, v(100.0, 100.0))
        .order_at(2, P1, &[ObjectId(1)], move_to(goal), false);
    run_to_arrival(&mut t, 1, 800);
    // Straight below the goal, south of the cliff ring: the centre of tile (9, 8).
    assert_eq!(pos(&t, 1), TilePos::new(9, 8).center());
    assert_eq!(t.sim().map().height_at(pos(&t, 1)), 0.0);
    assert!(
        t.events()
            .iter()
            .all(|(_, e)| !matches!(e, sc_sim::SimEvent::MoveFailed { .. }))
    );
}

/// `systems/controls/command_behaviors.md > MovingToLocation > Unreachable target location`, Verification
/// `docs/movement.md > 5.3`: a goal on blocked ground is moved to the nearest reachable tile; the unit arrives there.
#[test]
fn an_unreachable_goal_is_retargeted() {
    let mut t = ScenarioBuilder::new(
        "
        ................
        ................
        ................
        ..........~~~...
        ..........~~~...
        ..........~~~...
        ................
        ................
        ",
    )
    .start();
    let click = v(736.0, 288.0); // the middle of the pond, tile (11, 4)
    t.spawn_unit_at(1, PK, P1, v(100.0, 288.0))
        .order_at(2, P1, &[ObjectId(1)], move_to(click), false);
    run_to_arrival(&mut t, 1, 400);
    // The center of a nearest open tile, two tiles from the pond's middle.
    let end = pos(&t, 1);
    assert_eq!(end.distance(click), 2.0 * 64.0, "{end}");
    assert_eq!(end, TilePos::containing(end).center());
}

/// `docs/movement.md > 5.7`, `docs/movement.md > 5.6`, `systems/controls/behaviors.md > PathKnowledge`: a station
/// spawned across the route rebuilds the true grids at once (a new `nav_version`), but the unit's owner knows nothing
/// of it until the unit sees it. Then its knowledge has a new version, and on its next staggered check the unit finds
/// its path cut, replans and goes around it.
#[test]
fn a_new_footprint_on_the_route_makes_the_unit_replan() {
    let mut t = ScenarioBuilder::new(OPEN).start();
    let goal = v(928.0, 224.0);
    t.spawn_unit_at(1, PK, P1, v(96.0, 224.0))
        .order_at(2, P1, &[ObjectId(1)], move_to(goal), false)
        .debug_at(
            20,
            DebugCommand::Spawn {
                kind: ObjectKind::SupplyDeliveryStation,
                owner: None,
                at: SpawnAt::Tile(TilePos::new(11, 3)), // x 704..832, y 192..320
                orientation: Default::default(),
            },
        );
    t.run(19);
    assert_eq!((t.sim().nav_version(), mover(&t, 1).path.len()), (0, 2));
    t.step();
    assert_eq!(t.sim().objects().count(), 2, "the station");
    assert_eq!(t.sim().nav_version(), 1);
    // The station is out of the Peacekeeper's sight (7 GU), so nothing changes for it until it gets there.
    let known = |t: &TestSim| t.sim().path_knowledge().version(P1).unwrap();
    assert_eq!(known(&t), 0);
    while known(&t) == 0 {
        assert!(t.sim().tick() < 400);
        assert_eq!((mover(&t, 1).nav_version, mover(&t, 1).path.len()), (0, 2));
        t.step();
    }
    let seen_from = pos(&t, 1);
    assert!(
        seen_from.x < 704.0 - 6.0 * 64.0 && seen_from.x > 704.0 - 8.0 * 64.0,
        "{seen_from}"
    );
    // Unit 1 checks in the ticks where `(tick + 1) % 8 == 0`: within 8 ticks.
    assert_eq!((mover(&t, 1).nav_version, mover(&t, 1).path.len()), (0, 2));
    t.run(8);
    let replanned = mover(&t, 1);
    assert_eq!(replanned.nav_version, 1);
    assert!(replanned.path.len() > 2, "{:?}", replanned.path);
    run_to_arrival(&mut t, 1, 800);
    assert_eq!(pos(&t, 1), goal);
}

/// Units on the move, in a group and with queued orders: the schedule of the save and determinism tests.
fn busy() -> TestSim {
    let mut t = ScenarioBuilder::new(OPEN).seed(7).start();
    t.without_auto_targeting();
    for (i, p) in [v(100.0, 100.0), v(140.0, 100.0), v(100.0, 140.0)]
        .into_iter()
        .enumerate()
    {
        t.spawn_unit_at(1, if i == 0 { GUARD } else { PK }, P1, p);
    }
    t.spawn_unit_at(1, PK, PlayerId(2), v(900.0, 700.0));
    let group = [ObjectId(1), ObjectId(2), ObjectId(3)];
    t.order_at(2, P1, &group, move_to(v(700.0, 600.0)), false)
        .order_at(4, P1, &group[..1], move_to(v(200.0, 650.0)), true)
        .order_at(10, PlayerId(2), &[ObjectId(4)], move_to(v(150.0, 150.0)), false)
        .order_at(80, PlayerId(2), &[ObjectId(4)], OrderKind::Stop, false)
        .order_at(90, PlayerId(2), &[ObjectId(4)], move_to(v(500.0, 50.0)), true);
    t
}

/// A save mid-move (JSON round trip) continues exactly like the game it came from.
#[test]
fn a_save_mid_move_continues_identically() {
    let mut t = busy();
    t.run(60);
    assert!((1..=4).all(|id| mover(&t, id).status == MoveStatus::Moving));
    let json = serde_json::to_string(t.sim()).unwrap();
    let mut loaded: Sim = serde_json::from_str(&json).unwrap();
    assert_eq!(&loaded, t.sim());
    assert_eq!(loaded.state_hash(), t.sim().state_hash());
    for _ in 0..600 {
        let tick = t.sim().tick() + 1;
        t.step();
        let inputs: &TickInputs = &t.replay().inputs[tick as usize - 1];
        loaded.step(inputs);
        assert_eq!(loaded.state_hash(), t.sim().state_hash(), "tick {tick}");
    }
    assert_eq!(&loaded, t.sim());
    assert!((1..=4).all(|id| mover(&t, id).status == MoveStatus::Arrived));
}

/// The same schedule twice gives the same state hash every tick, and the replay ends in the same state.
#[test]
fn two_runs_give_equal_hashes_every_tick() {
    let (mut a, mut b) = (busy(), busy());
    for _ in 0..600 {
        a.step();
        b.step();
        assert_eq!(a.sim().state_hash(), b.sim().state_hash(), "tick {}", a.sim().tick());
    }
    assert_eq!(a.replay().run().state_hash(), a.sim().state_hash());
}
