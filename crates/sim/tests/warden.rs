//! The Warden (`factions/colonists/units/warden.md`): a hover vehicle trained at the Heavy Portal once an Exophysics
//! Engine stands, with one weapon: slow, unguided, area-blasting torpedoes at aircraft and ground units, from a
//! 360° turret.
//!
//! Player 1 is the Colonists, player 2 the Cults. Units are spawned directly.

use sc_sim::combat::turret_facing;
use sc_sim::defs::TargetDomain;
use sc_sim::math::facing_vector;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, ProductionCommand,
    Reject, Shape, SimEvent, SpawnAt, Target, Tick, TilePos, Vec2,
};

use ObjectKind::{Disciple, EgressNode, ExophysicsEngine, HeavyPortal, Raptor, SupplyChopper, Warden};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const GU: f32 = 64.0;
const WARDEN: ObjectId = ObjectId(1);

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn point(x: f32, y: f32) -> SpawnAt {
    SpawnAt::Point(Vec2::new(x, y))
}

fn flat() -> String {
    vec![".".repeat(40); 14].join("\n")
}

/// A Warden (1) of player 1 at (400, 448).
fn field() -> ScenarioBuilder {
    ScenarioBuilder::new(&flat())
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
        .spawn(Warden, Some(P1), point(400.0, 448.0))
}

/// Where `d` grid units east of the Warden, `dy` su south, is.
fn east(d: f32, dy: f32) -> SpawnAt {
    point(400.0 + d * GU, 448.0 + dy)
}

fn production(portal: u32, command: ProductionCommand) -> Command {
    Command::Production {
        objects: vec![id(portal)],
        command,
    }
}

fn validate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
}

fn bank(t: &mut TestSim, crystals: u32, alloys: u32) {
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals,
            supplies: 0,
            alloys,
            essence: 0,
            flux: 0,
        },
    );
}

/// A Heavy Portal (1) and an Egress Node (2, Beacon Capacity) of player 1, with 1000 Space Crystals and 50 Alloys, and
/// an Exophysics Engine (3) if `engine`.
fn portal(engine: bool) -> TestSim {
    portal_with(engine, 1000)
}

/// [`portal`] with `crystals` Space Crystals in the bank.
fn portal_with(engine: bool, crystals: u32) -> TestSim {
    let mut b = ScenarioBuilder::new(&flat())
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
        .spawn(HeavyPortal, Some(P1), SpawnAt::Tile(TilePos::new(12, 6)))
        .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 1)));
    if engine {
        b = b.spawn(ExophysicsEngine, Some(P1), SpawnAt::Tile(TilePos::new(20, 6)));
    }
    let mut t = b.start();
    bank(&mut t, crystals, 50);
    t.step().step();
    t
}

fn crystals(t: &TestSim) -> u32 {
    t.sim().player(P1).unwrap().crystals
}

fn alloys(t: &TestSim) -> u32 {
    t.sim().player(P1).unwrap().alloys
}

/// E trains a Warden for 175 Space Crystals and 50 Alloys, charged as 225 Space Crystals
/// (`sc_sim::defs::ColonistsRules::refined_as_crystals`) and the Alloys left in the bank, in 20 s, with an Exophysics
/// Engine standing; without one the order is refused. The Alloys charged as themselves are the `rules` program's
/// (`refined_costs`).
#[test]
fn the_heavy_portal_trains_it_for_225_crystals_in_20_seconds_needing_an_exophysics_engine() {
    let t = portal(false);
    assert_eq!(
        validate(&t, production(1, ProductionCommand::Train(Warden))),
        Err(Reject::Requires(ExophysicsEngine))
    );
    let mut t = portal(true);
    assert_eq!(validate(&t, production(1, ProductionCommand::Train(Warden))), Ok(()));
    let before = crystals(&t);
    t.at(t.sim().tick() + 1, P1, production(1, ProductionCommand::Train(Warden)));
    t.step();
    let start = t.sim().tick();
    assert_eq!(
        (crystals(&t), alloys(&t)),
        (before - 225, 50),
        "175 Space Crystals and 50 Alloys charged as 225 Space Crystals"
    );
    let count = |t: &TestSim| t.sim().objects().filter(|o| o.kind == Warden).count();
    t.run_until(start + 620);
    assert_eq!(count(&t), 0, "not yet");
    t.run_until(start + 680);
    assert_eq!(count(&t), 1);
}

