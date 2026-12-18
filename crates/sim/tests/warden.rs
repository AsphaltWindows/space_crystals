//! The Warden (`factions/colonists/units/warden.md`): a hover vehicle trained at the Heavy Portal once an Exophysics
//! Engine stands, with two weapons (`systems/mechanics/multiple_weapons.md`): homing antimatter missiles at aircraft
//! and slow, area-blasting torpedoes at the ground, from one 360° turret.
//!
//! Player 1 is the Colonists, player 2 the Cults. Units are spawned directly.

use sc_sim::combat::turret_facing;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, ProductionCommand,
    Reject, SimEvent, SpawnAt, Target, Tick, TilePos, Vec2,
};

use ObjectKind::{Disciple, EgressNode, ExophysicsEngine, HeavyPortal, Sparrow, Warden};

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

fn bank(t: &mut TestSim, crystals: u32) {
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
}

/// A Heavy Portal (1) and an Egress Node (2, Beacon Capacity) of player 1, with 1000 Space Crystals, and an Exophysics
/// Engine (3) if `engine`.
fn portal(engine: bool) -> TestSim {
    let mut b = ScenarioBuilder::new(&flat())
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
        .spawn(HeavyPortal, Some(P1), SpawnAt::Tile(TilePos::new(12, 6)))
        .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 1)));
    if engine {
        b = b.spawn(ExophysicsEngine, Some(P1), SpawnAt::Tile(TilePos::new(20, 6)));
    }
    let mut t = b.start();
    bank(&mut t, 1000);
    t.step().step();
    t
}

fn crystals(t: &TestSim) -> u32 {
    t.sim().player(P1).unwrap().crystals
}

/// E trains a Warden for 175 Space Crystals in 400 frames, with an Exophysics Engine standing; without one the order
/// is refused.
#[test]
fn the_heavy_portal_trains_it_for_175_crystals_in_400_frames_needing_an_exophysics_engine() {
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
    assert_eq!(crystals(&t), before - 175);
    let count = |t: &TestSim| t.sim().objects().filter(|o| o.kind == Warden).count();
    t.run_until(start + 780);
    assert_eq!(count(&t), 0, "not yet");
    t.run_until(start + 840);
    assert_eq!(count(&t), 1);
}

/// The placeholder stats, as the sim holds a spawned one.
#[test]
fn a_warden_has_the_designs_stats() {
    let t = field().start();
    let o = t.sim().object(WARDEN).unwrap();
    assert_eq!((o.max_hp(), o.max_shields()), (Some(180.0), Some(120.0)));
    let unit = Warden.def().unit.as_ref().unwrap();
    let missiles = unit.attack.unwrap();
    assert_eq!(
        (
            missiles.damage,
            missiles.hit_count,
            missiles.hit_interval,
            missiles.range
        ),
        (8.0, 4, 4, 6.0)
    );
    let torpedoes = unit.second_attack.unwrap();
    assert_eq!(
        (torpedoes.damage, torpedoes.range, torpedoes.min_range),
        (100.0, 6.0, 1.0)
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
    assert!(speed(&t) > 3.25, "top speed within a dozen frames: {}", speed(&t));
    t.run_until(80);
    assert!(speed(&t) < 3.525, "at most its MaxSpeed of 3.5 a tick: {}", speed(&t));
    t.order_at(81, P1, &[WARDEN], OrderKind::Stop, false);
    t.run_until(104);
    assert!(speed(&t) < 0.35, "stopped within a dozen frames: {}", speed(&t));
}

fn turn_between(a: f32, b: f32) -> f32 {
    let d = (b - a).rem_euclid(std::f32::consts::TAU);
    d.min(std::f32::consts::TAU - d).to_degrees()
}

/// The hull turns about 8° a frame, and a turn-about takes some twenty-five frames.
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
    for _ in 0..80 {
        t.step();
        steps.push(turn_between(last, facing(&t)));
        last = facing(&t);
    }
    assert!(
        steps.iter().all(|&s| s < 4.025),
        "never faster than 4° a tick: {steps:?}"
    );
    assert!(steps.iter().any(|&s| s > 3.95), "4° a tick: {steps:?}");
    assert!(turn_between(start, last) > 170.0, "round to the west within 80 frames");
}

/// The turret turns about 8° a frame too, with a 360° arc: a target behind it needs no hull turn.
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
        steps.iter().all(|&s| s < 4.025),
        "never faster than 4° a tick: {steps:?}"
    );
    assert!(steps.iter().any(|&s| s > 3.95), "4° a tick: {steps:?}");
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

