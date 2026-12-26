//! Aiming, turret first, then hull, always at the centre (`systems/controls/command_behaviors.md > AttackingObject >
//! Algorithm` 2, Aiming): a turret aims where its arc allows, and the hull of a unit attacking turns to bring its
//! target back within reach; the Demolisher's weapon, TurnAngle 0, turns with its hull only. Either turns toward the
//! target's centre every tick, and a shot goes off in any tick the line straight out of the weapon crosses the
//! target's shape within Range (`systems/combat.md > Range Measurement`, Firing). A damage ramp
//! (`systems/mechanics/damage_ramp.md`) falls back only once that line stops crossing the target. On a plain Move the
//! hull follows the path, whatever it shoots at.
//!
//! Player 1 is the Colonists, player 2 the Cults; player 2's Storage keeps it in the game. Units are spawned directly.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Faction, ObjectId, ObjectKind, OrderKind, PlayerId, SimEvent, SpawnAt, Target, Tick, TilePos, Vec2};

use ObjectKind::{Demolisher, Lancer, Recruit, Storage};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn point(x: f32, y: f32) -> SpawnAt {
    SpawnAt::Point(Vec2::new(x, y))
}

fn field() -> ScenarioBuilder {
    ScenarioBuilder::new(&vec![".".repeat(40); 20].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
}

/// The hits unit 1 landed on object `target` so far: the tick of each, and the HP and Shields it took together.
fn hits_on(t: &TestSim, target: u32) -> Vec<(Tick, f32)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Hit {
                attacker,
                target: hit,
                damage,
                shield_damage,
            } if attacker == id(1) && hit == id(target) => Some((*tick, damage + shield_damage)),
            _ => None,
        })
        .collect()
}

/// Unit 1's facing, degrees.
fn facing(t: &TestSim) -> f32 {
    t.sim().object(id(1)).expect("it lives").facing.to_degrees()
}

/// Whether each hit in `hits` took more than the one before: a ramp never fallen back.
fn climbs(hits: &[(Tick, f32)]) -> bool {
    hits.windows(2).all(|pair| pair[1].1 > pair[0].1)
}

