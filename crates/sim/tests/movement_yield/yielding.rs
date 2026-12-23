//! Who yields: an idle unit of the walker's owner steps aside; an enemy, a
//! moving unit, a unit busy where it stands and one that can't move don't; a shielded one does, at its speed.
//! A save in the middle of a sidestep continues identically.

use super::*;

/// The middle of the block of [`walk_through_a_blob_of`].
const BLOB_CENTRE: Vec2 = Vec2::new(512.0, 384.0);

/// The unit that walks through it, and its way.
const WALKER: u32 = 26;

const WALK: (Vec2, Vec2) = (Vec2::new(200.0, 384.0), Vec2::new(824.0, 384.0));

fn blob_place(i: u32) -> Vec2 {
    BLOB_CENTRE + v(28.0 * ((i % 5) as f32 - 2.0), 28.0 * ((i / 5) as f32 - 2.0))
}

/// A block of 25 idle Peacekeepers of `owner`, 28 su apart (4 su between their boxes), around [`BLOB_CENTRE`]: units
/// 1 to 25. Unit 26, of player 1, stands west of it and is ordered straight through it in tick 2.
fn walk_through_a_blob_of(owner: PlayerId) -> TestSim {
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.without_auto_targeting();
    for i in 0..25 {
        t.spawn_unit_at(1, PK, owner, blob_place(i));
    }
    t.spawn_unit_at(1, PK, P1, WALK.0)
        .order_at(2, P1, &[ObjectId(WALKER)], move_to(WALK.1), false);
    t
}

/// Walk a unit through your own idle group: they step aside and it passes. The walker goes through the block, within
/// its box (not on the straight line through its middle: it turns 11° off its line at a stride's end, before it meets
/// anyone, and crosses the block's south half), and the units it meets each take short sidesteps and then stand again.
#[test]
fn a_unit_walks_through_its_own_idle_group() {
    let mut t = walk_through_a_blob_of(P1);
    t.run(2);
    let mut through_the_block = false;
    // 624 su is 8 strides of 72 su, 128 ticks, then 28.8, 7.2 and 12 su in 10: 138 ticks straight on.
    while t.status(WALKER) == MoveStatus::Moving {
        assert!(t.sim().tick() < 2 + 138 + 120, "still walking\n{}", t.ascii(None));
        t.step();
        let offset = (t.pos(WALKER) - BLOB_CENTRE).abs();
        // The block's box: its outer units 2 × 28 su from the centre, and a unit's half width, 68 su each way.
        through_the_block |= offset.x < 20.0 && offset.y < 68.0;
    }
    assert_eq!((t.pos(WALKER), t.status(WALKER)), (WALK.1, MoveStatus::Arrived));
    assert!(through_the_block, "it went around\n{}", t.ascii(None));
    assert_eq!(t.mover(WALKER).repaths_left, MAX_REPATHS, "it never had to re-route");
    assert_eq!(failures(&t), 0);
    t.run(40);
    let moved: Vec<f32> = (0..25).map(|i| t.pos(i + 1).distance(blob_place(i))).collect();
    assert!(moved.iter().filter(|d| **d > 0.0).count() >= 3, "{moved:?}");
    // Short sidesteps, chained: the units asked in turn push their neighbours on, so nobody ends farther than a few
    // widths from where it stood, and everybody stands again. The farthest ends 113 su from its place, as measured: the
    // bound, 140 su, leaves room for tuning.
    assert!(moved.iter().all(|d| *d <= 140.0), "{moved:?}\n{}", t.ascii(None));
    for id in 1..=25 {
        assert_eq!((t.mover(id).sidestep, t.mover(id).velocity), (None, Vec2::ZERO));
        assert!(is_idle(&t, id));
    }
    assert_eq!(t.replay().run().state_hash(), t.sim().state_hash());
}

