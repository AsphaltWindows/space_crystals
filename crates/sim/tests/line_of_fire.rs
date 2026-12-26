//! Range along the line of fire (`systems/combat.md > Range Measurement`, Firing): an attack reaches its target where
//! the line from the attacker's centre meets the target's shape within Range, measured to where it first meets it;
//! the approach and the target choice take the line to the target's centre. A round target is reached from the same
//! distance as by its nearest point; a long one seen at an angle from a little nearer.
//!
//! Player 1 is the GDO, player 2 the Cults: player 2's Airstrip (4 × 2 tiles) stands on tiles (20, 8) to (23, 9), its
//! centre at (1408, 576). Units are spawned directly, with auto-targeting off, and player 1's unarmed Field Engineer
//! (3) stands beside the target, so that player 1 sees it from the start.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Faction, ObjectId, ObjectKind, OrderKind, PlayerId, Shape, SimEvent, SpawnAt, Tick, TilePos, Vec2};

use ObjectKind::{Airstrip, FieldEngineer, Militant, Peacekeeper, Rocketman};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const GU: f32 = 64.0;
/// The Peacekeeper's Range, space units (`factions/gdo/units/peacekeeper.md > AttackAttributes`).
const PK_RANGE: f32 = 3.0 * GU;

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn field() -> ScenarioBuilder {
    ScenarioBuilder::new(&vec![".".repeat(40); 20].join("\n"))
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Cults)
}

/// Object 1, of `kind`, at `at`, the Airstrip (2) and the spotter (3) south of it, auto-targeting off, object 1 ordered
/// to attack the Airstrip on tick 1.
fn at_the_airstrip(kind: ObjectKind, at: Vec2) -> TestSim {
    let mut t = field()
        .spawn(kind, Some(P1), SpawnAt::Point(at))
        .spawn(Airstrip, Some(P2), SpawnAt::Tile(TilePos::new(20, 8)))
        .spawn(FieldEngineer, Some(P1), SpawnAt::Point(Vec2::new(1408.0, 700.0)))
        .start();
    t.without_auto_targeting();
    t.order_at(1, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    t
}

fn shape(t: &TestSim, n: u32) -> Shape {
    Shape::of(t.sim().object(id(n)).expect("on the map"))
}

/// From object `a`'s centre to `b`'s shape: along the line to its centre, and to its nearest point.
fn measures(t: &TestSim, a: u32, b: u32) -> (f32, f32) {
    (
        shape(t, a).line_range_to(&shape(t, b)),
        shape(t, a).range_to(&shape(t, b)),
    )
}

/// The ticks of unit `n`'s shots and launches so far.
fn shots(t: &TestSim, n: u32) -> Vec<Tick> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Attacked { attacker, .. } if attacker == id(n) => Some(*tick),
            SimEvent::ProjectileLaunched { shooter, .. } if shooter == id(n) => Some(*tick),
            _ => None,
        })
        .collect()
}

/// Steps until `done`, at most `ticks` more ticks.
fn step_until(t: &mut TestSim, ticks: Tick, what: &str, done: impl Fn(&TestSim) -> bool) {
    let end = t.sim().tick() + ticks;
    while !done(t) {
        assert!(t.sim().tick() < end, "{what}: not by tick {end}");
        t.step();
    }
}

/// A round target: the line to its centre meets it at its nearest point, so a Rocketman ordered to attack a Militant
/// 12 grid units off measures it the same by either measure all the way, stops in the tick it comes within its Range
/// of 7 grid units by both, and launches from there.
#[test]
fn a_rocketman_reaches_a_round_target_from_the_same_distance_by_either_measure() {
    let mut t = field()
        .spawn(Rocketman, Some(P1), SpawnAt::Point(Vec2::new(200.0, 600.0)))
        .spawn(Militant, Some(P2), SpawnAt::Point(Vec2::new(200.0 + 12.0 * GU, 640.0)))
        .spawn(FieldEngineer, Some(P1), SpawnAt::Point(Vec2::new(1100.0, 640.0)))
        .start();
    t.without_auto_targeting();
    t.order_at(1, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    let mut came_in = None;
    while shots(&t, 1).is_empty() {
        assert!(t.sim().tick() < 400, "its first launch by tick 400");
        t.step();
        let (line, nearest) = measures(&t, 1, 2);
        assert!(
            (line - nearest).abs() < 1e-3,
            "tick {}: {line} against {nearest}",
            t.sim().tick()
        );
        if came_in.is_none() && line <= 7.0 * GU {
            came_in = Some((t.sim().tick(), t.pos(1)));
        }
    }
    let (tick, at) = came_in.expect("it came into Range");
    assert_eq!(t.pos(1), at, "it stopped where it came into Range, in tick {tick}");
}

/// A long building at an angle: a Peacekeeper coming at the Airstrip from the north-west stops where the line to its
/// centre meets it within Range, a little nearer its nearest corner than Range, and fires from there every cycle (32
/// ticks) without moving: the aim swinging back to the centre never takes the target out of range.
#[test]
fn a_long_building_at_an_angle_is_fired_at_from_where_the_line_to_its_centre_is_in_range() {
    let mut t = at_the_airstrip(Peacekeeper, Vec2::new(860.0, 120.0));
    step_until(&mut t, 600, "its first shot", |t| !shots(t, 1).is_empty());
    let (line, nearest) = measures(&t, 1, 2);
    assert!(line <= PK_RANGE, "in range along the line: {line}");
    assert!(
        nearest < line - 2.0 && nearest < PK_RANGE - 2.0,
        "{line} against {nearest}"
    );
    let (from, first) = (t.pos(1), shots(&t, 1)[0]);
    t.run(5 * 32);
    let fired = shots(&t, 1);
    assert_eq!(t.pos(1), from, "it stands");
    assert!(fired.len() >= 5, "{fired:?}");
    assert!(
        fired.windows(2).all(|w| w[1] - w[0] == 32) && fired[0] == first,
        "every cycle: {fired:?}"
    );
}

/// A target just beyond Range along the line to its centre: a Peacekeeper 180 su north of the Airstrip, 10 su in from
/// its west end, has its nearest point within its Range (180 su), but the line to its centre meets it at about 200 su:
/// it doesn't fire from there; it moves closer first and fires once the line is in range.
#[test]
fn a_target_beyond_range_along_the_line_to_its_centre_is_closed_in_on_first() {
    let start = Vec2::new(1290.0, 512.0 - 180.0);
    let mut t = at_the_airstrip(Peacekeeper, start);
    let (line, nearest) = measures(&t, 1, 2);
    assert!(nearest <= PK_RANGE && line > PK_RANGE + 5.0, "placed: {line} {nearest}");
    step_until(&mut t, 300, "its first shot", |t| !shots(t, 1).is_empty());
    assert_ne!(t.pos(1), start, "it moved first");
    let (line, _) = measures(&t, 1, 2);
    assert!(line <= PK_RANGE, "{line}");
}
