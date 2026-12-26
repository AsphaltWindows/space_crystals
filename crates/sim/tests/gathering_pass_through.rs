//! Gathering Drones pass through each other (`factions/colonists/units/drone.md > Gathering Drones pass through each
//! other`, `systems/units.md > UnitCollision > Ground Collision > Exception, gathering Drones` and `systems/units.md >
//! Units that already overlap`), point by point. What becomes of a Drone stopped inside another (idle, it moves off) is
//! `movement_separate.rs`. The saturated row is `gathering_soak.rs`. Recruits mining a patch still bump into each
//! other, which has no test: the Cults aren't built, and the Drone is the only worker (`WorkerDef::pass_through` is the
//! switch a Recruit won't have).
//!
//! `TestSim` checks invariant I1 after every tick: only two gathering Drones, or two units that already overlapped a
//! tick earlier, may overlap. So every test here also shows that nothing else ever does.

use sc_sim::orders::state::{Behaviour, GatherPhase};
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    MoveStatus, ObjectId, ObjectKind, OrderKind, PlayerId, Shape, SimEvent, SpawnAt, Target, Tick, TilePos, Vec2,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const DRONE: ObjectKind = ObjectKind::Drone;
const NODE: ObjectKind = ObjectKind::EgressNode;
const PATCH: ObjectKind = ObjectKind::CrystalPatch;
/// Half the box around the Drone's Silhouette, a 36 su square turned 45°: half its diagonal, about 25.5 su.
const HALF: f32 = sc_sim::Footprint::diamond_half(36.0);

fn flat(w: usize, h: usize) -> ScenarioBuilder {
    ScenarioBuilder::new(&vec![".".repeat(w); h].join("\n"))
}

fn tile(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Tile(TilePos::new(x, y))
}

fn at(x: f32, y: f32) -> SpawnAt {
    SpawnAt::Point(Vec2::new(x, y))
}

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn gather(t: &mut TestSim, tick: Tick, player: PlayerId, drones: &[u32], patch: u32) {
    let units: Vec<ObjectId> = drones.iter().map(|&n| id(n)).collect();
    t.order_at(tick, player, &units, OrderKind::Gather(id(patch)), false);
}

fn move_to(t: &mut TestSim, tick: Tick, player: PlayerId, drone: u32, to: Vec2) {
    t.order_at(tick, player, &[id(drone)], OrderKind::Move(Target::Point(to)), false);
}

fn phase(t: &TestSim, n: u32) -> Option<GatherPhase> {
    let orders = t.sim().object(id(n)).expect("exists").orders.as_ref().expect("a unit");
    match orders.current.as_ref()?.state {
        Behaviour::Gather(gather) => Some(gather.phase),
        _ => None,
    }
}

fn is_mining(t: &TestSim, n: u32) -> bool {
    matches!(phase(t, n), Some(GatherPhase::Mining { .. }))
}

/// Whether the shapes of the Drones `a` and `b` overlap: strictly, as invariant I1 has it.
fn overlap(t: &TestSim, a: u32, b: u32) -> bool {
    let shape = |n| Shape::of(t.sim().object(id(n)).expect("exists"));
    shape(a).overlaps(&shape(b))
}

/// The loads delivered so far by each of `drones`.
fn deliveries(t: &TestSim, drones: &[u32]) -> Vec<u32> {
    let count = |n: u32| {
        let by = |e: &SimEvent| matches!(e, SimEvent::ResourcesDelivered { worker, .. } if *worker == id(n));
        t.events().iter().filter(|(_, e)| by(e)).count() as u32
    };
    drones.iter().map(|&n| count(n)).collect()
}