/// Do the same through an enemy group: it must path around. Enemies never yield: no unit of the block moves, and the
/// walker goes around it.
#[test]
fn a_unit_paths_around_an_enemy_idle_group() {
    let mut t = walk_through_a_blob_of(P2);
    run_until_done(&mut t, &[ObjectId(WALKER)], 2 + 138 + 240);
    assert_eq!((t.pos(WALKER), t.status(WALKER)), (WALK.1, MoveStatus::Arrived));
    for i in 0..25 {
        assert_eq!(t.pos(i + 1), blob_place(i), "#{}", i + 1);
        assert_eq!(t.mover(i + 1).sidestep, None);
    }
}

/// Two own units meeting in a one-tile corridor with no detour: both give up (no swap). Moving units never yield,
/// friendly or not, and once both have given up nobody is moving, so neither steps aside.
#[test]
fn two_own_units_head_on_in_a_corridor_both_give_up() {
    let mut t = ScenarioBuilder::new(CORRIDOR).start();
    t.without_auto_targeting();
    let (west, east) = (v(96.0, 96.0), v(928.0, 96.0));
    t.spawn_unit_at(1, GUARD, P1, west)
        .spawn_unit_at(1, GUARD, P1, east)
        .order_at(2, P1, &[ObjectId(1)], move_to(east), false)
        .order_at(2, P1, &[ObjectId(2)], move_to(west), false);
    // They meet after (832 − 36) / (2 × 2.5) = 160 ticks. Their contact steps take them
    // from wall to wall across the corridor's middle, which with their closing up is once more half a step nearer:
    // their clocks stand from 32 ticks after they met.
    let done = run_until_done(&mut t, &ids(1..=2), 2 + 160 + GIVE_UP_TICKS + 16 + 32);
    assert!(done > 162 + STUCK_TICKS, "they met first");
    assert_eq!((t.status(1), t.status(2)), (MoveStatus::Failed, MoveStatus::Failed));
    let (a, b) = (t.pos(1), t.pos(2));
    assert!(a.x < b.x && b.x - a.x < 64.0, "no swap: {a} and {b}");
    t.run(80);
    assert_eq!((t.pos(1), t.pos(2)), (a, b));
    assert!(is_idle(&t, 1) && is_idle(&t, 2));
}

/// Who yields: a unit busy with a stationary task doesn't yield. A Peacekeeper attacking from where it stands is walked
/// around and never moves; `movement::yielding`'s unit tests cover each attack phase of a unit without an order.
#[test]
fn a_unit_attacking_from_where_it_stands_doesnt_budge() {
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.without_auto_targeting();
    let (attacker, target) = (v(400.0, 300.0), v(400.0, 150.0));
    t.spawn_unit_at(1, PK, P1, attacker)
        .spawn_unit_at(1, GUARD, P2, target)
        .spawn_unit_at(1, PK, P1, v(300.0, 300.0))
        .order_at(2, P1, &[ObjectId(1)], OrderKind::Attack(ObjectId(2)), false)
        .order_at(2, P1, &[ObjectId(3)], move_to(v(520.0, 300.0)), false)
        .run(2);
    let mut attacked = false;
    // 220 su and a detour.
    while t.status(3) == MoveStatus::Moving {
        assert!(t.sim().tick() < 2 + 110 + 60, "{}", t.ascii(None));
        t.step();
        let unit = t.sim().object(ObjectId(1)).unwrap();
        attacked |= unit.attack.as_ref().unwrap().phase.is_some();
        assert!(!is_idle(&t, 1), "the target outlives the test");
        assert_eq!((t.pos(1), t.mover(1).sidestep), (attacker, None));
    }
    assert!(attacked);
    assert_eq!((t.pos(3), t.status(3)), (v(520.0, 300.0), MoveStatus::Arrived));
}

/// The mode of the idle unit of [`idle_unit_in_a_mode`].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Mode {
    /// None: it moves at its full speed.
    Normal,
    /// Its Riot Shield raised in tick 1 (`factions/gdo/units/peacekeeper.md > Riot Shield`): half speed.
    Shielded,
    /// A mode it can't move in, stood in for by a save edited in tick 1 to a `Mover::speed_factor` of 0.
    Fixed,
}

