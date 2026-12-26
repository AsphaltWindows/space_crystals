//! The Colonists' one-off Low-Latency Control (`factions/colonists/structures/relay_array.md > Research > Low-Latency
//! Control`): the Observer's, the Transporter's and the Drone's accelerations, and with them their top speeds, those
//! made before it and after alike; the other player's and the other kinds' as they were. The tech is granted
//! (`TestSim::grant_at`).

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::units::per_sec;
use sc_sim::{Faction, ObjectId, ObjectKind, OrderKind, SpawnAt, Target, Tech, Tick, Vec2};

use ObjectKind::{Carrier, Drone, Observer, Transporter};

use super::{P1, P2};

/// The three kinds, with their top speeds in space units a tick (written per second) without and with it
/// (`factions/colonists/structures/relay_array.md > Research > Low-Latency Control`).
const KINDS: [(ObjectKind, f32, f32); 3] = [
    (Drone, per_sec(192.0), per_sec(230.4)),
    (Observer, per_sec(192.0), per_sec(230.4)),
    (Transporter, per_sec(160.0), per_sec(192.0)),
];
/// Where the racers start, and how far east they go.
const START_X: f32 = 100.0;
const RUN: f32 = 1600.0;

/// Player 1's and player 2's Drone, Observer and Transporter (1 to 3, then 4 to 6), each in its own lane at
/// [`START_X`], and player 1's Carrier (7) out of the way; both players Colonists, auto-targeting off.
fn racers() -> TestSim {
    let map = vec![".".repeat(80); 24].join("\n");
    let mut b = ScenarioBuilder::new(&map)
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Colonists);
    for (lane, (player, (kind, _, _))) in [P1, P2].into_iter().flat_map(|p| KINDS.map(|k| (p, k))).enumerate() {
        let at = Vec2::new(START_X, 100.0 + 110.0 * lane as f32);
        b = b.spawn(kind, Some(player), SpawnAt::Point(at));
    }
    let mut t = b
        .spawn(Carrier, Some(P1), SpawnAt::Point(Vec2::new(2200.0, 400.0)))
        .start();
    t.without_auto_targeting();
    t
}

fn top_speed(t: &TestSim, n: u32) -> f32 {
    t.sim().object(ObjectId(n)).unwrap().max_speed(t.sim().research())
}

/// The ticks each of `ids` takes from `now` to go [`RUN`] east of [`START_X`], ordered at `now`; at most 2000.
fn race(t: &mut TestSim, now: Tick, ids: &[u32]) -> Vec<u32> {
    for &n in ids {
        let y = t.sim().object(ObjectId(n)).unwrap().pos.y;
        let to = OrderKind::Move(Target::Point(Vec2::new(START_X + RUN + 100.0, y)));
        t.order_at(
            now,
            t.sim().object(ObjectId(n)).unwrap().owner.unwrap(),
            &[ObjectId(n)],
            to,
            false,
        );
    }
    t.run_until(now);
    let mut arrived = vec![None; ids.len()];
    for tick in 0..2000 {
        for (i, &n) in ids.iter().enumerate() {
            if arrived[i].is_none() && t.sim().object(ObjectId(n)).unwrap().pos.x >= START_X + RUN {
                arrived[i] = Some(tick);
            }
        }
        if arrived.iter().all(Option::is_some) {
            break;
        }
        t.step();
    }
    (arrived.into_iter().zip(ids))
        .map(|(tick, n)| tick.unwrap_or_else(|| panic!("{n} goes {RUN} su within 2000 ticks")))
        .collect()
}

/// With Low-Latency Control, player 1's Drone, Observer and Transporter, made before it, have top speeds 14.4, 14.4 and
/// 12 (per 1/16 s), and go a fixed distance about a fifth faster than player 2's, which keep 12, 12 and 10; player 1's
/// Carrier keeps its own, and a Drone made after it has the higher one.
#[test]
fn low_latency_control_raises_the_three_kinds_top_speeds_a_fifth() {
    let mut t = racers();
    t.grant_at(2, P1, Tech::LowLatencyControl);
    t.run_until(2);
    for (i, (kind, before, after)) in KINDS.into_iter().enumerate() {
        let (mine, theirs) = (i as u32 + 1, i as u32 + 4);
        assert!(
            (top_speed(&t, mine) - after).abs() < 1e-4,
            "{kind:?}: {}",
            top_speed(&t, mine)
        );
        assert!(
            (top_speed(&t, theirs) - before).abs() < 1e-4,
            "{kind:?}: {}",
            top_speed(&t, theirs)
        );
    }
    let carrier = Carrier.def().unit.as_ref().unwrap().movement.max_speed();
    assert_eq!(top_speed(&t, 7), carrier, "the Carrier");
    let ticks = race(&mut t, 3, &[1, 2, 3, 4, 5, 6]);
    for (i, (kind, _, _)) in KINDS.into_iter().enumerate() {
        let ratio = ticks[i + 3] as f32 / ticks[i] as f32;
        assert!(
            (1.15..1.22).contains(&ratio),
            "{kind:?}: {} vs {} ticks",
            ticks[i],
            ticks[i + 3]
        );
    }
    let now = t.sim().tick() + 1;
    t.spawn_unit_at(now, Drone, P1, Vec2::new(2200.0, 150.0));
    t.run_until(now);
    assert!(
        (top_speed(&t, 8) - per_sec(230.4)).abs() < 1e-4,
        "a Drone made after it"
    );
}