/// With 224 Space Crystals the Heavy Portal refuses the Warden (`Reject::InsufficientCrystals`), the 50 Alloys in the
/// bank notwithstanding: nothing is queued or taken.
#[test]
fn with_224_crystals_it_is_refused_and_nothing_is_taken() {
    let mut t = portal_with(true, 224);
    assert_eq!(
        validate(&t, production(1, ProductionCommand::Train(Warden))),
        Err(Reject::InsufficientCrystals)
    );
    t.at(t.sim().tick() + 1, P1, production(1, ProductionCommand::Train(Warden)));
    t.run(10);
    assert_eq!((crystals(&t), alloys(&t)), (224, 50));
    let queued = |e: &SimEvent| matches!(e, SimEvent::ProductionQueued { .. });
    assert!(!t.events().iter().any(|(_, e)| queued(e)));
}

/// Cancelling a queued Warden gives back the 225 Space Crystals it took.
#[test]
fn a_cancelled_warden_gives_back_its_crystals() {
    let mut t = portal(true);
    let tick = t.sim().tick();
    t.at(tick + 1, P1, production(1, ProductionCommand::Train(Warden)));
    t.run_until(tick + 9);
    assert_eq!((crystals(&t), alloys(&t)), (775, 50));
    t.at(tick + 10, P1, production(1, ProductionCommand::CancelProduction));
    t.run_until(tick + 20);
    assert_eq!((crystals(&t), alloys(&t)), (1000, 50));
}

/// The placeholder stats, as the sim holds a spawned one.
#[test]
fn a_warden_has_the_designs_stats() {
    let t = field().start();
    let o = t.sim().object(WARDEN).unwrap();
    assert_eq!((o.max_hp(), o.max_shields()), (Some(115.0), Some(20.0)));
    let unit = Warden.def().unit.as_ref().unwrap();
    assert!(unit.second_attack.is_none(), "one weapon");
    let torpedoes = unit.attack.unwrap();
    assert_eq!(torpedoes.target_domain, TargetDomain::Universal);
    assert_eq!(
        (torpedoes.damage, torpedoes.range, torpedoes.min_range),
        (100.0, 6.0, 2.0)
    );
}

fn speed(t: &TestSim) -> f32 {
    t.sim()
        .object(WARDEN)
        .unwrap()
        .mover
        .as_ref()
        .unwrap()
        .velocity
        .length()
}

/// Top speed almost at once, and a stop almost at once.
#[test]
fn it_starts_and_stops_almost_at_once() {
    let mut t = field().start();
    t.order_at(
        1,
        P1,
        &[WARDEN],
        OrderKind::Move(Target::Point(Vec2::new(2400.0, 448.0))),
        false,
    );
    t.run_until(28);
    assert!(speed(&t) > 4.75, "top speed within 28 frames: {}", speed(&t));
    t.run_until(80);
    assert!(speed(&t) < 5.025, "at most its MaxSpeed of 5 a tick: {}", speed(&t));
    t.order_at(81, P1, &[WARDEN], OrderKind::Stop, false);
    t.run_until(97);
    assert!(speed(&t) < 0.5, "stopped within 16 frames: {}", speed(&t));
}

fn turn_between(a: f32, b: f32) -> f32 {
    let d = (b - a).rem_euclid(std::f32::consts::TAU);
    d.min(std::f32::consts::TAU - d).to_degrees()
}