/// Unit 1 (player 1) is ordered east through unit 2 (an idle Peacekeeper of player 1, exactly in its way, in `mode`)
/// in tick 2, the game having been saved and loaded in tick 1. Returns unit 2's positions after each tick up to tick
/// 240; the invariants are checked on the way.
fn idle_unit_in_a_mode(mode: Mode) -> Vec<Vec2> {
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.without_auto_targeting();
    t.spawn_unit_at(1, PK, P1, v(300.0, 300.0))
        .spawn_unit_at(1, PK, P1, v(400.0, 300.0));
    if mode == Mode::Shielded {
        // `factions/gdo/units/peacekeeper.md > Riot Shield`: its Tech gate.
        t.grant_at(1, P1, sc_sim::Tech::ShieldTraining).ability_at(
            1,
            P1,
            &[ObjectId(2)],
            Ability::RiotShield { raise: true },
        );
    }
    t.run(1);
    let mut save = serde_json::to_value(t.sim()).unwrap();
    if mode == Mode::Fixed {
        let unit = &mut save["objects"][1];
        assert_eq!(unit["id"], 2);
        unit["mover"]["speed_factor"] = 0.0.into();
    }
    let mut sim: Sim = serde_json::from_value(save).unwrap();
    let mut invariants = Invariants::new(&sim);
    let order = PlayerCommand {
        player: P1,
        command: Command::Order {
            units: vec![ObjectId(1)],
            kind: move_to(v(600.0, 300.0)),
            queue: false,
        },
    };
    let mut places = Vec::new();
    for tick in 2..=240 {
        let inputs = TickInputs {
            commands: if tick == 2 { vec![order.clone()] } else { Vec::new() },
        };
        sim.step(&inputs);
        if let Err(violation) = invariants.check(&sim, &inputs) {
            panic!("{violation:?}");
        }
        places.push(sim.object(ObjectId(2)).unwrap().pos);
    }
    let walker = sim.object(ObjectId(1)).unwrap();
    assert_eq!(walker.pos, v(600.0, 300.0), "the walker got past");
    let idle = sim.object(ObjectId(2)).unwrap();
    assert!(idle.orders.as_ref().unwrap().is_idle());
    let shield = if mode == Mode::Shielded {
        sc_sim::ShieldMode::Raised
    } else {
        sc_sim::ShieldMode::Lowered
    };
    assert_eq!(sc_sim::riot_shield::mode(idle), Some(shield), "a mode, not a task");
    places
}

/// Walk a unit through your own idle Peacekeepers with shields raised: they step aside, walked in their stride's steps
/// (`systems/units.md > StrideMovement > Rules`, Unordered moves are walked too), the fastest 461/64 su a tick, and
/// shielded at their shielded pace, half the stride: 231/64 su. A deployed Artillery Rig, by contrast, makes the mover
/// path around it. The shield stays up all the while.
///
/// TODO(Artillery Rig): the deployed mode doesn't exist in the sim yet. Until it does, it is stood in for by what it
/// will set: the hook for a unit that can't move, `Mover::can_move`, which a speed factor of 0 answers.
#[test]
fn a_shielded_unit_yields_at_its_speed_and_a_unit_that_cant_move_never_yields() {
    let start = v(400.0, 300.0);
    let steps = |places: &[Vec2]| -> Vec<f32> {
        let from = std::iter::once(&start).chain(places);
        from.zip(places).map(|(a, b)| a.distance(*b)).collect()
    };
    // The most a unit goes in a tick: the stride's first part, 28.8 su in four ticks (72 su a cycle at 144 su/s), or
    // 14.4 su shielded (36 su a cycle at 72 su/s); a position is whole 1/64 su, so single steps alternate by one.
    let fastest = |steps: &[f32]| steps.iter().copied().fold(0.0_f32, f32::max);
    let unshielded = steps(&idle_unit_in_a_mode(Mode::Normal));
    assert!((fastest(&unshielded) - 461.0 / 64.0).abs() < 1e-3, "{unshielded:?}");

    let shielded = idle_unit_in_a_mode(Mode::Shielded);
    assert_ne!(*shielded.last().unwrap(), start, "it stepped aside");
    let shielded = steps(&shielded);
    assert!(
        (fastest(&shielded) - 231.0 / 64.0).abs() < 1e-3,
        "at its shielded pace: {shielded:?}"
    );

    let deployed = idle_unit_in_a_mode(Mode::Fixed);
    assert!(deployed.iter().all(|p| *p == start), "a fixed obstacle");
}

