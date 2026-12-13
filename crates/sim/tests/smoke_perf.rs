//! Timings of the vision phase (5f) with smoke: four Shadebringers laying walls of smoke across the way of 200 moving
//! sight sources on a flat 128 × 128 map (`sc_sim::vision`'s smoke), to compare with `vision_perf`'s mean. Ignored by
//! default:
//!
//! ```sh
//! cargo test -p sc_sim --release --test perf smoke_perf -- --ignored --nocapture
//! ```
//!
//! Each tick the test copies the vision the sim had before the step, steps the sim, and times the copy catching up
//! with the step's smoke and objects: exactly the work of phase 5f and of the records. The assertions are on the
//! result, never on wall time.

use std::time::Duration;

use sc_sim::command::Ability;
use sc_sim::defs::PatchKind;
use sc_sim::testing::ScenarioBuilder;
use sc_sim::{Command, Faction, ObjectId, ObjectKind, OrderKind, PlayerId, Target, Vec2, Vision};

const SIDE: usize = 128;
const UNITS: u32 = 200;
const LAYERS: u32 = 4;
/// The fewest ticks the walls have to stand for, all measured.
const MEASURED: usize = 150;

/// Wall-clock time of `work`. Only this test reads a clock: it measures the sim from outside, and nothing in the
/// sim can call it (`ARCHITECTURE.md > Determinism`).
#[expect(
    clippy::disallowed_methods,
    reason = "a perf test has to read the clock; the sim itself never does"
)]
fn timed<T>(work: impl FnOnce() -> T) -> (T, Duration) {
    let start = std::time::Instant::now();
    let out = work();
    (out, start.elapsed())
}

#[test]
#[ignore = "prints timings; run in release with --ignored --nocapture"]
fn perf_smoke_four_walls_and_200_sources_on_128() {
    let map = vec![".".repeat(SIDE); SIDE].join("\n");
    let builder = ScenarioBuilder::new(&map)
        .faction(PlayerId(1), Faction::Syndicate)
        .faction(PlayerId(2), Faction::Gdo);
    let mut t = builder.start();
    t.check_invariants(false);
    t.without_auto_targeting();
    // The layers, player 1's, from id 1: north to south across the middle of the map, 1 GU apart in x.
    for k in 0..LAYERS {
        let at = Vec2::new(3000.0 + 1000.0 * k as f32, 600.0);
        t.spawn_unit_at(1, ObjectKind::Shadebringer, PlayerId(1), at);
    }
    for i in 0..UNITS / 2 {
        let offset = Vec2::new((i % 10) as f32, (i / 10) as f32) * 64.0;
        t.spawn_unit_at(
            1,
            ObjectKind::Peacekeeper,
            PlayerId(1),
            Vec2::new(600.0, 2500.0) + offset,
        );
        t.spawn_unit_at(
            1,
            ObjectKind::Peacekeeper,
            PlayerId(2),
            Vec2::new(7000.0, 2500.0) + offset,
        );
    }
    let first = LAYERS + 1;
    let (west, east): (Vec<ObjectId>, Vec<ObjectId>) = (first..first + UNITS)
        .map(ObjectId)
        .partition(|id| (id.0 - first).is_multiple_of(2));
    let to = |x: f32| OrderKind::Move(Target::Point(Vec2::new(x, 3000.0)));
    t.order_at(2, PlayerId(1), &west, to(7600.0), false)
        .order_at(2, PlayerId(2), &east, to(600.0), false);
    let layers: Vec<ObjectId> = (1..=LAYERS).map(ObjectId).collect();
    let press = Command::Ability {
        units: layers.clone(),
        ability: Ability::Cover { on: true },
    };
    t.at(2, PlayerId(1), press);
    for (k, &layer) in layers.iter().enumerate() {
        let order = Command::Order {
            units: vec![layer],
            kind: OrderKind::Move(Target::Point(Vec2::new(3000.0 + 1000.0 * k as f32, 7600.0))),
            queue: false,
        };
        t.at(2, PlayerId(1), order);
    }
    t.run(3);

    // The walls stand while the layers' tanks last (`factions/syndicate/units/shadebringer.md > Placeholder stats`):
    // the measured ticks run from the first tick they stand to the last, at most 600.
    let mut times: Vec<Duration> = Vec::new();
    let mut standing = false;
    while times.len() < 600 {
        let mut vision: Vision = t.sim().vision().clone();
        t.step();
        let ((), took) = timed(|| {
            vision.see_smoke(t.sim().patches());
            vision.update(
                t.sim().map(),
                t.sim().objects(),
                t.sim().tick(),
                &t.sim().tech_effects(),
            );
            vision.remember(t.sim().tick(), |id| t.sim().object(id));
        });
        assert!(&vision == t.sim().vision());
        if t.sim().patches().count(PatchKind::Smoke) >= 40 {
            standing = true;
            times.push(took);
        } else if standing {
            break;
        } else {
            assert!(t.sim().tick() < 200, "the walls go up");
        }
    }
    let ticks = times.len();
    assert!(
        ticks >= MEASURED,
        "the walls stand for {ticks} ticks, fewer than {MEASURED}"
    );
    times.sort();
    let ms = |d: Duration| d.as_secs_f64() * 1e3;
    let mean = times.iter().sum::<Duration>().as_secs_f64() * 1e3 / ticks as f64;
    println!(
        "{ticks} ticks with four walls of smoke ({} discs at the end) and 200 moving units: vision update and records \
         mean {mean:.3} ms, 99th percentile {:.3} ms, worst {:.3} ms",
        t.sim().patches().count(PatchKind::Smoke),
        ms(times[ticks * 99 / 100]),
        ms(times[ticks - 1])
    );
    println!("target: within 20% of vision_perf's mean");
}
