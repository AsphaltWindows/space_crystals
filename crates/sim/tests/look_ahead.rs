//! The approach look-ahead (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, Approach
//! look-ahead): a vehicle closing on a target that isn't moving away starts its stop in the tick from which, at the
//! velocities both have, two ticks more would bring it into Range, and brakes on to a stop. Infantry stop the
//! moment the target is in Range. A vehicle after a fleeing target keeps Pursuit braking (`orders::tests::pursuit`).
//!
//! Player 2 is the GDO, its empty Bunker (2) on tiles (24, 8) to (25, 9), its west face at x = 1536; the attacker (1)
//! comes at it from the west along y = 576, head-on, and player 1's spotter (3) stands south of the Bunker. Units are
//! spawned directly, with auto-targeting off.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Faction, ObjectId, ObjectKind, OrderKind, PlayerId, Shape, SpawnAt, Tick, TilePos, Vec2};

use ObjectKind::{Bunker, Demolisher, Drone, FieldEngineer, Peacekeeper};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

/// Player 1, of `faction`, its `kind` (1) at (200, 576) facing east and its `spotter` (3), and player 2's Bunker (2):
/// unit 1 ordered to attack the Bunker on tick 1.
fn scene(faction: Faction, kind: ObjectKind, spotter: ObjectKind) -> TestSim {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(40); 20].join("\n"))
        .faction(P1, faction)
        .faction(P2, Faction::Gdo)
        .spawn(kind, Some(P1), SpawnAt::Point(Vec2::new(200.0, 576.0)))
        .spawn(Bunker, Some(P2), SpawnAt::Tile(TilePos::new(24, 8)))
        .spawn(spotter, Some(P1), SpawnAt::Point(Vec2::new(1600.0, 760.0)))
        .start();
    t.without_auto_targeting();
    t.order_at(1, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    t
}

/// From unit 1's centre to the Bunker along the line to its centre (`systems/combat.md > Range Measurement`), su.
fn line(t: &TestSim) -> f32 {
    let shape = |n: u32| Shape::of(t.sim().object(id(n)).expect("on the map"));
    shape(1).line_range_to(&shape(2))
}

/// Unit 1 run till it stands after braking from its top speed, `top` su a tick, at most till tick 600: the tick its
/// last braking began, from that speed, and how far the Bunker was as that tick began, su.
fn until_it_stops(t: &mut TestSim, top: f32) -> (Tick, f32) {
    let (mut braked, mut speed) = (None, 0.0);
    loop {
        assert!(t.sim().tick() < 600, "it stopped by tick 600");
        let before = line(t);
        t.step();
        let now = t.mover(1).velocity.length();
        if now >= speed {
            braked = None;
        } else if braked.is_none() && speed >= top - 1e-3 {
            braked = Some((t.sim().tick(), before));
        }
        speed = now;
        if let Some(braked) = braked.filter(|_| now == 0.0) {
            return braked;
        }
    }
}

/// (a) A Demolisher (1) at its top speed, 5 su a tick, on the Bunker standing: it starts braking in the tick before
/// the Bunker comes within its Range, of 512 su, less than its look-ahead, 2 ticks of its speed (10 su), from it, and
/// brakes on, 0.25 su a tick less each tick, to a stop. Measured: it starts 5.2 su out and stops 42.1 su inside its
/// Range; with braking started only as Pursuit braking starts it, from within its Range (the look-ahead taken out), it
/// stopped 52.1 su inside, a Margin (10 su) deeper.
#[test]
fn a_demolisher_at_full_speed_on_a_still_bunker_starts_its_stop_just_before_its_range() {
    let range = 512.0;
    let mut t = scene(Faction::Colonists, Demolisher, Drone);
    let (tick, from) = until_it_stops(&mut t, 5.0);
    assert!(
        from > range && from <= range + 2.0 * 5.0,
        "tick {tick}: it started braking {from} su off"
    );
    let depth = range - line(&t);
    assert!((depth - 42.1).abs() < 0.5, "it stopped {depth} su inside its Range");
    let at = t.pos(1);
    t.run(40);
    assert_eq!(t.pos(1), at, "it stands");
}

/// (c) A Peacekeeper (1) walking at the Bunker stops in the tick the Bunker comes within its Range, of 192 su, and not
/// before: infantry stop at once.
#[test]
fn a_peacekeeper_stops_the_moment_the_bunker_comes_within_its_range() {
    let range = 192.0;
    let mut t = scene(Faction::Gdo, Peacekeeper, FieldEngineer);
    let mut came_in = None;
    while came_in.is_none() {
        assert!(t.sim().tick() < 600, "in Range by tick 600");
        let at = t.pos(1);
        t.step();
        if line(&t) <= range {
            came_in = Some((t.sim().tick(), t.pos(1)));
        } else {
            assert!(
                t.sim().tick() < 3 || t.pos(1) != at,
                "tick {}: it walked on",
                t.sim().tick()
            );
        }
    }
    let (tick, at) = came_in.expect("it came within its Range");
    t.run(40);
    assert_eq!(t.pos(1), at, "it stood from tick {tick}, as it came within its Range");
}