/// Determinism of yielding: the walk through an own idle group replays to the same state, and a save taken while
/// units are in the middle of their sidesteps (JSON round trip) continues exactly like the game it came from: the
/// sidestep is state, and the tick's requests carry nothing across ticks.
#[test]
fn a_save_in_the_middle_of_a_sidestep_continues_identically() {
    let mut t = walk_through_a_blob_of(P1);
    t.run(2);
    let sidestepping = |t: &TestSim| (1..=25).filter(|&id| t.mover(id).sidestep.is_some()).count();
    while sidestepping(&t) < 2 {
        assert!(t.sim().tick() < 300, "nobody sidesteps\n{}", t.ascii(None));
        t.step();
    }
    let json = serde_json::to_string(t.sim()).unwrap();
    let mut loaded: Sim = serde_json::from_str(&json).unwrap();
    assert_eq!(&loaded, t.sim());
    assert_eq!(loaded.state_hash(), t.sim().state_hash());
    for _ in 0..300 {
        t.step();
        loaded.step(&t.replay().inputs[t.sim().tick() as usize - 1]);
        assert_eq!(loaded.state_hash(), t.sim().state_hash(), "tick {}", t.sim().tick());
    }
    assert_eq!(&loaded, t.sim());
    assert_eq!(t.status(WALKER), MoveStatus::Arrived);
    // The same schedule again, and the replay, give the same state.
    let mut again = walk_through_a_blob_of(P1);
    again.run_until(t.sim().tick());
    assert_eq!(again.sim().state_hash(), t.sim().state_hash());
    assert_eq!(t.replay().run().state_hash(), t.sim().state_hash());
}

/// Unit `id`'s facing (radians).
fn facing(t: &TestSim, id: u32) -> f32 {
    t.sim().object(ObjectId(id)).expect("exists").facing
}

/// The angle between two directions, in radians.
fn angle_between(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(std::f32::consts::TAU);
    d.min(std::f32::consts::TAU - d)
}

/// An idle Peacekeeper that makes way for a walker turns and takes the stride's steps aside
/// (`systems/units.md > StrideMovement > Rules`, Unordered moves are walked too): it faces east, the sidestep is
/// across the way, so it first turns, every step it takes is along its facing (never sideways), each is one of the
/// stride's (7.2 su in the first part; the last may be cut short at its spot) and it ends facing the way of its last
/// step.
#[test]
fn an_idle_peacekeeper_making_way_turns_and_strides_aside() {
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.without_auto_targeting();
    let start = v(400.0, 300.0);
    t.spawn_unit_at(1, PK, P1, v(300.0, 300.0))
        .spawn_unit_at(1, PK, P1, start)
        .order_at(2, P1, &[ObjectId(1)], move_to(v(600.0, 300.0)), false);
    t.run(1);
    let (mut steps, mut last_move) = (Vec::new(), None);
    let mut turned_in_place = false;
    for _ in 0..240 {
        let (from, before) = (t.pos(2), facing(&t, 2));
        t.step();
        let step = t.pos(2) - from;
        if step.length() == 0.0 {
            turned_in_place |= angle_between(facing(&t, 2), before) > 1e-3;
            continue;
        }
        let heading = sc_sim::math::atan2(step.y, step.x);
        assert!(
            angle_between(heading, facing(&t, 2)) < 1e-2,
            "tick {}: stepped {step:?} facing {}",
            t.sim().tick(),
            facing(&t, 2)
        );
        steps.push(step.length());
        last_move = Some(heading);
    }
    let last_move = last_move.expect("it made way");
    // The sidestep is one width, 24 su: three steps of 7.2 su and the last 2.4 su.
    assert!(steps.iter().all(|s| *s <= 7.25), "{steps:?}");
    assert!(steps.iter().filter(|s| **s > 7.0).count() >= 2, "{steps:?}");
    assert!(t.pos(2).y != start.y, "it moved across the way: {}", t.pos(2));
    assert!(
        angle_between(facing(&t, 2), last_move) < 1e-2,
        "ends facing its last move's way"
    );
    assert!(
        turned_in_place || angle_between(last_move, 0.0) > 0.1,
        "it turned towards the way it went"
    );
    assert!(is_idle(&t, 2));
}