/// The hull turns 90° a second, 2.8125° a frame, and a turn-about takes 64 frames.
#[test]
fn the_hull_turns_slowly() {
    let mut t = field().start();
    t.order_at(
        1,
        P1,
        &[WARDEN],
        OrderKind::Move(Target::Point(Vec2::new(100.0, 448.0))),
        false,
    );
    let facing = |t: &TestSim| t.sim().object(WARDEN).unwrap().facing;
    let start = facing(&t);
    let mut steps = Vec::new();
    let mut last = start;
    for _ in 0..100 {
        t.step();
        steps.push(turn_between(last, facing(&t)));
        last = facing(&t);
    }
    assert!(
        steps.iter().all(|&s| s < 2.82),
        "never faster than 2.8125° a tick: {steps:?}"
    );
    assert!(steps.iter().any(|&s| s > 2.8), "2.8125° a tick: {steps:?}");
    assert!(turn_between(start, last) > 170.0, "round to the west within 100 frames");
}

/// The turret turns 180° a second, 5.625° a frame, with a 360° arc: a target behind it needs no hull turn.
#[test]
fn the_turret_turns_slowly_through_a_full_circle() {
    let mut t = field().spawn(Disciple, Some(P2), east(-4.0, 0.0)).start();
    t.order_at(1, P1, &[WARDEN], OrderKind::Attack(id(2)), false);
    let aim = |t: &TestSim| turret_facing(t.sim().object(WARDEN).unwrap()).unwrap();
    let mut last = aim(&t);
    let mut steps = Vec::new();
    for _ in 0..80 {
        t.step();
        steps.push(turn_between(last, aim(&t)));
        last = aim(&t);
    }
    assert!(
        steps.iter().all(|&s| s < 5.64),
        "never faster than 5.625° a tick: {steps:?}"
    );
    assert!(steps.iter().any(|&s| s > 5.6), "5.625° a tick: {steps:?}");
    assert!(turn_between(last, std::f32::consts::PI) < 1.0, "it ended facing west");
}

/// A projectile launch: its tick, shooter, target, where it was aimed, where it lands, when, and whether it homes.
#[derive(Debug, Clone, Copy)]
struct Launch {
    at: Tick,
    target: Option<ObjectId>,
    to: Vec2,
    lands_at: Tick,
    homing: bool,
}

fn launches(t: &TestSim) -> Vec<Launch> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::ProjectileLaunched {
                shooter,
                target,
                to,
                lands_at,
                homing,
                ..
            } if shooter == WARDEN => Some(Launch {
                at: *tick,
                target,
                to,
                lands_at,
                homing,
            }),
            _ => None,
        })
        .collect()
}

fn blasts(t: &TestSim) -> Vec<(Tick, Vec2, f32)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Blast { at, radius, .. } => Some((*tick, at, radius)),
            _ => None,
        })
        .collect()
}

/// Every object hit, with the tick.
fn hit_ids(t: &TestSim) -> Vec<(Tick, ObjectId)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Hit { target, .. } => Some((*tick, target)),
            _ => None,
        })
        .collect()
}

/// A torpedo hits an aircraft that hovers where it was fired at, and the burst keeps the domain of its target: a
/// ground unit under the burst is not hit (`factions/colonists/units/warden.md`, Weapons).
#[test]
fn a_torpedo_hits_a_hovering_aircraft_and_spares_the_ground_units_under_it() {
    let mut t = field()
        .spawn(SupplyChopper, Some(P2), east(4.0, 0.0))
        .spawn(Disciple, Some(P2), east(4.0, 20.0))
        .start();
    t.order_at(2, P1, &[WARDEN], OrderKind::Attack(id(2)), false);
    t.run(200);
    let torpedo = launches(&t)[0];
    assert!(!torpedo.homing && torpedo.target == Some(id(2)), "{torpedo:?}");
    let hits: Vec<ObjectId> = hit_ids(&t)
        .iter()
        .filter(|h| h.0 == torpedo.lands_at)
        .map(|h| h.1)
        .collect();
    assert!(hits.contains(&id(2)), "the hovering aircraft is hit: {hits:?}");
    let ground = t.sim().object(id(3)).unwrap().pos;
    assert!(ground.distance(torpedo.to) < 48.0, "the Disciple is inside the burst");
    assert!(!hit_ids(&t).iter().any(|h| h.1 == id(3)), "no hit on the ground unit");
}