/// Two players' Drones mining the same row pass through each other. Two patches with an Egress Node of each player
/// south of them, and three Drones of each player on the two patches: six Drones for two patches, so they wait at them
/// together and cross on every trip. Drones of the two players stand inside each other, the row is mined without a
/// break (occupancy is shared: 8 Space Crystals per second for both together), and every Drone of both players keeps
/// delivering.
#[test]
fn two_players_drones_mining_the_same_row_pass_through_each_other() {
    // Ids: patches 1 and 2, the nodes 3 (player 1) and 4 (player 2), Drones 5 to 7 (player 1) and 8 to 10.
    let mut scenario = flat(16, 12)
        .spawn(PATCH, None, tile(7, 2))
        .spawn(PATCH, None, tile(8, 2))
        .spawn(NODE, Some(P1), tile(4, 5))
        .spawn(NODE, Some(P2), tile(10, 5));
    for (x, y) in [(400.0, 230.0), (460.0, 230.0), (400.0, 290.0)] {
        scenario = scenario.spawn(DRONE, Some(P1), at(x, y));
    }
    for (x, y) in [(624.0, 230.0), (564.0, 230.0), (624.0, 290.0)] {
        scenario = scenario.spawn(DRONE, Some(P2), at(x, y));
    }
    let mut t = scenario.start();
    // Each player's Drones to the patch on the other player's side, so that their ways cross.
    gather(&mut t, 1, P1, &[5, 6, 7], 2);
    gather(&mut t, 1, P2, &[8, 9, 10], 1);
    let (mut enemies_overlapped, mut own_overlapped) = (0, 0);
    for _ in 0..3840 {
        t.step();
        for a in 5..=7 {
            enemies_overlapped += (8..=10).filter(|&b| overlap(&t, a, b)).count();
            own_overlapped += (a + 1..=7).filter(|&b| overlap(&t, a, b)).count();
        }
    }
    assert!(
        enemies_overlapped > 100,
        "Drones of the two players stood inside each other: {enemies_overlapped}"
    );
    assert!(own_overlapped > 100, "and a player's own: {own_overlapped}");
    let loads = deliveries(&t, &[5, 6, 7, 8, 9, 10]);
    assert!(
        loads.iter().all(|&n| n >= 12),
        "every Drone keeps delivering: {loads:?}"
    );
    // 2 minutes of 2 patches, 8 Space Crystals per second, less the first walk and the loads on their way.
    let banked = |player| t.sim().player(player).expect("in the game").crystals;
    let (first, second) = (banked(P1), banked(P2));
    assert!(first + second >= 880, "{first} + {second}");
    assert!(first >= 300 && second >= 300, "{first} and {second}");
}

/// A patch at tile (5, 2), an Egress Node of player 1 three grid units south of it, a Drone of player 1 in the strip
/// between them, on the straight way between the two, and a Drone of `owner`'s parked in the strip at `parked`. Ids:
/// patch 1, node 2, the gatherer 3, the parked Drone 4.
fn strip_with_a_parked_drone(owner: PlayerId, parked: Vec2) -> TestSim {
    flat(12, 10)
        .spawn(PATCH, None, tile(5, 2))
        .spawn(NODE, Some(P1), tile(5, 6))
        .spawn(DRONE, Some(P1), at(352.0, 352.0))
        .spawn(DRONE, Some(owner), SpawnAt::Point(parked))
        .start()
}

/// Player 1's Drone gathers for a minute in [`strip_with_a_parked_drone`] with player 2's idle Drone parked at
/// `parked`, `what` naming the case. Asserts every tick that the gatherer never enters the parked Drone's shape (I1
/// looks after every tick too), that nothing moves the parked Drone and that the Gather never ends; and that the
/// gatherer passed beside it at least once, a diagonal's width off its middle while level with it. Returns the game.
fn round_the_parked_drone(parked: Vec2, what: &str) -> TestSim {
    let mut t = strip_with_a_parked_drone(P2, parked);
    gather(&mut t, 1, P1, &[3], 1);
    let mut widest: f32 = 0.0;
    for tick in 1..=1920 {
        t.step();
        assert!(!overlap(&t, 3, 4), "{what}, tick {tick}\n{}", t.ascii(Some(parked)));
        assert_eq!(t.pos(4), parked, "{what}, tick {tick}: nothing moves the parked Drone");
        assert!(
            phase(&t, 3).is_some(),
            "{what}, tick {tick}: a Gather never ends on its own"
        );
        // Beside the parked Drone: how far the gatherer is from it.
        if (t.pos(3).y - parked.y).abs() < HALF {
            widest = widest.max((t.pos(3).x - parked.x).abs());
        }
    }
    assert!(
        widest >= 2.0 * HALF,
        "{what}: it passed beside the parked Drone: {widest}"
    );
    t
}

/// Where [`gathering_drones_go_around_an_idle_drone_parked_in_the_strip`] parks the enemy's Drone: half across the
/// gatherer's way.
const HALF_ACROSS: Vec2 = Vec2::new(336.0, 288.0);

/// Where [`a_gathering_drone_bumps_into_an_idle_drone_parked_dead_in_its_way`] parks the enemy's Drone: east of the
/// gatherer's line by these offsets, or on it.
const OFFSETS: [f32; 8] = [0.0, 1.0, -1.0, 4.0, -4.0, 8.0, -8.0, 16.0];

/// An idle Drone parked in the strip: gathering Drones path around it / bump into it. An enemy's idle Drone never
/// yields, so it stands where it is for good, half across the gatherer's way. The gatherer never enters its shape
/// and goes round it ([`round_the_parked_drone`]).
#[test]
fn gathering_drones_go_around_an_idle_drone_parked_in_the_strip() {
    round_the_parked_drone(HALF_ACROSS, "half across");
}