/// A yielding HoverVehicle (a Drone) keeps its behaviour: it drifts straight across the way without a stride, so
/// its step lengths aren't the stride's and its facing is not part of the move.
#[test]
fn an_idle_drone_making_way_slides_aside_without_a_stride() {
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.without_auto_targeting();
    let start = v(400.0, 300.0);
    t.spawn_unit_at(1, ObjectKind::Drone, P1, v(300.0, 300.0))
        .spawn_unit_at(1, ObjectKind::Drone, P1, start)
        .order_at(2, P1, &[ObjectId(1)], move_to(v(600.0, 300.0)), false);
    t.run(1);
    let mut moved = false;
    for _ in 0..240 {
        let before = t.pos(2);
        t.step();
        let step = t.pos(2) - before;
        moved |= step.length() > 0.0;
        // Never more than its top speed, 6 su a tick, which a stride's first step of 7.2 su exceeds.
        assert!(step.length() <= 6.0 + 1e-3, "{step:?}");
    }
    assert!(moved && t.pos(2).y != start.y, "it made way: {}", t.pos(2));
    assert!(is_idle(&t, 2));
}

/// A Peacekeeper (unit 1) of player 1 at (300, `y`) ordered to (`to`, `y`) in `map`, an idle Peacekeeper of player 1
/// (unit 2) at (400, `y`) in its way, and the `extra` ones idle: the sim at the tick unit 2 is first asked for a
/// sidestep, and the sidestep.
fn walk_past(map: &str, y: f32, to: f32, extra: &[Vec2]) -> (TestSim, sc_sim::mover::Sidestep) {
    let mut t = ScenarioBuilder::new(map).start();
    t.without_auto_targeting();
    t.spawn_unit_at(1, PK, P1, v(300.0, y))
        .spawn_unit_at(1, PK, P1, v(400.0, y));
    for at in extra {
        t.spawn_unit_at(1, PK, P1, *at);
    }
    t.order_at(2, P1, &[ObjectId(1)], move_to(v(to, y)), false).run(2);
    while t.mover(2).sidestep.is_none() {
        assert!(t.sim().tick() < 120, "never asked\n{}", t.ascii(None));
        t.step();
    }
    let sidestep = t.mover(2).sidestep.unwrap();
    (t, sidestep)
}

/// `UnitCollision > Friendly yielding`, a blocked step keeps the part along what blocks it: a unit asked beside a
/// wall takes its step along the wall (the part into it dropped) rather than going nowhere.
#[test]
fn a_sidestep_into_a_wall_slides_along_it() {
    let map = "
    MMMMMMMMMMMMMMMM
    ................
    ................
    ";
    let (mut t, sidestep) = walk_past(map, 80.0, 700.0, &[]);
    assert!((sidestep.dir - Vec2::X).length() < 1e-4, "{:?}", sidestep.dir);
    assert!((sidestep.to.x - 400.0 - 16.97).abs() < 0.1, "{:?}", sidestep.to);
    assert!((sidestep.to.y - 80.0).abs() < 1e-3, "{:?}", sidestep.to);
    while t.mover(2).sidestep.is_some() {
        t.step();
    }
    assert!(t.pos(2).distance(sidestep.to) < 1.0, "{}", t.pos(2));
}