/// An aircraft that keeps flying is outside the burst when the torpedo lands: a Raptor at its speed flies across the
/// Warden's range, which fires on it as it comes in, and flies on for the torpedo's flight, farther than the
/// burst's radius and its own size.
#[test]
fn a_flying_aircraft_dodges_a_torpedo() {
    let mut t = field().spawn(Raptor, Some(P2), east(4.0, 380.0)).start();
    t.order_at(
        1,
        P2,
        &[id(2)],
        OrderKind::Move(Target::Point(Vec2::new(400.0 + 4.0 * GU, 20.0))),
        false,
    );
    t.order_at(1, P1, &[WARDEN], OrderKind::Hold, false);
    for _ in 0..100 {
        if !launches(&t).is_empty() {
            break;
        }
        t.step();
    }
    let torpedo = *launches(&t).first().expect("it fires");
    t.run_until(torpedo.lands_at);
    let off = t.sim().object(id(2)).unwrap().pos.distance(torpedo.to);
    assert!(off > 48.0, "the aircraft flew on out of the burst: {off} su off");
    let (tick, _, radius) = blasts(&t)[0];
    assert_eq!((tick, radius), (torpedo.lands_at, 48.0));
    assert!(!hit_ids(&t).iter().any(|h| h.1 == id(2)), "the aircraft was not hit");
}

/// At a ground unit it fires a torpedo that doesn't home, to where the target stood, and blasts a 48 su radius: a
/// unit 40 su from the impact is hit, one 63 su off, its edge outside the circle, is not.
#[test]
fn a_torpedo_blasts_48_su_round_where_it_lands() {
    let mut t = field()
        .spawn(Disciple, Some(P2), east(5.0, 0.0))
        .spawn(Disciple, Some(P2), east(5.0, 40.0))
        .spawn(Disciple, Some(P2), east(5.0, -63.0))
        .start();
    t.order_at(1, P1, &[WARDEN], OrderKind::Hold, false);
    t.order_at(2, P1, &[WARDEN], OrderKind::Attack(id(2)), false);
    t.run(240);
    let torpedo = launches(&t)[0];
    assert!(!torpedo.homing);
    assert_eq!(torpedo.target, Some(id(2)));
    // 5 grid units at 22.75 su a frame: some fourteen frames of flight.
    let flight = torpedo.lands_at - torpedo.at;
    assert!((13..=16).contains(&flight), "a fast flight: {flight}");
    let (tick, at, radius) = blasts(&t)[0];
    assert_eq!((tick, radius), (torpedo.lands_at, 48.0));
    assert!(at.distance(torpedo.to) < 1.0);
    let hits: Vec<ObjectId> = hit_ids(&t).iter().filter(|h| h.0 == tick).map(|h| h.1).collect();
    assert!(hits.contains(&id(2)) && hits.contains(&id(3)), "{hits:?}");
    assert!(!hits.contains(&id(4)), "63 su off is outside the blast: {hits:?}");
}

