//! The Star Portal (`factions/colonists/structures/star_portal.md`), the Heavy Portal's upgrade, and the Talon
//! (`factions/colonists/units/talon.md`) it trains: a glider with a turret and a plasma bolt that can't miss, at air and
//! ground.
//!
//! Player 1 is the Colonists, player 2 the Cults. Units are spawned directly, with auto-targeting off, except where a
//! test says otherwise.

use sc_sim::defs::Domain;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    BuildingOrientation, Command, ConstructionCommand, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind,
    PlayerCommand, PlayerId, ProductionCommand, Reject, SimEvent, SpawnAt, Target, Tick, TilePos, UpgradeCommand, Vec2,
};

use ObjectKind::{Beacon, EgressNode, HeavyPortal, Lancer, Recruit, Sparrow, StarPortal, Talon};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn point(x: f32, y: f32) -> SpawnAt {
    SpawnAt::Point(Vec2::new(x, y))
}

fn field(w: usize, h: usize) -> ScenarioBuilder {
    ScenarioBuilder::new(&vec![".".repeat(w); h].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
}

fn quiet(mut t: TestSim) -> TestSim {
    t.without_auto_targeting();
    t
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

fn production(portal: u32, command: ProductionCommand) -> Command {
    Command::Production {
        objects: vec![id(portal)],
        command,
    }
}

fn upgrade(portal: u32, command: UpgradeCommand) -> Command {
    Command::Upgrade {
        objects: vec![id(portal)],
        command,
    }
}

fn validate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
}

fn crystals(t: &TestSim) -> u32 {
    t.sim().player(P1).unwrap().crystals
}

fn kind(t: &TestSim, n: u32) -> ObjectKind {
    t.sim().object(id(n)).unwrap().kind
}

/// A Heavy Portal (1) and an Egress Node (2, Beacon Capacity) of player 1 with 1000 Space Crystals.
fn portal() -> TestSim {
    let mut t = field(40, 20)
        .spawn(HeavyPortal, Some(P1), SpawnAt::Tile(TilePos::new(12, 6)))
        .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 1)))
        .start();
    bank(&mut t, 1000);
    t.step().step();
    t
}

/// V on a Heavy Portal costs 200 Space Crystals; for 640 frames it is still a Heavy Portal that trains nothing; then it
/// is a Star Portal, in place, with the Heavy Portal's damage kept.
#[test]
fn a_heavy_portal_upgrades_to_a_star_portal_for_200_crystals_in_640_frames() {
    let mut t = portal();
    t.at(t.sim().tick() + 1, P1, upgrade(1, UpgradeCommand::Start));
    t.step();
    assert_eq!(crystals(&t), 800);
    t.run(300);
    assert_eq!(kind(&t, 1), HeavyPortal);
    assert!(matches!(
        validate(&t, production(1, ProductionCommand::Train(Lancer))),
        Err(Reject::Upgrading(_))
    ));
    t.run(338);
    assert_eq!(kind(&t, 1), HeavyPortal, "still a Heavy Portal a frame before the end");
    t.run(3);
    let o = t.sim().object(id(1)).unwrap();
    assert_eq!(o.kind, StarPortal);
    assert_eq!((o.max_hp(), o.max_shields()), (Some(450.0), Some(35.0)));
    assert!(
        validate(&t, upgrade(1, UpgradeCommand::Start)).is_err(),
        "no stage after it"
    );
    assert_eq!(validate(&t, production(1, ProductionCommand::Train(Talon))), Ok(()));
    assert!(
        validate(&t, production(1, ProductionCommand::Train(Lancer))).is_err(),
        "the vehicles are the Heavy Portal's"
    );
}

/// A Beacon can't warp a Star Portal in: it is only an upgrade.
#[test]
fn a_star_portal_is_not_warped_in() {
    let mut t = field(30, 20)
        .spawn(Beacon, Some(P1), SpawnAt::Tile(TilePos::new(12, 8)))
        .start();
    bank(&mut t, 1000);
    t.step().step();
    let warp = Command::Construction {
        objects: vec![id(1)],
        command: ConstructionCommand::WarpIn {
            kind: StarPortal,
            orientation: BuildingOrientation::default(),
        },
    };
    assert!(validate(&t, warp).is_err());
}