/// Four homing missiles a salvo, two frames apart, at an aircraft.
#[test]
fn four_homing_missiles_fly_at_an_aircraft() {
    let mut t = field().spawn(Sparrow, Some(P2), east(4.0, 0.0)).start();
    t.order_at(1, P1, &[WARDEN], OrderKind::Attack(id(2)), false);
    t.run(80);
    let shots = launches(&t);
    assert!(shots.len() >= 4, "{shots:?}");
    let salvo = &shots[..4];
    assert!(salvo.iter().all(|s| s.homing && s.target == Some(id(2))), "{salvo:?}");
    assert!(salvo.windows(2).all(|p| p[1].at == p[0].at + 4), "{salvo:?}");
    t.run(20);
    let hits = hit_ids(&t).iter().filter(|&&(_, o)| o == id(2)).count();
    assert!(hits >= 4, "four hits of the salvo: {hits}");
}

/// At a ground unit it fires a slow torpedo that doesn't home, to where the target stood, and blasts a 48 su radius: a
/// unit 40 su from the impact is hit, one 60 su is not.
#[test]
fn a_torpedo_blasts_48_su_round_where_it_lands() {
    let mut t = field()
        .spawn(Disciple, Some(P2), east(5.0, 0.0))
        .spawn(Disciple, Some(P2), east(5.0, 40.0))
        .spawn(Disciple, Some(P2), east(5.0, -60.0))
        .start();
    t.order_at(1, P1, &[WARDEN], OrderKind::Hold, false);
    t.order_at(2, P1, &[WARDEN], OrderKind::Attack(id(2)), false);
    t.run(240);
    let torpedo = launches(&t)[0];
    assert!(!torpedo.homing);
    assert_eq!(torpedo.target, Some(id(2)));
    // 5 grid units at 6 su a frame: some fifty frames of flight.
    let flight = torpedo.lands_at - torpedo.at;
    assert!((90..=120).contains(&flight), "a slow flight: {flight}");
    let (tick, at, radius) = blasts(&t)[0];
    assert_eq!((tick, radius), (torpedo.lands_at, 48.0));
    assert!(at.distance(torpedo.to) < 1.0);
    let hits: Vec<ObjectId> = hit_ids(&t).iter().filter(|h| h.0 == tick).map(|h| h.1).collect();
    assert!(hits.contains(&id(2)) && hits.contains(&id(3)), "{hits:?}");
    assert!(!hits.contains(&id(4)), "60 su off is outside the blast: {hits:?}");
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

/// With an aircraft and a ground unit near, it fires on one at a time: the weapon follows the target, the turret
/// re-aims on a switch, and each weapon keeps its own reload.
#[test]
fn the_target_picks_the_weapon_and_each_weapon_keeps_its_reload() {
    let mut t = field()
        .spawn(Sparrow, Some(P2), east(3.0, 0.0))
        .spawn(Disciple, Some(P2), east(-3.0, 0.0))
        .start();
    let weapon = |t: &TestSim| t.sim().object(WARDEN).unwrap().attack.as_ref().unwrap().weapon;
    let aim = |t: &TestSim| turret_facing(t.sim().object(WARDEN).unwrap()).unwrap();
    // The bearing from the Warden to an object: the aircraft moves, so no fixed angle.
    let bearing = |t: &TestSim, who: u32| {
        let d = t.sim().object(id(who)).unwrap().pos - t.sim().object(WARDEN).unwrap().pos;
        sc_sim::math::atan2(d.y, d.x)
    };
    t.order_at(2, P1, &[WARDEN], OrderKind::Attack(id(2)), false);
    t.run(60);
    let salvo = launches(&t);
    assert_eq!(salvo.len(), 4, "{salvo:?}");
    assert_eq!(weapon(&t), 0);
    assert!(
        turn_between(aim(&t), bearing(&t, 2)) < 3.0,
        "the turret on the aircraft: {}",
        aim(&t).to_degrees()
    );
    let first = salvo[0].at;
    let now = t.sim().tick();
    t.order_at(now + 1, P1, &[WARDEN], OrderKind::Attack(id(3)), false);
    t.run(120);
    assert_eq!(weapon(&t), 1, "the torpedoes for the ground unit");
    assert!(
        turn_between(aim(&t), bearing(&t, 3)) < 3.0,
        "the turret swung round to the ground unit"
    );
    let torpedoes: Vec<Launch> = launches(&t).into_iter().filter(|l| !l.homing).collect();
    assert!(!torpedoes.is_empty());
    let now = t.sim().tick();
    t.order_at(now + 1, P1, &[WARDEN], OrderKind::Attack(id(2)), false);
    t.run(28);
    assert_eq!(weapon(&t), 0, "the missiles again for the aircraft");
    let next = launches(&t)
        .into_iter()
        .filter(|l| l.homing)
        .nth(4)
        .expect("a second salvo");
    assert!(
        next.at >= first + 60,
        "the missiles' own reload was kept: {} after {first}",
        next.at
    );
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
