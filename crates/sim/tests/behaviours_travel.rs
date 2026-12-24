//! Travelling behaviours (`systems/controls/behaviors.md`): `> MovingToObject` with Follow (and) and `>
//! AttackMovingToLocation`; and a fight under AttackMove replayed, and saved and loaded in its middle. Patrols are in
//! `behaviours_patrol.rs`.

use sc_sim::defs::{HEAVY_INFANTRY_DIAMETER, LIGHT_INFANTRY_DIAMETER};
use sc_sim::orders::Behaviour;
use sc_sim::testing::{ScenarioBuilder, TestSim};
const MAX_REPATHS: u8 = sc_sim::tuning::movement::BUILTIN.max_repaths;
const OCCUPIED_ARRIVAL_GU: f32 = sc_sim::tuning::movement::BUILTIN.occupied_arrival_gu;
const ATTACK_MOVE_LEASH_GU: f32 = sc_sim::tuning::orders::BUILTIN.attack_move_leash_gu;
const PROXIMITY_SU: f32 = sc_sim::tuning::orders::BUILTIN.proximity_su;
const REJUDGE_MOVE_SU: f32 = sc_sim::tuning::orders::BUILTIN.rejudge_move_su;
use sc_sim::{
    DebugCommand, MoveStatus, ObjectId, ObjectKind, OrderKind, PlayerId, Shape, Sim, SimEvent, SpawnAt, Target, Tick,
    TickInputs, TilePos, Vec2, gu,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const PK: ObjectKind = ObjectKind::Peacekeeper; // round, 4.5 su per frame, Range 3, Sight 7
const GUARD: ObjectKind = ObjectKind::Guard; // round, 4.5 su per frame, Range 4, Sight 7
const GUNNER: ObjectKind = ObjectKind::Gunner; // round, 4 su per frame, slower than the Guard
const PSION: ObjectKind = ObjectKind::Psion; // round, 6 su per frame, faster than the Peacekeeper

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

fn follow(n: u32) -> OrderKind {
    OrderKind::Move(Target::Object(id(n)))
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

fn gap(t: &TestSim, a: u32, b: u32) -> f32 {
    let shape = |n| Shape::of(t.sim().object(id(n)).expect("exists"));
    shape(a).gap(&shape(b))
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

fn spawn_tiles(t: &mut TestSim, tick: Tick, kind: ObjectKind, x: i32, y: i32) {
    t.debug_at(
        tick,
        DebugCommand::Spawn {
            kind,
            owner: None,
            at: SpawnAt::Tile(TilePos::new(x, y)),
            orientation: Default::default(),
        },
    );
}

/// Right-clicking an own Peacekeeper B with A selected sends A to B, to wait within ⅛ tile. When B moves, A follows
/// and keeps following until given another order. And the follow ends when B dies.
#[test]
fn a_move_to_a_unit_follows_it() {
    let mut t = ScenarioBuilder::new(&open()).start();
    t.spawn_unit_at(1, PK, P1, v(200.0, 300.0)) // A
        .spawn_unit_at(1, PK, P1, v(600.0, 300.0)) // B
        .order_at(2, P1, &[id(1)], follow(2), false);
    t.run_until(300);
    let waiting = gap(&t, 1, 2);
    // It stops in the step that brings it within proximity: at most 7.2 su, its longest.
    assert!(waiting <= PROXIMITY_SU && waiting > PROXIMITY_SU - 7.2, "{waiting}");
    assert_eq!(t.status(1), MoveStatus::Idle, "it stopped and waits");
    assert_eq!(
        current(&t, 1),
        Some(follow(2)),
        "the order doesn't complete on reaching B"
    );
    assert_eq!(pos(&t, 2), v(600.0, 300.0), "B wasn't asked to make way");

    // B walks off, around a corner; A keeps up, a few steps behind, and closes up when B stops.
    t.order_at(301, P1, &[id(2)], move_to(v(1200.0, 300.0)), false)
        .order_at(301, P1, &[id(2)], move_to(v(1200.0, 900.0)), true);
    let mut farthest = 0.0_f32;
    t.run_until(301);
    while !is_idle(&t, 2) {
        assert!(t.sim().tick() < 1600);
        t.step();
        farthest = farthest.max(gap(&t, 1, 2));
        assert_eq!(current(&t, 1), Some(follow(2)));
    }
    // As measured, 26.4 su: A walks a stride straight on (16 ticks at most) before it turns after B at the corner.
    assert!(farthest <= PROXIMITY_SU + 20.0, "A fell {farthest} su behind");
    assert_eq!(pos(&t, 2), v(1200.0, 900.0));
    t.run(20);
    assert!(gap(&t, 1, 2) <= PROXIMITY_SU);
    assert!(pos(&t, 1).distance(v(1200.0, 900.0)) < 60.0, "{}", pos(&t, 1));
    t.run(400);
    assert_eq!(
        current(&t, 1),
        Some(follow(2)),
        "still following, for as long as B lives"
    );
    assert_eq!(failed_moves(&t, 1), [] as [Tick; 0]);

    // Orders queued behind a follow wait (like a Patrol) until the follow ends: B dies.
    let next = t.sim().tick() + 1;
    t.order_at(next, P1, &[id(1)], move_to(v(1000.0, 900.0)), true)
        .debug_at(next + 10, DebugCommand::Remove { id: id(2) });
    t.run_until(next + 9);
    assert_eq!(current(&t, 1), Some(follow(2)));
    t.run_until(next + 11);
    assert_eq!(
        current(&t, 1),
        Some(move_to(v(1000.0, 900.0))),
        "the follow ended, the next order runs"
    );
}

/// A new order ends a follow.
#[test]
fn a_new_order_ends_a_follow() {
    let mut t = ScenarioBuilder::new(&open()).start();
    t.spawn_unit_at(1, GUARD, P1, v(200.0, 300.0))
        .spawn_unit_at(1, GUNNER, P1, v(260.0, 300.0))
        .order_at(2, P1, &[id(1)], follow(2), false)
        .order_at(2, P1, &[id(2)], move_to(v(1800.0, 300.0)), false)
        .order_at(100, P1, &[id(1)], OrderKind::Stop, false);
    t.run_until(99);
    // The faster Guard (4.5 su a frame to the Gunner's 4) caught up and keeps within a step or two of proximity.
    assert!(gap(&t, 1, 2) <= PROXIMITY_SU + 10.0, "{}", gap(&t, 1, 2));
    t.run_until(100);
    let stopped = pos(&t, 1);
    assert!(is_idle(&t, 1));
    t.run(100);
    assert_eq!(pos(&t, 1), stopped);
}

/// Right-clicking a crystal patch walks the unit to it, and its order completes there: within proximity, a gap of 8 su
/// to the patch's tile. The same for a Supply Delivery Station, whose own tiles block the way to its centre.
#[test]
fn a_move_to_a_static_object_completes_within_proximity() {
    let mut t = ScenarioBuilder::new(&open()).start();
    spawn_tiles(&mut t, 1, ObjectKind::CrystalPatch, 6, 4); // id 1: x 384..448, y 256..320
    spawn_tiles(&mut t, 1, ObjectKind::SupplyDeliveryStation, 6, 12); // id 2: x 384..512, y 768..896
    t.spawn_unit_at(1, PK, P1, v(200.0, 200.0))
        .spawn_unit_at(1, GUARD, P1, v(200.0, 700.0))
        .order_at(2, P1, &[id(3)], follow(1), false)
        .order_at(2, P1, &[id(4)], follow(2), false);
    t.run_until(2);
    assert_eq!((current(&t, 3), current(&t, 4)), (Some(follow(1)), Some(follow(2))));
    t.run_until(120);
    for (unit, object) in [(3, 1), (4, 2)] {
        assert!(is_idle(&t, unit), "unit {unit}'s order completed");
        let reached = gap(&t, unit, object);
        assert!(reached <= PROXIMITY_SU, "unit {unit} stopped {reached} su from it");
        assert_eq!(failed_moves(&t, unit), [] as [Tick; 0]);
    }
    let stands = (pos(&t, 3), pos(&t, 4));
    t.run(50);
    assert_eq!((pos(&t, 3), pos(&t, 4)), stands);
}

/// Right-clicking a crystal patch surrounded by idle enemy units stops the unit within 2 tiles and completes its order
/// immediately, with no re-route. (Auto-targeting is off: this is about the move.)
#[test]
fn a_static_object_behind_a_crowd_counts_as_reached_within_two_grid_units() {
    let mut t = ScenarioBuilder::new(&open()).start();
    t.without_auto_targeting();
    spawn_tiles(&mut t, 1, ObjectKind::CrystalPatch, 10, 4); // id 1: x 640..704, y 256..320
    let centre = v(672.0, 288.0);
    for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
        t.spawn_unit_at(1, GUARD, P2, centre + v(53.0 * dx as f32, 53.0 * dy as f32)); // ids 2..=9
    }
    t.spawn_unit_at(1, PK, P1, v(400.0, 288.0)) // id 10
        .order_at(2, P1, &[id(10)], follow(1), false);
    t.run_until(2);
    assert_eq!(current(&t, 10), Some(follow(1)));
    let mut completed = None;
    while completed.is_none() {
        assert!(t.sim().tick() < 600, "the order never completes\n{}", t.ascii(None));
        t.step();
        if is_idle(&t, 10) {
            completed = Some(t.sim().tick());
        }
    }
    // 94 steps (2 su each) to the ring, then stuck there for 48 ticks at most.
    let completed = completed.unwrap();
    assert!(completed <= 2 + 94 + 48 + 2, "completed in tick {completed}");
    let reached = gap(&t, 10, 1);
    assert!(
        reached > PROXIMITY_SU && reached <= gu(2.0),
        "{reached} su from the patch"
    );
    assert_eq!(t.status(10), MoveStatus::Arrived);
    assert_eq!(t.mover(10).repaths_left, MAX_REPATHS, "no re-route attempt");
    assert_eq!(failed_moves(&t, 10), [] as [Tick; 0]);
    for guard in 2..=9 {
        assert_eq!(t.status(guard), MoveStatus::Idle, "nobody moved for it");
    }
}

/// Blocked near a followed unit: stuck within `OCCUPIED_ARRIVAL_GU` (3 grid units) behind units that
/// aren't moving counts as having reached it: the follower waits there, with no re-route, and follows again when the
/// target moves on.
#[test]
fn a_follower_blocked_near_its_target_waits_without_re_routing() {
    let mut t = ScenarioBuilder::new(CORRIDOR).start();
    // In the corridor: the follower, a Guard on Hold that plugs it, and the target beyond.
    t.spawn_unit_at(1, PK, P1, v(200.0, 96.0))
        .spawn_unit_at(1, GUARD, P1, v(700.0, 96.0))
        .spawn_unit_at(1, PK, P1, v(760.0, 96.0))
        .order_at(2, P1, &[id(2)], OrderKind::Hold, false)
        .order_at(2, P1, &[id(1)], follow(3), false);
    t.run_until(400);
    // Against the Guard, where it slid round its edge to the corridor's side: both are round.
    let stopped = pos(&t, 1);
    assert!(
        stopped.x > 640.0 && stopped.x < 700.0 && gap(&t, 1, 2) < 1.0,
        "against the Guard: {stopped}"
    );
    assert_eq!(current(&t, 1), Some(follow(3)), "the follow goes on");
    assert_eq!(t.status(1), MoveStatus::Arrived, "it counts as reached");
    assert_eq!(t.mover(1).repaths_left, MAX_REPATHS);
    assert_eq!(failed_moves(&t, 1), [] as [Tick; 0]);
    assert!(gap(&t, 1, 3) > PROXIMITY_SU && gap(&t, 1, 3) <= gu(OCCUPIED_ARRIVAL_GU));
    // The target walks on down the corridor: the follower sets off again (and is blocked again).
    t.order_at(401, P1, &[id(3)], move_to(v(1500.0, 96.0)), false)
        .run_until(402);
    assert_eq!(t.status(1), MoveStatus::Moving);
}

/// Following an enemy (a Move on it) that goes out of the owner's vision: the unit stops where it is, in the next tick
/// (behaviours read the vision of the tick before). A Move never engages.
#[test]
fn a_followed_enemy_lost_in_the_fog_ends_the_follow_where_the_unit_stands() {
    let mut t = ScenarioBuilder::new(&open()).start();
    t.spawn_unit_at(1, PK, P1, v(200.0, 300.0))
        .spawn_unit_at(1, PSION, P2, v(450.0, 300.0))
        .order_at(2, P1, &[id(1)], follow(2), false)
        .order_at(2, P2, &[id(2)], move_to(v(1900.0, 300.0)), false);
    let mut lost = None;
    t.run_until(2);
    assert_eq!(current(&t, 1), Some(follow(2)));
    while !is_idle(&t, 1) {
        assert!(t.sim().tick() < 600, "the follow never ends\n{}", t.ascii(None));
        t.step();
        if lost.is_none() && !t.sim().is_visible(P1, t.sim().object(id(2)).unwrap()) {
            lost = Some((t.sim().tick() + 1, pos(&t, 1)));
        }
    }
    let (now, here) = (t.sim().tick(), pos(&t, 1));
    assert_eq!(lost, Some((now, here)), "it stops at once, right there");
    assert_eq!(t.status(1), MoveStatus::Idle);
    t.run(100);
    assert_eq!(pos(&t, 1), here, "no walk into the fog");
    assert_eq!(attack_ticks(&t, 1), [] as [Tick; 0]);
    assert!(pos(&t, 2).x > pos(&t, 1).x + gu(5.0));
}

/// The brief's an AttackMove group engaging and resuming (`> AttackMovingToLocation`): six Peacekeepers abreast
/// attack-move east. Three Agents (Range 2) hold their position on the way. The group stops for them as they come into
/// its reach, closes in to its own Range (beyond the Agents'), destroys them, and then goes on to its destinations:
/// each unit's own, by the magic box, so the group arrives in the shape it had.
#[test]
fn an_attack_move_group_engages_on_the_way_and_resumes() {
    let mut t = ScenarioBuilder::new(&open()).start();
    let starts: Vec<Vec2> = (0..6).map(|i| v(240.0, 200.0 + 40.0 * i as f32)).collect();
    for &at in &starts {
        t.spawn_unit_at(1, PK, P1, at); // ids 1..=6
    }
    for i in 0..3 {
        t.spawn_unit_at(1, ObjectKind::Agent, P2, v(1000.0, 250.0 + 50.0 * i as f32)); // ids 7..=9
    }
    let click = v(1700.0, 300.0);
    t.order_at(2, P2, &ids(7..=9), OrderKind::Hold, false).order_at(
        2,
        P1,
        &ids(1..=6),
        OrderKind::AttackMove(click),
        false,
    );
    t.run_until(2);
    assert!(matches!(behaviour(&t, 1), Some(Behaviour::AttackMove(leg)) if leg.engaged.is_none() && leg.marching));

    // They meet: everyone has a target, and nobody walks on past the Agents.
    let mut engaged_at = None;
    while (7..=9).any(|agent| exists(&t, agent)) {
        assert!(t.sim().tick() < 1800, "the Agents outlast them\n{}", t.ascii(None));
        t.step();
        let engaged = |n| matches!(behaviour(&t, n), Some(Behaviour::AttackMove(leg)) if leg.engaged.is_some());
        if engaged_at.is_none() && (1..=6).all(engaged) {
            engaged_at = Some(t.sim().tick());
        }
        for unit in 1..=6 {
            assert!(
                pos(&t, unit).x < 1000.0 - (HEAVY_INFANTRY_DIAMETER + LIGHT_INFANTRY_DIAMETER) / 2.0 - gu(2.0),
                "unit {unit} walked into the Agents' range"
            );
        }
    }
    let fight_over = t.sim().tick();
    assert!(
        engaged_at.is_some_and(|at| at < fight_over),
        "the whole group engaged: {engaged_at:?}"
    );
    let fired = (1..=6).filter(|&unit| !attack_ticks(&t, unit).is_empty()).count();
    assert!(fired >= 4, "{fired} of them got a shot in");
    assert_eq!(
        (1..=6).filter(|&unit| exists(&t, unit)).count(),
        6,
        "out of the Agents' range, nobody was lost"
    );

    // They resume, and arrive as the group they were: every unit on the click plus its offset from the group's
    // centre, (240, 300).
    t.run_until(fight_over + 1);
    assert!(matches!(behaviour(&t, 1), Some(Behaviour::AttackMove(leg)) if leg.engaged.is_none() && leg.marching));
    while (1..=6).any(|unit| !is_idle(&t, unit)) {
        assert!(
            t.sim().tick() < fight_over + 800,
            "they never arrive\n{}",
            t.ascii(None)
        );
        t.step();
    }
    // The fight shuffled them, so a unit may find its place walled in by those that arrived before it: it has then
    // arrived behind them, within `OCCUPIED_ARRIVAL_GU` (`> MovingToLocation > Occupied target location`).
    let mut exact = 0;
    for (unit, &start) in (1..=6).zip(&starts) {
        let destination = start + (click - v(240.0, 300.0));
        let off = pos(&t, unit).distance(destination);
        assert!(
            off <= gu(OCCUPIED_ARRIVAL_GU),
            "unit {unit} stopped {off} su from its place"
        );
        assert_eq!(t.status(unit), MoveStatus::Arrived);
        exact += u32::from(off == 0.0);
    }
    assert!(exact >= 4, "{exact} of 6 stand on their own place");
}

/// `> AttackMovingToLocation` 3. A Peacekeeper attack-moves east; a Peacekeeper it acquires on the way runs south, a
/// little slower than it follows. It goes after it up to its leash, 6 grid units off its route (a step past it at most;
/// and, since up to a grid unit short of it: it lets go once the way to a firing position on the Peacekeeper leaves the
/// leash, which it judges again for every grid unit the Peacekeeper runs), lets go there and walks on to its
/// destination. (`tests/attack_move_leash.rs` has the rest of, `tests/attack_move_reach.rs`.)
#[test]
fn an_attack_move_breaks_off_at_its_leash_and_goes_on() {
    let mut t = ScenarioBuilder::new(&open()).start();
    let (from, to) = (v(200.0, 200.0), v(1800.0, 200.0));
    t.spawn_unit_at(1, PK, P1, from)
        .spawn_unit_at(1, PK, P2, v(700.0, 430.0))
        .order_at(2, P1, &[id(1)], OrderKind::AttackMove(to), false)
        .order_at(160, P2, &[id(2)], move_to(v(700.0, 1500.0)), false);
    let mut farthest = 0.0_f32;
    let mut chased = false;
    t.run_until(2);
    while !is_idle(&t, 1) {
        assert!(t.sim().tick() < 1800, "it never arrives\n{}", t.ascii(None));
        t.step();
        farthest = farthest.max(pos(&t, 1).y - from.y);
        chased |= matches!(behaviour(&t, 1), Some(Behaviour::AttackMove(leg)) if leg.engaged.is_some());
    }
    assert!(chased, "it went for the Peacekeeper");
    let leash = gu(ATTACK_MOVE_LEASH_GU);
    assert!(
        farthest > leash - REJUDGE_MOVE_SU - 5.0 && farthest <= leash + 5.0,
        "it left its route by {farthest} su, within a step of the leash of {leash}"
    );
    assert_eq!(pos(&t, 1), to, "and went on to its destination");
    assert!(exists(&t, 2), "the Peacekeeper got away");
}

/// Two groups of six Peacekeepers attack-move into each other.
fn skirmish() -> TestSim {
    let mut t = ScenarioBuilder::new(&open()).seed(11).start();
    for i in 0..6 {
        let (col, row) = ((i % 2) as f32, (i / 2) as f32);
        t.spawn_unit_at(1, PK, P1, v(300.0 + 40.0 * col, 400.0 + 44.0 * row)); // ids 1, 3, .. 11
        t.spawn_unit_at(1, PK, P2, v(1300.0 - 40.0 * col, 410.0 + 44.0 * row)); // ids 2, 4, .. 12
    }
    let (west, east): (Vec<ObjectId>, Vec<ObjectId>) = (
        (1..=12).step_by(2).map(id).collect(),
        (2..=12).step_by(2).map(id).collect(),
    );
    t.order_at(2, P1, &west, OrderKind::AttackMove(v(1300.0, 444.0)), false)
        .order_at(2, P2, &east, OrderKind::AttackMove(v(300.0, 444.0)), false);
    t
}

/// The brief's replay hash plus save/load in the middle of an AttackMove fight: the fight is the same every time, a
/// replay of it reproduces it, and a save taken while shots are in the air (attacks aiming, firing and cooling down,
/// units chasing) continues exactly as the game it was taken from. The invariants hold throughout.
#[test]
fn an_attack_move_fight_replays_and_survives_a_save_in_its_middle() {
    let mut t = skirmish();
    t.run_until(280);
    // In the middle of it: both sides have taken losses or damage, and units are engaged.
    let sim = t.sim();
    let hurt = sim.objects().filter(|o| o.hp.is_some_and(|hp| hp < 50.0)).count();
    let engaged = sim
        .objects()
        .filter(|o| {
            o.attack
                .as_ref()
                .is_some_and(|a| a.target.is_some() && a.phase.is_some())
        })
        .count();
    assert!(
        hurt >= 2 && engaged >= 4,
        "{hurt} hurt, {engaged} engaged\n{}",
        t.ascii(None)
    );
    assert!(sim.objects().count() >= 6, "the fight isn't over");

    let saved = serde_json::to_string(t.sim()).unwrap();
    let mut loaded: Sim = serde_json::from_str(&saved).unwrap();
    assert_eq!(loaded.state_hash(), t.sim().state_hash());
    assert_eq!(&loaded, t.sim());
    let mut hashes = Vec::new();
    // 1200 ticks: with sight 7 and Range 3 the fight is long (the survivors are all idle well before the loop ends).
    for _ in 0..1200 {
        t.step();
        loaded.step(&TickInputs::default());
        assert_eq!(loaded.state_hash(), t.sim().state_hash(), "tick {}", t.sim().tick());
        hashes.push(t.sim().state_hash());
    }
    assert_eq!(&loaded, t.sim());
    // One side won, and its survivors went on to their destination.
    let owners: Vec<Option<PlayerId>> = t.sim().objects().map(|o| o.owner).collect();
    assert!(
        !owners.is_empty() && owners.iter().all(|&owner| owner == owners[0]),
        "{owners:?}"
    );
    assert!(t.sim().objects().all(|o| o.orders.as_ref().unwrap().is_idle()));

    // The same again from the start, and from the recorded replay.
    let mut again = skirmish();
    again.run_until(280 + 1200);
    assert_eq!(again.sim().state_hash(), t.sim().state_hash());
    let replay = t.replay().clone();
    let json = serde_json::to_string(&replay).unwrap();
    let replayed: sc_sim::Replay = serde_json::from_str(&json).unwrap();
    assert_eq!(replayed.run().state_hash(), t.sim().state_hash());
    assert_eq!(hashes.len(), 1200);
}
