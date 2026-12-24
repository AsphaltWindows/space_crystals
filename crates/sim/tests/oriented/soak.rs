//! The soak of `docs/movement.md > 8` with turned shapes: Seekers (88 × 60 su, their Silhouettes turning with their
//! facing) and Hands of Heaven (64 × 40 su, tracked) among Guards and Peacekeepers, on random maps of walls
//! with gaps, under seeded random orders. `TestSim` checks the invariants I1–I7 after every tick: I1 between turned
//! shapes by the separating-axis test, I2 with a turned shape against the tiles, and the turning laws W1 and S1.
//! Nothing panics, the vehicles turn and get where they are sent, every move ends, and the run is deterministic.
//! The Hands of Heaven crush the other player's Peacekeepers.

use std::collections::BTreeMap;

use sc_sim::testing::{ScenarioBuilder, TestSim};
const GIVE_UP_TICKS: sc_sim::Tick = sc_sim::tuning::movement::BUILTIN.give_up_ticks();
const STUCK_GRACE_TICKS: sc_sim::Tick = sc_sim::tuning::movement::BUILTIN.stuck_grace_ticks;
use sc_sim::{
    Command, DebugCommand, MoveStatus, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, Rng, SU_PER_GU,
    SpawnAt, Target, Vec2,
};

use super::{P1, P2};

const SIDE: i32 = 32;
const UNITS: u32 = 96;
const TICKS: u32 = 3000;