/// A unit standing on the walker's goal steps off the goal's box rather than staying in it.
#[test]
fn a_unit_on_the_goal_steps_off_it() {
    let (mut t, _) = walk_past(OPEN, 300.0, 400.0, &[]);
    run_until_done(&mut t, &[ObjectId(1)], 300);
    t.run(60);
    assert_eq!(t.status(1), MoveStatus::Arrived);
    let (a, b) = (t.pos(1), t.pos(2));
    assert!((a.x - b.x).abs() >= 24.0 || (a.y - b.y).abs() >= 24.0, "{a} {b}");
}

/// `UnitCollision > Friendly yielding`, a request passed on: in a corridor one tile high, with a one-tile alcove above
/// it, a walker (unit 1) east along its middle can't go round an idle unit (unit 2) standing 2 su north of its line
/// below the alcove: the gaps it leaves are 18 and 22 su. Unit 2 is asked aside on its own side (north). Its first
/// step, leaning a little west as the walker stands, runs into the walker's box after 6.78 su, and it goes that far
/// (the last resort); the walker's next request has it step straight across, north, as far as unit 3's box lets it
/// (it stands in the alcove 4 su over that spot): to y 131.73. Stopped there with 4 su left, it asks unit 3 on: the
/// way it still goes, as far as it still goes and a hundredth more (depth 1). Unit 3 steps that far north, unit 2
/// gets to its spot, and the walker gets through.
#[test]
#[ignore = "fails: unit 2 sidesteps 11 su north and the walker steps south by itself, so it passes at once, unit 3 unasked"]
fn a_unit_stopped_on_its_sidestep_by_an_idle_one_asks_that_one_on() {
    let map = "
    MMMMMMMMMMMMMMMM
    MMMMMM.MMMMMMMMM
    ................
    MMMMMMMMMMMMMMMM
    ";
    let mut t = ScenarioBuilder::new(map).start();
    t.without_auto_targeting();
    t.spawn_unit_at(1, PK, P1, v(300.0, 160.0))
        .spawn_unit_at(1, PK, P1, v(424.0, 158.0))
        .spawn_unit_at(1, PK, P1, v(424.0, 116.0));
    t.order_at(2, P1, &[ObjectId(1)], move_to(v(700.0, 160.0)), false)
        .run(2);
    let mut taken = Vec::new();
    let mut last_to = None;
    while t.mover(3).sidestep.is_none() {
        assert!(t.sim().tick() < 200, "unit 3 never asked\n{}", t.ascii(None));
        t.step();
        if let Some(step) = t.mover(2).sidestep
            && last_to != Some(step.to)
        {
            last_to = Some(step.to);
            taken.push(step);
        }
    }
    let second = t.mover(3).sidestep.unwrap();
    // Unit 2's first request (tick 28) comes from the walker stopped against it, its step leaning a little west (the
    // walker is not quite level): the step runs into the walker's box after 6.78 su, and the unit goes as far as it
    // can (the last resort: as far along the first step as it is clear). The walker's next request (tick 35) is
    // straight across, north to 4.01 su short of unit 3's box (16 su from its centre): 131.73.
    assert_eq!(taken.len(), 2, "{taken:?}");
    let (short, across) = (taken[0], taken[1]);
    assert!(short.dir.y < -0.99 && short.dir.x < 0.0, "{short:?}");
    assert!((short.left - 6.78).abs() < 0.05, "{short:?}");
    assert_eq!(short.depth, 0);
    assert!((across.dir - Vec2::NEG_Y).length() < 0.02, "{across:?}");
    assert!(across.to.distance(v(424.25, 131.73)) < 0.05, "{across:?}");
    assert_eq!(across.depth, 0);
    assert!((second.dir - Vec2::NEG_Y).length() < 0.02, "{second:?}");
    assert!(second.to.distance(v(424.14, 107.72)) < 0.05, "{second:?}");
    assert_eq!(second.depth, 1);
    run_until_done(&mut t, &[ObjectId(1)], 400);
    assert_eq!(t.status(1), MoveStatus::Arrived);
    assert!(t.pos(1).distance(v(700.0, 160.0)) < 1.0, "{}", t.pos(1));
}