/// A Talon trained at a Star Portal costs 175 Space Crystals and 400 frames, and comes out of the doorway flying, a
/// glider that circles from the start and never lands.
#[test]
fn the_star_portal_trains_a_talon_for_175_crystals_in_400_frames_and_it_leaves_flying() {
    let mut t = quiet(
        field(40, 20)
            .spawn(StarPortal, Some(P1), SpawnAt::Tile(TilePos::new(12, 6)))
            .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 1)))
            .start(),
    );
    bank(&mut t, 500);
    t.at(2, P1, production(1, ProductionCommand::Train(Talon)));
    t.step().step().step();
    assert_eq!(crystals(&t), 500 - 175);
    let talons = |t: &TestSim| t.sim().objects().filter(|o| o.kind == Talon).count();
    t.run_until(2 + 390);
    assert_eq!(talons(&t), 0, "not yet");
    t.run_until(2 + 400 + 20);
    assert_eq!(talons(&t), 1, "trained");
    let def = Talon.def().unit.as_ref().unwrap();
    assert_eq!(def.base_def().domain, Domain::Air);
    assert_eq!(def.beacon_capacity_cost, Some(3));
    let speed = t.mover(3).momentum.length();
    assert!(speed >= 5.0 - 1e-3, "it flies, never at rest: {speed}");
    t.run(300);
    let speed = t.mover(3).momentum.length();
    assert!((speed - 5.0).abs() < 1e-3, "it circles at IdleSpeed: {speed}");
}

/// Every hit so far: its tick, its attacker, its target and the HP it took.
fn hits(t: &TestSim) -> Vec<(Tick, u32, u32, f32)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Hit {
                attacker,
                target,
                damage,
                ..
            } => Some((*tick, attacker.0, target.0, damage)),
            _ => None,
        })
        .collect()
}