/// The torpedo does not home: a ground unit that drives off while it flies is not in the blast.
#[test]
fn a_moving_unit_sidesteps_a_torpedo() {
    let mut t = field().spawn(Disciple, Some(P2), east(5.0, 0.0)).start();
    t.order_at(2, P1, &[WARDEN], OrderKind::Attack(id(2)), false);
    t.run_until(16);
    let torpedo = launches(&t)[0];
    t.order_at(
        t.sim().tick() + 1,
        P2,
        &[id(2)],
        OrderKind::Move(Target::Point(Vec2::new(720.0, 100.0))),
        false,
    );
    t.run_until(torpedo.lands_at + 1);
    let (_, at, _) = blasts(&t)[0];
    let target = t.sim().object(id(2)).unwrap().pos;
    assert!(
        target.distance(at) > 48.0,
        "it had driven out of the blast: {target} against {at}"
    );
}

/// Attack Ground fires a torpedo at a point.
#[test]
fn attack_ground_fires_a_torpedo_at_a_point() {
    let spot = Vec2::new(400.0 + 4.0 * GU, 600.0);
    let mut t = field().start();
    t.order_at(2, P1, &[WARDEN], OrderKind::AttackGround(spot), false);
    t.run(200);
    let torpedo = launches(&t)[0];
    assert_eq!(torpedo.target, None);
    assert!(!torpedo.homing && torpedo.to.distance(spot) < 1.0, "{torpedo:?}");
    let (tick, at, _) = blasts(&t)[0];
    assert_eq!(tick, torpedo.lands_at);
    assert!(at.distance(spot) < 1.0);
}

/// No torpedo at a point inside 1 grid unit: the Warden backs off first and fires only from farther.
#[test]
fn no_torpedo_at_a_target_inside_one_grid_unit() {
    let spot = Vec2::new(400.0 + 0.5 * GU, 448.0);
    let mut t = field().start();
    t.order_at(2, P1, &[WARDEN], OrderKind::AttackGround(spot), false);
    t.run(200);
    let from = (t.events().iter())
        .find_map(|(_, e)| match *e {
            SimEvent::ProjectileLaunched { shooter, from, .. } if shooter == WARDEN => Some(from),
            _ => None,
        })
        .expect("it fires once it has backed off");
    assert!(from.distance(spot) >= GU - 1.0, "fired from {from} at {spot}");
}

/// A torpedo every 1.5 s (`factions/colonists/units/warden.md > Placeholder stats`): an Attack on a Disciple that
/// stands still, outside its minimum range, launches one torpedo every 48 frames, 100 damage each.
#[test]
fn a_torpedo_leaves_every_one_and_a_half_seconds() {
    let mut t = field().spawn(Disciple, Some(P2), east(4.0, 0.0)).start();
    t.order_at(1, P1, &[WARDEN], OrderKind::Hold, false);
    t.order_at(2, P1, &[WARDEN], OrderKind::Attack(id(2)), false);
    t.run(48 * 4);
    let launches = launches(&t);
    assert!(launches.len() >= 4, "{launches:?}");
    for pair in launches.windows(2) {
        assert_eq!(pair[1].at - pair[0].at, 48, "one every 1.5 s: {pair:?}");
    }
}

/// Ordered through a gap of one tile (64 su) between two buildings, a Warden (wider than a tile even at its nose) goes
/// round them and never enters the gap.
#[test]
fn a_warden_ordered_through_a_one_tile_gap_goes_round() {
    let mut t = field()
        .spawn(ExophysicsEngine, Some(P1), SpawnAt::Tile(TilePos::new(12, 5)))
        .spawn(ExophysicsEngine, Some(P1), SpawnAt::Tile(TilePos::new(12, 9)))
        .start();
    let goal = Vec2::new(1200.0, 544.0);
    t.order_at(1, P1, &[WARDEN], OrderKind::Move(Target::Point(goal)), false);
    for _ in 0..900 {
        t.step();
        let at = t.pos(1);
        assert!(
            !((768.0..960.0).contains(&at.x) && (512.0..576.0).contains(&at.y)),
            "in the gap at {at}"
        );
    }
    assert!(
        t.pos(1).distance(goal) < 100.0,
        "it got there by the way round: {}",
        t.pos(1)
    );
}

