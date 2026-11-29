//! Timings of a whole sim tick with 100 mines under a crowd of 200 units (`sc_sim::combat::mines`). Ignored by
//! default:
//!
//! ```sh
//! cargo test -p sc_sim --release --test perf mines_perf -- --ignored --nocapture
//! ```
//!
//! On a flat 64 × 32 map, player 1's 100 mines lie in a 10 × 10 block in the middle, 64 su apart. Player 1's 100
//! Peacekeepers west of them and player 2's 100 Drones east patrol to each other's side and back, through the mines and
//! each other: every mine looks for an enemy unit round it in every tick, and none sets one off (the Peacekeepers are
//! their owner's, the Drones hover). Auto-targeting is off, so that the crowd stays whole. It prints the mean, the 99th
//! percentile and the worst whole tick; the assertions are on the game, never on wall time.

use std::time::Duration;

use sc_sim::testing::ScenarioBuilder;
use sc_sim::{ObjectId, ObjectKind, OrderKind, PlayerId, SpawnAt, Tick, Vec2};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const MINES: u32 = 100;
/// Each side's units.
const CROWD: u32 = 100;
const TICKS: Tick = 2000;
const CENTRE: Vec2 = Vec2::new(2048.0, 1024.0);

/// Wall-clock time of `work`. Only this test reads a clock: it measures the sim from outside, and nothing in the
/// sim can call it (`ARCHITECTURE.md > Determinism`).
#[expect(
    clippy::disallowed_methods,
    reason = "a perf test has to read the clock; the sim itself never does"
)]
fn timed(work: impl FnOnce()) -> Duration {
    let start = std::time::Instant::now();
    work();
    start.elapsed()
}

/// `n` points of a block 10 wide, `gap` su apart, centred on `at`.
fn block(n: u32, gap: f32, at: Vec2) -> impl Iterator<Item = Vec2> {
    (0..n).map(move |i| at + (Vec2::new((i % 10) as f32, (i / 10) as f32) - Vec2::splat(4.5)) * gap)
}

#[test]
#[ignore = "prints timings; run in release with --ignored --nocapture"]
fn perf_100_mines_under_200_units() {
    let map = vec![".".repeat(64); 32].join("\n");
    let west = CENTRE - Vec2::new(1200.0, 0.0);
    let east = CENTRE + Vec2::new(1200.0, 0.0);
    let mut builder = ScenarioBuilder::new(&map);
    for at in block(MINES, 64.0, CENTRE) {
        builder = builder.spawn(ObjectKind::Mine, Some(P1), SpawnAt::Point(at));
    }
    for at in block(CROWD, 48.0, west) {
        builder = builder.spawn(ObjectKind::Peacekeeper, Some(P1), SpawnAt::Point(at));
    }
    for at in block(CROWD, 48.0, east) {
        builder = builder.spawn(ObjectKind::Drone, Some(P2), SpawnAt::Point(at));
    }
    let mut t = builder.start();
    t.without_auto_targeting();
    t.check_invariants(false);
    let ids = |from: u32| (from..from + CROWD).map(ObjectId).collect::<Vec<_>>();
    t.order_at(1, P1, &ids(MINES + 1), OrderKind::Patrol(east), false)
        .order_at(1, P2, &ids(MINES + CROWD + 1), OrderKind::Patrol(west), false);
    t.run_until(2);

    let mut times: Vec<Duration> = (0..TICKS)
        .map(|_| {
            timed(|| {
                t.step();
            })
        })
        .collect();
    let mines: Vec<_> = t.sim().objects().filter(|o| o.kind == ObjectKind::Mine).collect();
    assert_eq!(mines.len(), MINES as usize);
    assert!(mines.iter().all(|o| o.fuse.is_none()), "none set off");
    let units = t.sim().objects().filter(|o| o.kind != ObjectKind::Mine).count();
    assert_eq!(units, 2 * CROWD as usize);

    times.sort();
    let ms = |d: Duration| d.as_secs_f64() * 1e3;
    let mean = times.iter().sum::<Duration>() / TICKS;
    let p99 = times[times.len() * 99 / 100];
    println!(
        "{TICKS} ticks, {MINES} mines under {} units: mean {:.3} ms, p99 {:.3} ms, worst {:.3} ms per whole sim tick",
        2 * CROWD,
        ms(mean),
        ms(p99),
        ms(*times.last().expect("ticks"))
    );
}