/// A Talon (1) 500 su west of `target` (2) of player 2, ordered to attack it at tick 1.
fn duel(target: ObjectKind) -> TestSim {
    let mut t = quiet(
        field(60, 30)
            .spawn(Talon, Some(P1), point(600.0, 960.0))
            .spawn(target, Some(P2), point(1100.0, 960.0))
            .start(),
    );
    t.order_at(1, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    t
}

/// It attacks a ground unit: every bolt is 8 against a PointArmor of 0 and lands, and the bolts of a pass are 10
/// frames apart.
#[test]
fn it_shoots_a_ground_unit_a_bolt_every_10_frames_and_never_misses() {
    let mut t = duel(Recruit);
    t.run(100);
    let shots = hits(&t);
    assert!(shots.len() >= 3, "{shots:?}");
    assert!(
        shots
            .iter()
            .all(|&(_, attacker, target, damage)| (attacker, target, damage) == (1, 2, 8.0))
    );
    let gaps: Vec<Tick> = shots.windows(2).map(|w| w[1].0 - w[0].0).collect();
    assert!(gaps.iter().all(|&gap| gap >= 10), "{gaps:?}");
    assert!(gaps.iter().all(|&gap| gap == 10), "{gaps:?}");
    assert!(
        t.sim()
            .object(id(2))
            .is_some_and(|o| o.hp == Some(40.0 - 8.0 * shots.len() as f32))
    );
}

/// It attacks an aircraft too: a Sparrow (50 HP, no armour) takes bolts of 8 until it is dead.
#[test]
fn it_shoots_an_aircraft() {
    let mut t = duel(Sparrow);
    // It loses sight of its target past the pass, so its order ends: it is given again until the Sparrow is dead.
    for round in 1..=12 {
        t.run(100);
        let tick = t.sim().tick() + 1;
        t.order_at(tick, P1, &[id(1)], OrderKind::Attack(id(2)), false);
        if t.sim().object(id(2)).is_none() {
            break;
        }
        assert!(round < 12, "the Sparrow is still alive");
    }
    let shots = hits(&t);
    assert!(shots.len() >= 7, "{shots:?}");
    assert!(
        shots
            .iter()
            .all(|&(_, attacker, target, damage)| (attacker, target, damage) == (1, 2, 8.0))
    );
    assert!(t.sim().object(id(2)).is_none(), "7 bolts of 8 kill a Sparrow's 50 HP");
}

/// At full speed, its tightest turn has a radius of v² / a = 11² / 0.4, about 300 su.
#[test]
fn its_full_speed_turn_has_a_radius_of_about_300_su() {
    let mut t = quiet(field(80, 40).spawn(Talon, Some(P1), point(300.0, 1000.0)).start());
    t.order_at(
        1,
        P1,
        &[id(1)],
        OrderKind::Move(Target::Point(Vec2::new(5000.0, 1000.0))),
        false,
    );
    t.run(60);
    assert!((t.mover(1).momentum.length() - 11.0).abs() < 1e-3);
    let y = t.pos(1).y;
    let tick = t.sim().tick() + 1;
    t.order_at(
        tick,
        P1,
        &[id(1)],
        OrderKind::Move(Target::Point(Vec2::new(20.0, y + 1.0))),
        false,
    );
    let mut widest: f32 = 0.0;
    for _ in 0..100 {
        t.step();
        assert!((t.mover(1).momentum.length() - 11.0).abs() < 1e-3);
        widest = widest.max(t.pos(1).y - y);
    }
    assert!((widest / 2.0 - 302.5).abs() < 3.0, "{widest}");
}

/// Put on Hold at full speed, it circles where it was, and fires only at what comes into its range: the Recruit 100 su
/// south, not the one 500 su north.
#[test]
fn on_hold_it_circles_there_and_fires_only_at_what_comes_into_range() {
    let mut t = quiet(field(64, 30).spawn(Talon, Some(P1), point(300.0, 960.0)).start());
    t.order_at(
        1,
        P1,
        &[id(1)],
        OrderKind::Move(Target::Point(Vec2::new(3800.0, 960.0))),
        false,
    );
    t.run(60);
    let at = t.pos(1);
    t.order_at(t.sim().tick() + 1, P1, &[id(1)], OrderKind::Hold, false);
    t.run(16 * 15);
    assert_eq!(t.mover(1).orbit, Some(at));
    let tick = t.sim().tick() + 1;
    t.debug_at(tick, DebugCommand::SetAutoTargeting { on: true })
        .spawn_unit_at(tick, Recruit, P2, at + Vec2::new(0.0, -500.0))
        .spawn_unit_at(tick, Recruit, P2, at + Vec2::new(0.0, 100.0));
    t.run(16 * 30);
    let shot: Vec<u32> = hits(&t).into_iter().map(|(_, _, target, _)| target).collect();
    assert!(shot.contains(&3), "it shoots the Recruit in range: {shot:?}");
    assert!(!shot.contains(&2), "never the one out of range: {shot:?}");
    assert_eq!(
        t.sim()
            .object(id(1))
            .unwrap()
            .orders
            .as_ref()
            .and_then(|o| o.current.as_ref().map(|c| c.order.kind)),
        Some(OrderKind::Hold)
    );
}

/// Idle, it circles its orbit on a circle of 1.5 grid units (96 su) while the other Gliders keep 1: a Sparrow's is 64.
#[test]
fn idle_it_circles_at_96_su_from_its_orbit() {
    let mut t = quiet(
        field(60, 30)
            .spawn(Talon, Some(P1), point(900.0, 960.0))
            .spawn(Sparrow, Some(P1), point(900.0, 1500.0))
            .start(),
    );
    t.run(400);
    for (n, radius) in [(1, 96.0), (2, 64.0)] {
        let orbit = t.mover(n).orbit.expect("an orbit");
        for _ in 0..200 {
            t.step();
            let off = (t.pos(n) - orbit).length();
            assert!((off - radius).abs() < 4.0, "#{n}: {off} su from its orbit");
        }
    }
}