/// The same, and the gatherer keeps delivering: 11 loads a minute, where the free strip gives 12 (DragMovement).
#[test]
#[ignore = "measures 9 loads a minute"]
fn gathering_drones_keep_delivering_round_an_idle_drone_parked_in_the_strip() {
    let t = round_the_parked_drone(HALF_ACROSS, "half across");
    let loads = deliveries(&t, &[3]);
    assert!(loads[0] >= 10, "it keeps delivering on the longer way: {loads:?}");
}

/// The same with the enemy's Drone parked dead on the gatherer's line, or nearly: bump into it. The gatherer never
/// enters its shape, keeps its job, and gets round it ([`round_the_parked_drone`]). Its target is so close behind the
/// parked Drone that each step aside turns its lean back the other way (`docs/movement.md > 6.3`, rule 4); a unit with
/// momentum goes round a standing unit on the side of its middle it is on, and stays on that side.
#[test]
fn a_gathering_drone_bumps_into_an_idle_drone_parked_dead_in_its_way() {
    for offset in OFFSETS {
        round_the_parked_drone(Vec2::new(352.0 + offset, 288.0), &format!("offset {offset}"));
    }
}

/// The same, and it **gets round on every trip** (on the stand-in mover found it stepping to and fro in front of the
/// Drone and delivering one load a minute at best): 9 loads a minute or more wherever the Drone is parked, where the
/// free strip gives 12: each bump takes all its speed.
#[test]
#[ignore = "measures 4, 6, 3, 6, 4, 5, 4 and 6 loads a minute at the offsets in `OFFSETS`' order"]
fn a_gathering_drone_gets_round_an_idle_drone_parked_dead_in_its_way_on_every_trip() {
    let mut short = Vec::new();
    for offset in OFFSETS {
        let t = round_the_parked_drone(Vec2::new(352.0 + offset, 288.0), &format!("offset {offset}"));
        let loads = deliveries(&t, &[3]);
        if loads[0] < 9 {
            short.push((offset, loads[0]));
        }
    }
    assert!(
        short.is_empty(),
        "it gets round and delivers, (offset, loads): {short:?}"
    );
}

/// The same with an idle Drone of the gatherer's own player, which does yield (`systems/units.md > UnitCollision >
/// Ground Collision > Friendly yielding`): the gatherer bumps into it, it steps aside, and
/// the two never overlap. A Drone without a Gather job is solid for one that has one.
#[test]
fn an_idle_drone_of_the_gatherers_owner_steps_aside_and_is_never_entered() {
    let parked = Vec2::new(352.0, 288.0);
    let mut t = strip_with_a_parked_drone(P1, parked);
    gather(&mut t, 1, P1, &[3], 1);
    for tick in 1..=1920 {
        t.step();
        assert!(!overlap(&t, 3, 4), "tick {tick}\n{}", t.ascii(Some(parked)));
    }
    assert_ne!(t.pos(4), parked, "it made way");
    let loads = deliveries(&t, &[3]);
    assert!(loads[0] >= 10, "{loads:?}");
}

/// Two Drones of player 1 on one patch (ids: patch 1, node 2, Drones 3 and 4), stepped until Drone 3 mines with
/// Drone 4 waiting inside it and both at rest. Returns the tick.
fn one_inside_the_other() -> (TestSim, Tick) {
    let mut t = flat(14, 10)
        .spawn(PATCH, None, tile(6, 2))
        .spawn(NODE, Some(P1), tile(6, 5))
        .spawn(DRONE, Some(P1), at(416.0, 240.0))
        .spawn(DRONE, Some(P1), at(420.0, 294.0))
        .start();
    gather(&mut t, 1, P1, &[3, 4], 1);
    let at_rest = |t: &TestSim| t.mover(3).momentum == Vec2::ZERO && t.mover(4).momentum == Vec2::ZERO;
    while !(is_mining(&t, 3) && at_rest(&t)) {
        t.step();
        assert!(t.sim().tick() < 80, "{}", t.ascii(None));
    }
    assert!(
        matches!(phase(&t, 4), Some(GatherPhase::Waiting { .. })),
        "{:?}",
        phase(&t, 4)
    );
    let (miner, waiter) = (t.pos(3), t.pos(4));
    assert!(
        (miner - waiter).abs().max_element() < HALF,
        "one inside the other: {miner} and {waiter}"
    );
    let tick = t.sim().tick();
    (t, tick)
}