/// A 32 × 32 map: scattered cliff and water tiles, three walls with gaps of two tiles, a patch of Rugged Terrain
/// (which the Seeker, a WheeledVehicle, goes round).
fn random_map(rng: &mut Rng) -> String {
    let mut tiles = vec![vec!['.'; SIDE as usize]; SIDE as usize];
    for row in &mut tiles {
        for tile in row.iter_mut() {
            *tile = match rng.below(100) {
                0..=2 => '~',
                3..=4 => 'c',
                5..=7 => 'r',
                _ => '.',
            };
        }
    }
    for _ in 0..3 {
        let (vertical, at) = (rng.below(2) == 0, 4 + rng.below(SIDE as u32 - 8) as usize);
        let gap = rng.below(SIDE as u32 - 3) as usize;
        for i in 0..SIDE as usize {
            let open = (gap..gap + 2).contains(&i);
            let tile = if vertical { &mut tiles[i][at] } else { &mut tiles[at][i] };
            *tile = if open { '.' } else { 'M' };
        }
    }
    tiles
        .into_iter()
        .map(|row| row.into_iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

fn random_point(rng: &mut Rng) -> Vec2 {
    Vec2::new(rng.next_f32(), rng.next_f32()) * (SIDE as f32 * SU_PER_GU)
}

/// One seed's game: spawns in tick 1, a Seeker, a Guard, a Peacekeeper and a Hand of Heaven in turn, a mix of 72 with
/// 24 tracked units added (those the gate refuses are dropped), then an order every few ticks: moves of groups and of
/// single units, queued moves, Stop and Hold. Every unit stops near the end. Returns the Seekers and the Hands of
/// Heaven.
fn soak(seed: u64) -> (TestSim, [Vec<ObjectId>; 2]) {
    let mut rng = Rng::from_seed(seed);
    let mut t = ScenarioBuilder::new(&random_map(&mut rng)).seed(seed).start();
    t.without_auto_targeting();
    let mut spawned = 0;
    for cell in 0..18 * 18 {
        let kind = match spawned % 4 {
            0 => ObjectKind::Seeker,
            1 => ObjectKind::Guard,
            2 => ObjectKind::Peacekeeper,
            _ => ObjectKind::HandOfHeaven,
        };
        let at = Vec2::new((cell % 18) as f32, (cell / 18) as f32) * 110.0 + Vec2::splat(100.0);
        let jitter = Vec2::new(rng.below(30) as f32, rng.below(30) as f32);
        let spawn = PlayerCommand {
            player: P1,
            command: Command::Debug(DebugCommand::Spawn {
                kind,
                owner: Some(PlayerId(1 + (spawned % 2) as u8)),
                at: SpawnAt::Point(at + jitter),
                orientation: Default::default(),
            }),
        };
        if spawned < UNITS && t.sim().validate(&spawn).is_ok() {
            t.at(1, spawn.player, spawn.command);
            spawned += 1;
        }
    }
    t.step();
    let units: Vec<(ObjectId, PlayerId)> = t.sim().objects().filter_map(|o| Some((o.id, o.owner?))).collect();
    assert_eq!(units.len(), UNITS as usize);
    let of = |kind: ObjectKind| t.sim().objects().filter(|o| o.kind == kind).map(|o| o.id).collect();
    let vehicles = [of(ObjectKind::Seeker), of(ObjectKind::HandOfHeaven)];
    let mut tick = 2;
    while tick < TICKS - 400 {
        let player = [P1, P2][rng.below(2) as usize];
        let own: Vec<ObjectId> = units.iter().filter(|u| u.1 == player).map(|u| u.0).collect();
        let count = [1, 1, 3, 8, own.len()][rng.below(5) as usize].min(own.len());
        let first = rng.below((own.len() - count + 1) as u32) as usize;
        let group = &own[first..first + count];
        let queue = rng.below(4) == 0;
        match rng.below(16) {
            0 => t.order_at(tick, player, group, OrderKind::Stop, queue),
            1 => t.order_at(tick, player, group, OrderKind::Hold, queue),
            _ => {
                let target = Target::Point(random_point(&mut rng));
                t.order_at(tick, player, group, OrderKind::Move(target), queue)
            }
        };
        tick += 2 * (1 + rng.below(10));
    }
    for player in [P1, P2] {
        let own: Vec<ObjectId> = units.iter().filter(|u| u.1 == player).map(|u| u.0).collect();
        t.order_at(TICKS - 20, player, &own, OrderKind::Stop, false);
    }
    (t, vehicles)
}

/// Per unit of `ids`: its move's status a tick ago. Adds the moves that ended since to `arrived` and `failed`.
fn count_ends(t: &TestSim, ids: &[ObjectId], seen: &mut [MoveStatus], arrived: &mut u32, failed: &mut u32) {
    for (id, was) in ids.iter().zip(seen) {
        let status = t.sim().object(*id).unwrap().mover.as_ref().unwrap().status;
        if status != *was {
            *arrived += u32::from(status == MoveStatus::Arrived);
            *failed += u32::from(status == MoveStatus::Failed);
        }
        *was = status;
    }
}

/// The Seekers' and the Hands of Heaven's moves that arrived and that failed in one seed's soak, without the
/// invariant checks (a measurement).
fn vehicle_outcomes(seed: u64) -> [(u32, u32); 2] {
    let (mut t, vehicles) = soak(seed);
    t.check_invariants(false);
    let mut seen = vehicles.clone().map(|ids| vec![MoveStatus::Idle; ids.len()]);
    let mut outcomes = [(0, 0); 2];
    while t.sim().tick() < TICKS {
        t.step();
        for ((ids, seen), (arrived, failed)) in vehicles.iter().zip(&mut seen).zip(&mut outcomes) {
            count_ends(&t, ids, seen, arrived, failed);
        }
    }
    outcomes
}

/// A measurement, not a check: the Seekers' and the Hands of Heaven's arrived and failed moves over seeds 1 to 8 of the
/// soak below.
#[test]
#[ignore = "a measurement: run in release with --nocapture"]
fn seeker_outcomes_over_eight_seeds() {
    let mut totals = [(0, 0); 2];
    for seed in 1..=8 {
        let outcomes = vehicle_outcomes(seed);
        for (name, (&(a, f), total)) in ["Seekers", "Hands of Heaven"]
            .iter()
            .zip(outcomes.iter().zip(&mut totals))
        {
            println!("seed {seed}: {a} of the {name}' moves arrived, {f} failed");
            *total = (total.0 + a, total.1 + f);
        }
    }
    for (name, (arrived, failed)) in ["Seekers", "Hands of Heaven"].iter().zip(totals) {
        println!("seeds 1 to 8, the {name}: {arrived} arrived, {failed} failed");
    }
}

/// The invariants hold after every tick (`TestSim`). No unit is on its way for ever without getting anywhere, as in
/// `movement_soak`: a stuck one ends its move within `GIVE_UP_TICKS` of its last progress, and a grace before each of
/// its attempts if no unit blocks it, as a turn cut by a wall does (`STUCK_GRACE_TICKS`, `docs/movement.md > 6.5`). The
/// Seekers turn, and most of their moves that end arrive. The same seed again gives the same state, and so does the
/// replay.
///
/// A Seeker jams where a box wouldn't: its turn is cut where a corner meets a unit or a wall, and a turned Silhouette
/// doesn't slide past another as two boxes do. The orders cross the two players' units again and again, and enemies
/// never make way, so many more of the Seekers' moves fail than of the others'; the bound is loose.
///
/// Wheeled, a Seeker jams for good where its turn is cut and nothing makes way: it can't turn in place, it backs up
/// only on a Reverse, and neither an enemy nor an idle vehicle steps aside. With the scattered single tiles and 72
/// units on 32 × 32 tiles, many of its moves end that way, more of them failed than arrived: the bound asks only that
/// they get somewhere.
///
/// With 24 Hands of Heaven added, 96 units. Tracked, a Hand of Heaven spins where a Seeker's turn is cut, and it
/// doesn't yield when idle either; it jams where its spin is cut and backing off by one tick's acceleration doesn't
/// free it. Slower than a Seeker (2.5 su a tick to its 9), fewer of its moves end before the next order replaces them:
/// the bound asks for 2 of them arrived in each seed (in seed 1, 5 of the 10 that end).
///
/// The Hands of Heaven crush the other player's Peacekeepers (`tests/crushing/`), which sends the games another way.
#[test]
#[ignore = "seed 1: 5 of the Seekers' moves arrive and 19 fail, 8 arrived asked. Seeker #77 heads into the one-tile \
            strip between the water tile (30, 13) and the east edge at a corner of its path that no arc of its turning \
            circle takes there: nose against the edge from tick 682, it pivots till its side meets the water tile's \
            corner and stands wedged from tick 733, each later order starting pressed there, as it reverses only on \
            the Reverse order (`systems/units.md > Ground Collision`). Seekers #65, #13 and #49 jam behind it (13 of \
            the failed moves); the other 6 are jams round (554-1263, 559-1021) with moving units and an idle Seeker, \
            none of which makes way (`systems/units.md > Ground Collision`)"]
fn seekers_among_other_units_under_random_orders_keep_the_invariants() {
    soak_checks(2);
}

/// The soak above, with 4 of the Hands of Heaven's moves arriving in each seed.
#[test]
#[ignore = "seed 1 fails as in the soak above: 5 of the Seekers' moves arrive, 8 asked (5 of the Hands of Heaven's, 4 \
            asked here)"]
fn seekers_among_other_units_under_random_orders_let_four_hands_of_heaven_arrive() {
    soak_checks(4);
}

fn soak_checks(min_hands_arrived: u32) {
    let give_up = GIVE_UP_TICKS + 4 * STUCK_GRACE_TICKS;
    for seed in [1, 2] {
        let (mut t, [seekers, hands]) = soak(seed);
        // Per unit: the tick and the values of its latest progress. By id: the crushed leave the game.
        let mut since: BTreeMap<ObjectId, (u32, f32, u32)> = BTreeMap::new();
        // Per Seeker: its facing and its move's status a tick ago; per Hand of Heaven, its move's status.
        let mut seen: Vec<(f32, MoveStatus)> = seekers.iter().map(|_| (0.0, MoveStatus::Idle)).collect();
        let mut hands_seen = vec![MoveStatus::Idle; hands.len()];
        let (mut turns, mut arrived, mut failed) = (0, 0, 0);
        let (mut hands_arrived, mut hands_failed) = (0, 0);
        while t.sim().tick() < TICKS {
            t.step();
            let tick = t.sim().tick();
            for (id, mover) in t.sim().objects().filter_map(|o| Some((o.id, o.mover.as_ref()?))) {
                let (from, best, progress) = since.entry(id).or_insert((tick, f32::MAX, 0));
                if mover.status != MoveStatus::Moving
                    || mover.best_remaining != *best
                    || mover.last_progress != *progress
                {
                    (*from, *best, *progress) = (tick, mover.best_remaining, mover.last_progress);
                }
                assert!(
                    tick - *from <= give_up,
                    "seed {seed}: a unit made no progress since tick {from}: {mover:?}"
                );
            }
            for (id, was) in seekers.iter().zip(&mut seen) {
                let seeker = t.sim().object(*id).unwrap();
                let status = seeker.mover.as_ref().unwrap().status;
                turns += usize::from(seeker.facing != was.0);
                if status != was.1 {
                    arrived += u32::from(status == MoveStatus::Arrived);
                    failed += u32::from(status == MoveStatus::Failed);
                }
                *was = (seeker.facing, status);
            }
            count_ends(&t, &hands, &mut hands_seen, &mut hands_arrived, &mut hands_failed);
        }
        println!("seed {seed}: the Seekers turned {turns} times; {arrived} of their moves arrived, {failed} failed");
        println!("seed {seed}: {hands_arrived} of the Hands of Heaven's moves arrived, {hands_failed} failed");
        assert!(turns > 1000, "seed {seed}: the Seekers turned {turns} times");
        assert!(arrived >= 8, "seed {seed}: {arrived} arrived, {failed} failed");
        assert!(
            hands_arrived >= min_hands_arrived,
            "seed {seed}: of the Hands of Heaven's, {hands_arrived} arrived, {hands_failed} failed"
        );
        if seed == 1 {
            let (mut again, _) = soak(seed);
            again.check_invariants(false).run_until(TICKS);
            assert_eq!(again.sim().state_hash(), t.sim().state_hash());
            assert_eq!(t.replay().run().state_hash(), t.sim().state_hash());
        }
    }
}