/// A field with a wall of mountains down column 15, open at rows 1 and 2 (a two-tile gap) and at row 7 (a one-tile
/// gap).
fn walled() -> String {
    let row = |r| {
        format!(
            "{}{}{}",
            ".".repeat(15),
            if matches!(r, 1 | 2 | 7) { "." } else { "M" },
            ".".repeat(24)
        )
    };
    (0..14).map(row).collect::<Vec<_>>().join("\n")
}

/// Ordered across a wall of mountains, in line with its one-tile gap (64 su), a Warden (wider than a tile) never enters
/// that gap and goes round through the wall's two-tile gap further off (`systems/units.md > UnitCollision > Ground
/// Collision`).
#[test]
fn a_warden_ordered_across_a_wall_goes_through_its_two_tile_gap_not_its_one_tile_gap() {
    let mut t = ScenarioBuilder::new(&walled())
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
        .spawn(Warden, Some(P1), point(400.0, 480.0))
        .start();
    let goal = Vec2::new(1600.0, 480.0);
    t.order_at(1, P1, &[WARDEN], OrderKind::Move(Target::Point(goal)), false);
    let mut crossed = None;
    for _ in 0..1200 {
        let before = t.pos(1);
        t.step();
        let at = t.pos(1);
        assert!(
            !((960.0..1024.0).contains(&at.x) && (448.0..512.0).contains(&at.y)),
            "in the one-tile gap at {at}"
        );
        if before.x < 992.0 && at.x >= 992.0 {
            crossed = Some(at);
        }
    }
    let crossed = crossed.expect("it crossed the wall");
    assert!(
        (64.0..192.0).contains(&crossed.y),
        "it crossed the wall at {crossed}, not in the two-tile gap"
    );
    assert!(t.pos(1).distance(goal) < 100.0, "it got there: {}", t.pos(1));
}

/// How wide the convex outline through `corners` is across `axis`, `station` su along it from `pos`.
fn width_at(corners: &[Vec2], pos: Vec2, axis: Vec2, station: f32) -> f32 {
    let (mut least, mut most) = (f32::MAX, f32::MIN);
    for (k, a) in corners.iter().enumerate() {
        let b = corners[(k + 1) % corners.len()];
        let (ua, ub) = ((*a - pos).dot(axis) - station, (b - pos).dot(axis) - station);
        if ua * ub <= 0.0 && ua != ub {
            let across = (a.lerp(b, ua / (ua - ub)) - pos).dot(axis.perp());
            (least, most) = (least.min(across), most.max(across));
        }
    }
    most - least
}

/// A Warden's collision outline is narrower at its nose than at its tail, its length along its facing, whichever way
/// it faces (`factions/colonists/units/warden.md > Placeholder stats`, `systems/units.md > UnitCollision > Silhouette
/// Rotation`).
#[test]
fn a_warden_s_outline_is_narrower_at_its_nose_than_at_its_tail_whichever_way_it_faces() {
    let mut t = field().start();
    for facing in [0.0, 0.7, 1.9, 3.1, 4.4, 5.6] {
        t.face(1, facing);
        let corners: Vec<Vec2> = Shape::of(t.sim().object(WARDEN).expect("the Warden"))
            .corners()
            .collect();
        let (pos, axis) = (t.pos(1), facing_vector(facing));
        let (nose, tail) = (
            width_at(&corners, pos, axis, 48.0),
            width_at(&corners, pos, axis, -48.0),
        );
        assert!(
            nose < tail - 1.0,
            "facing {facing}: {nose} su wide at its nose, {tail} su at its tail"
        );
        let along = corners.iter().map(|c| (*c - pos).dot(axis));
        let (front, rear) = (along.clone().fold(f32::MIN, f32::max), along.fold(f32::MAX, f32::min));
        assert!(
            (front - 56.0).abs() < 1e-2 && (rear + 56.0).abs() < 1e-2,
            "facing {facing}: from {rear} to {front} su along it"
        );
    }
}