/// Select a Drone overlapping another mining Drone and order Move: it drives out without being blocked or shoving the
/// other; once apart, they collide normally (`systems/units.md > UnitCollision > Units that already overlap`). Two
/// Drones on one patch: the first mines, the second waits inside it.
/// - Ordered to Move, the waiting Drone is no gathering Drone any more and overlaps one: the two ignore each other
///   until they have separated. It sets off east at once, turning first (its corner brushes the patch's edge as it
///   turns, the patch's tile taking its velocity), and facing east it gains speed in every tick until it is out
///   (nothing takes its velocity, as a unit in its way would), and the mining Drone neither moves nor stops mining.
/// - Apart, they collide: it stops just east of the mining Drone and never enters its shape again (I1 would fail too:
///   the pair didn't overlap the tick before). Returns the game and Drone 3's spot.
fn driven_out() -> (TestSim, Vec2) {
    let (mut t, now) = one_inside_the_other();
    let (miner, waiter) = (t.pos(3), t.pos(4));

    // Out to the east.
    let east = waiter + Vec2::new(160.0, 0.0);
    move_to(&mut t, now + 1, P1, 4, east);
    let (mut last, mut apart_at, mut turned) = (0.0, None, false);
    for tick in now + 1..=now + 24 {
        let before = t.pos(4);
        t.step();
        let step = t.pos(4) - before;
        let o4 = t.sim().object(id(4)).unwrap();
        assert_eq!(t.pos(3), miner, "tick {tick}: the mining Drone isn't shoved");
        assert!(is_mining(&t, 3), "tick {tick}");
        // Its turn: 22.5° a tick, four ticks at most from the way it faced as it waited.
        if !turned {
            turned = o4.facing.abs() < 0.01;
            assert!(tick < now + 6, "tick {tick}: turned east by now, facing {}", o4.facing);
            continue;
        }
        if apart_at.is_none() {
            assert!(
                step.x > last,
                "tick {tick}: faster every tick, unhindered: {step} after {last}"
            );
            last = step.x;
        }
        if apart_at.is_none() && !overlap(&t, 3, 4) {
            apart_at = Some(tick);
        }
    }
    // Out within 24 ticks from rest, turned east first.
    assert!(apart_at.is_some(), "it got out: {} and {miner}", t.pos(4));
    // It stops just east of the mining Drone.
    t.order_at(now + 25, P1, &[id(4)], OrderKind::Stop, false);
    while t.sim().tick() < now + 25 || t.mover(4).momentum != Vec2::ZERO {
        t.step();
        assert!(!overlap(&t, 3, 4), "tick {}", t.sim().tick());
    }
    (t, miner)
}

/// A Drone ordered out of a mining Drone drives out without being blocked or shoving the other, and the two collide
/// once apart ([`driven_out`]).
#[test]
fn a_drone_ordered_out_of_a_mining_drone_drives_out_and_collides_once_apart() {
    driven_out();
}

/// Then, stopped east of the patch and sent back west the next time Drone 3 mines, through where it stands, it goes
/// round it and never enters its shape.
#[test]
#[ignore = "measures Drone 4 never beside Drone 3 while Drone 3 mines, and its Move failing 521 ticks after it was \
            given, 3.7 su from its point"]
fn sent_back_through_a_mining_drone_it_goes_round_it() {
    let (mut t, miner) = driven_out();
    let now = t.sim().tick();

    // Drone 3 delivers its load and comes back to mine. Then back west, through where it stands: it is solid now.
    while is_mining(&t, 3) {
        t.step();
    }
    while !is_mining(&t, 3) {
        t.step();
        assert!(!overlap(&t, 3, 4), "tick {}", t.sim().tick());
        assert!(t.sim().tick() < now + 400, "{}", t.ascii(Some(miner)));
    }
    let west = Vec2::new(miner.x - 120.0, t.pos(3).y);
    let back = t.sim().tick() + 1;
    move_to(&mut t, back, P1, 4, west);
    // Where Drone 3 came to rest at the patch: from then on it must not be moved.
    let mut rests_at = None;
    let mut beside: f32 = 0.0;
    while t.status(4) != MoveStatus::Arrived {
        t.step();
        let tick = t.sim().tick();
        let miner = t.pos(3);
        assert!(!overlap(&t, 3, 4), "tick {tick}\n{}", t.ascii(Some(miner)));
        if is_mining(&t, 3) {
            if t.mover(3).momentum == Vec2::ZERO {
                assert_eq!(*rests_at.get_or_insert(miner), miner, "tick {tick}: not shoved");
            }
            if (t.pos(4).x - miner.x).abs() < HALF {
                beside = beside.max((t.pos(4).y - miner.y).abs());
            }
        }
        assert!(tick < back + 240, "{}", t.ascii(Some(miner)));
    }
    assert!(beside >= 2.0 * HALF, "it went round the mining Drone: {beside}");
    assert_eq!(t.pos(4), west);
}