/// (a) A Lancer (1) standing on an Attack on a Recruit (2) that walks to and fro across its front, 80 su off, from 37°
/// one side of its heading to 37° the other, beyond its turret's 30° arc: its hull turns where it stands, both ways,
/// to bring the Recruit back within its turret's reach, rather than its fire stopping. It hits every 24 ticks, its
/// cycle, and its ramp climbs with every hit, never falling back.
#[test]
fn a_lancer_whose_target_walks_beyond_its_arc_turns_its_hull_to_keep_it_and_never_stops_firing() {
    let at = Vec2::new(400.0, 400.0);
    let mut t = field()
        .spawn(Lancer, Some(P1), point(at.x, at.y))
        .spawn(Recruit, Some(P2), point(480.0, 400.0))
        .spawn(Storage, Some(P2), SpawnAt::Tile(TilePos::new(34, 2)))
        .start();
    t.without_auto_targeting();
    t.order_at(1, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    for (k, y) in [340.0, 460.0, 340.0, 460.0].into_iter().enumerate() {
        let walk = OrderKind::Move(Target::Point(Vec2::new(480.0, y)));
        t.order_at(1, P2, &[id(2)], walk, k > 0);
    }
    let (mut least, mut most) = (0.0_f32, 0.0_f32);
    for _ in 0..170 {
        t.step();
        assert!(t.pos(1).distance(at) < 0.5, "tick {}: it stands", t.sim().tick());
        (least, most) = (least.min(facing(&t)), most.max(facing(&t)));
    }
    assert!(
        least < -15.0 && most > 15.0,
        "its hull turned both ways: {least}° to {most}°"
    );
    let hits = hits_on(&t, 2);
    assert!(hits.len() >= 6, "{hits:?}");
    assert!(
        hits.windows(2).all(|pair| pair[1].0 - pair[0].0 == 24),
        "every 24 ticks: {hits:?}"
    );
    assert!(climbs(&hits), "its ramp never fell back: {hits:?}");
}

/// (b) A plain Move keeps the hull on its path, and only its weapon fires at what comes within its reach
/// (`systems/controls/behaviors.md > TurretAutonomousScanning`): a Demolisher (1) driving east along y = 576 to x =
/// 1300 never turns toward a Recruit (2) holding 300 su south of its road, in its Range as it passes, and its tube,
/// fixed to its hull, fires at the Storage (3) on its road ahead, which its line of fire crosses.
#[test]
fn a_demolisher_on_a_plain_move_keeps_its_hull_on_its_path_and_fires_only_along_it() {
    let mut t = field()
        .spawn(Demolisher, Some(P1), point(300.0, 576.0))
        .spawn(Recruit, Some(P2), point(900.0, 876.0))
        .spawn(Storage, Some(P2), SpawnAt::Tile(TilePos::new(22, 8)))
        .start();
    let order = OrderKind::Move(Target::Point(Vec2::new(1300.0, 576.0)));
    t.order_at(1, P1, &[id(1)], order, false)
        .order_at(1, P2, &[id(2)], OrderKind::Hold, false);
    let moving = |t: &TestSim| {
        let unit = t.sim().object(id(1)).expect("it lives");
        unit.orders.as_ref().is_some_and(|o| o.current.is_some())
    };
    t.step();
    let mut passed_in_range = false;
    while moving(&t) {
        assert!(t.sim().tick() < 600, "it arrived by tick 600");
        t.step();
        if !moving(&t) {
            // Arrived, idle: its own auto-targeting may turn it from here (`systems/controls/behaviors.md`).
            break;
        }
        assert!(
            facing(&t).abs() < 1e-3,
            "tick {}: its hull on its path, {}°",
            t.sim().tick(),
            facing(&t)
        );
        passed_in_range |= t.pos(1).distance(t.pos(2)) < 400.0;
    }
    assert!(passed_in_range, "the Recruit came within its Range");
    assert!(hits_on(&t, 2).is_empty(), "it never fired at the Recruit");
    let on_storage = hits_on(&t, 3);
    assert!(
        on_storage.len() >= 3,
        "it fired along its road as it drove: {on_storage:?}"
    );
}

/// Unit 1, a Demolisher at `at` facing east, ordered on tick 1 to attack object 2, auto-targeting off, run until it has
/// landed `hits` hits on it.
fn attacking(t: &mut TestSim, hits: usize) {
    t.without_auto_targeting();
    t.order_at(1, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    while hits_on(t, 2).len() < hits {
        assert!(t.sim().tick() < 400, "{} hits by tick 400", hits);
        t.step();
    }
}

/// (c) Sideways drift: a Demolisher (1) attacking a Storage (2) 408 su ahead of it, its line of fire across the
/// Storage's middle, is nudged 40 su sideways after its third hit (a shove standing in for a collision:
/// `TestSim::shove`), its line still across the Storage, 24 su in from its edge. It keeps firing every 16 ticks, its
/// cycle, its ramp climbing on unbroken, and it turns its hull back toward the Storage's centre where it stands.
#[test]
fn a_demolisher_nudged_sideways_off_a_building_re_centres_without_its_ramp_falling_back() {
    let at = Vec2::new(1000.0, 576.0);
    let mut t = field()
        .spawn(Demolisher, Some(P1), point(at.x, at.y))
        .spawn(Storage, Some(P2), SpawnAt::Tile(TilePos::new(22, 8)))
        .start();
    attacking(&mut t, 3);
    let nudged = at + Vec2::new(0.0, 40.0);
    t.shove(1, nudged);
    let from = t.sim().tick();
    t.run(6 * 16);
    let hits = hits_on(&t, 2);
    assert!(hits.len() >= 8, "{hits:?}");
    assert!(
        hits.windows(2).all(|pair| pair[1].0 - pair[0].0 == 16),
        "every 16 ticks: {hits:?}"
    );
    assert!(climbs(&hits), "its ramp never fell back: {hits:?}");
    assert!(
        hits.iter().any(|&(tick, _)| tick > from + 16),
        "it fired on after the nudge"
    );
    let centre = Vec2::new(1504.0, 576.0);
    let wanted = sc_sim::math::vector_angle(centre - nudged).to_degrees();
    assert!(
        (facing(&t) - wanted).abs() < 0.01,
        "its hull on the centre: {}° for {wanted}°",
        facing(&t)
    );
    assert_eq!(t.pos(1), nudged, "it stands where it was nudged");
}

/// (d) Slow crossing: a Demolisher (1) attacking a Recruit (2) that walks across its front 400 su off, from 37° one
/// side of its heading to the other: its hull, aiming its tube, turns where it stands to follow the Recruit, and it
/// keeps firing every 16 ticks, its ramp climbing unbroken, till the Recruit falls.
#[test]
fn a_demolisher_turns_its_hull_to_follow_infantry_walking_across_its_front_and_keeps_firing() {
    let at = Vec2::new(600.0, 600.0);
    let mut t = field()
        .spawn(Demolisher, Some(P1), point(at.x, at.y))
        .spawn(Recruit, Some(P2), point(1000.0, 300.0))
        .spawn(Storage, Some(P2), SpawnAt::Tile(TilePos::new(34, 2)))
        .start();
    let walk = OrderKind::Move(Target::Point(Vec2::new(1000.0, 900.0)));
    t.order_at(2, P2, &[id(2)], walk, false);
    attacking(&mut t, 1);
    let first = facing(&t);
    while t.sim().object(id(2)).is_some() {
        assert!(t.sim().tick() < 400, "the Recruit fell by tick 400");
        t.step();
        assert!(t.pos(1).distance(at) < 0.5, "tick {}: it stands", t.sim().tick());
    }
    let hits = hits_on(&t, 2);
    assert!(hits.len() >= 5, "{hits:?}");
    assert!(
        hits.windows(2).all(|pair| pair[1].0 - pair[0].0 == 16),
        "every 16 ticks: {hits:?}"
    );
    assert!(climbs(&hits), "its ramp never fell back: {hits:?}");
    assert!(
        facing(&t) - first > 30.0,
        "its hull followed the Recruit: {first}° to {}°",
        facing(&t)
    );
}

/// (e) Fast crossing: a Demolisher (1) attacking a Recruit (2) holding 250 su ahead of it, after its second hit, sees
/// the Recruit go round it 15° a tick for 6 ticks, faster than its hull spins (about 8.5° a tick at rest), and the
/// line of its tube slips off the Recruit (3.1° either side of its centre from there): its ramp falls back, and its
/// next hit, once its hull has caught up, takes what its first did. No unit of the game crosses its front that fast:
/// at 250 su, 15° a tick is 65 su a tick, five times an Assault Bike's top speed; shoves stand in for one
/// (`TestSim::shove`).
#[test]
fn a_demolisher_whose_target_circles_it_faster_than_its_hull_turns_slips_off_its_line_and_its_ramp_falls_back() {
    let at = Vec2::new(600.0, 600.0);
    let mut t = field()
        .spawn(Demolisher, Some(P1), point(at.x, at.y))
        .spawn(Recruit, Some(P2), point(at.x + 250.0, at.y))
        .spawn(Storage, Some(P2), SpawnAt::Tile(TilePos::new(34, 2)))
        .start();
    t.order_at(1, P2, &[id(2)], OrderKind::Hold, false);
    attacking(&mut t, 2);
    for k in 1..=6 {
        let round = (15.0 * k as f32).to_radians();
        t.shove(2, at + sc_sim::math::facing_vector(round) * 250.0);
        t.step();
    }
    while hits_on(&t, 2).len() < 3 {
        assert!(t.sim().tick() < 400, "it hit again by tick 400");
        t.step();
    }
    let hits = hits_on(&t, 2);
    assert!(hits[1].1 > hits[0].1, "it climbed before: {hits:?}");
    assert_eq!(hits[2].1, hits[0].1, "its ramp fell back: {hits:?}");
}
