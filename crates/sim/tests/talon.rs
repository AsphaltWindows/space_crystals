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

use ObjectKind::{Beacon, EgressNode, HeavyPortal, Lancer, Recruit, Rocketman, Sparrow, StarPortal, Talon};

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

/// V on a Heavy Portal costs its 100 Essence, charged as 100 Space Crystals
/// (`sc_sim::defs::ColonistsRules::refined_as_crystals`); for 640 frames it is still a Heavy Portal that trains
/// nothing; then it is a Star Portal, in place, with the Heavy Portal's damage kept.
#[test]
fn a_heavy_portal_upgrades_to_a_star_portal_for_100_crystals_in_640_frames() {
    let mut t = portal();
    t.at(t.sim().tick() + 1, P1, upgrade(1, UpgradeCommand::Start));
    t.step();
    assert_eq!(crystals(&t), 900);
    t.run(600);
    assert_eq!(kind(&t, 1), HeavyPortal);
    assert!(matches!(
        validate(&t, production(1, ProductionCommand::Train(Lancer))),
        Err(Reject::Upgrading(_))
    ));
    t.run(676);
    assert_eq!(kind(&t, 1), HeavyPortal, "still a Heavy Portal a frame before the end");
    t.run(6);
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
    t.run_until(2 + 780);
    assert_eq!(talons(&t), 0, "not yet");
    t.run_until(2 + 800 + 40);
    assert_eq!(talons(&t), 1, "trained");
    let def = Talon.def().unit.as_ref().unwrap();
    assert_eq!(def.base_def().domain, Domain::Air);
    assert_eq!(def.beacon_capacity_cost, Some(3));
    let speed = t.mover(3).momentum.length();
    assert!(speed >= 2.5 - 1e-3, "it flies, never at rest: {speed}");
    t.run(600);
    let speed = t.mover(3).momentum.length();
    assert!((speed - 2.5).abs() < 1e-3, "it circles at IdleSpeed: {speed}");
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
    t.run(200);
    let shots = hits(&t);
    assert!(shots.len() >= 3, "{shots:?}");
    assert!(
        shots
            .iter()
            .all(|&(_, attacker, target, damage)| (attacker, target, damage) == (1, 2, 8.0))
    );
    let gaps: Vec<Tick> = shots.windows(2).map(|w| w[1].0 - w[0].0).collect();
    assert!(gaps.iter().all(|&gap| gap >= 20), "{gaps:?}");
    assert!(gaps.iter().all(|&gap| gap == 20), "{gaps:?}");
    assert!(
        t.sim()
            .object(id(2))
            .is_some_and(|o| o.hp == Some(45.0 - 8.0 * shots.len() as f32))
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
    t.run(120);
    assert!((t.mover(1).momentum.length() - 5.5).abs() < 1e-3);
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
    for _ in 0..200 {
        t.step();
        assert!((t.mover(1).momentum.length() - 5.5).abs() < 1e-3);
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
    t.run(120);
    let at = t.pos(1);
    t.order_at(t.sim().tick() + 1, P1, &[id(1)], OrderKind::Hold, false);
    t.run(32 * 15);
    assert_eq!(t.mover(1).orbit, Some(at));
    let tick = t.sim().tick() + 1;
    t.debug_at(tick, DebugCommand::SetAutoTargeting { on: true })
        .spawn_unit_at(tick, Recruit, P2, at + Vec2::new(0.0, -500.0))
        .spawn_unit_at(tick, Recruit, P2, at + Vec2::new(0.0, 100.0));
    t.run(32 * 30);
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
    t.run(800);
    for (n, radius) in [(1, 96.0), (2, 64.0)] {
        let orbit = t.mover(n).orbit.expect("an orbit");
        for _ in 0..400 {
            t.step();
            let off = (t.pos(n) - orbit).length();
            assert!((off - radius).abs() < 4.0, "#{n}: {off} su from its orbit");
        }
    }
}

/// A 60 x 28 tile field (3840 x 1792 su) of player 1 (the Colonists) against player 2 (GDO), auto-targeting on.
fn against_gdo() -> ScenarioBuilder {
    ScenarioBuilder::new(&vec![".".repeat(60); 28].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Gdo)
}

/// The point among [`among_rocketmen`]'s Rocketmen.
const AMONG: Vec2 = Vec2::new(992.0, 1600.0);

/// A Talon (1) facing east 300 su north of [`AMONG`], between three Rocketmen of player 2 (2 to 4), all in its sight,
/// given `order` at tick 1.
fn among_rocketmen(order: OrderKind) -> TestSim {
    let mut t = against_gdo()
        .spawn(Talon, Some(P1), SpawnAt::Point(AMONG - Vec2::new(0.0, 300.0)))
        .spawn(Rocketman, Some(P2), point(928.0, 1568.0))
        .spawn(Rocketman, Some(P2), point(1056.0, 1568.0))
        .spawn(Rocketman, Some(P2), point(992.0, 1696.0))
        .start();
    t.order_at(1, P1, &[id(1)], order, false);
    t
}

/// The Talon's hits in [`among_rocketmen`]'s first 440 ticks. Measured, on both orders: its first three in ticks 377,
/// 397 and 417. The Rocketmen step after it as it flies off, their Range measured along the line to its silhouette
/// (`systems/combat.md > Range Measurement`), and its first loop comes round that late.
fn hits_among_rocketmen(order: OrderKind) -> usize {
    let mut t = among_rocketmen(order);
    t.run(440);
    hits(&t).iter().filter(|&&(_, attacker, _, _)| attacker == 1).count()
}

/// Its Attack on a Rocketman it flies past abeam loops round for passes (`systems/controls/command_behaviors.md >
/// AttackingObject`, GliderMovement exception) and hits it.
#[test]
fn its_attack_on_a_rocketman_abeam_loops_round_and_hits() {
    assert!(hits_among_rocketmen(OrderKind::Attack(id(3))) >= 3);
}

/// On an Attack-move onto a point among Rocketmen it sees, it makes strafing runs on them as an Attack would
/// (`systems/controls/command_behaviors.md > AttackMovingToLocation`, GliderMovement exception: the leash is measured
/// on the target), and keeps on until they are destroyed or it is.
#[test]
fn on_attack_move_it_makes_strafing_runs_on_the_rocketmen_it_sees() {
    assert!(hits_among_rocketmen(OrderKind::AttackMove(AMONG)) >= 3);
    let mut t = among_rocketmen(OrderKind::AttackMove(AMONG));
    let alive = |t: &TestSim, n: u32| t.sim().object(id(n)).is_some();
    let over = (0..3000).find(|_| {
        t.step();
        !alive(&t, 1) || (2..=4).all(|n| !alive(&t, n))
    });
    assert!(over.is_some(), "the fight never ended");
}

/// A GDO Dragonfly (1) on an Attack-move onto a point among three Sparrows of player 2 fires its missile at them and
/// hits (`systems/controls/command_behaviors.md > AttackMovingToLocation`, GliderMovement exception). The Sparrows
/// take it on and swing wide of it, and it keeps its target while that stays within the leash, so its one missile
/// leaves only once a strafing run lines it up, some 600 ticks in.
#[test]
fn a_dragonfly_on_attack_move_among_sparrows_fires_and_hits() {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(60); 28].join("\n"))
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Cults)
        .spawn(
            ObjectKind::Dragonfly,
            Some(P1),
            SpawnAt::Point(AMONG - Vec2::new(0.0, 300.0)),
        )
        .spawn(Sparrow, Some(P2), point(928.0, 1568.0))
        .spawn(Sparrow, Some(P2), point(1056.0, 1568.0))
        .spawn(Sparrow, Some(P2), point(992.0, 1696.0))
        .start();
    t.order_at(1, P1, &[id(1)], OrderKind::AttackMove(AMONG), false);
    t.run(1600);
    assert!(hits(&t).iter().any(|&(_, attacker, _, _)| attacker == 1));
}

/// The map's south edge on [`against_gdo`]'s field.
const SOUTH_EDGE: f32 = 1792.0;

/// The deepest the Talon (1) flies past the map's south edge over `ticks`.
fn deepest(t: &mut TestSim, ticks: Tick) -> f32 {
    let mut deepest = f32::MIN;
    for _ in 0..ticks {
        t.step();
        deepest = deepest.max(t.pos(1).y - SOUTH_EDGE);
    }
    deepest
}

/// Its attack run flown south at full speed on a Rocketman one tile inside the south edge turns back once past the
/// edge, going out about its turning radius (`systems/units.md > Air Collision`, Map edge).
#[test]
fn its_attack_run_at_full_speed_on_the_map_edge_turns_back_at_once_past_it() {
    let x = 1500.0;
    let mut t = quiet(
        against_gdo()
            .spawn(Talon, Some(P1), point(x, 200.0))
            .spawn(Rocketman, Some(P2), point(x, SOUTH_EDGE - 64.0))
            .start(),
    );
    t.order_at(
        1,
        P1,
        &[id(1)],
        OrderKind::Move(Target::Point(Vec2::new(x, 1700.0))),
        false,
    );
    t.run(105);
    let tick = t.sim().tick() + 1;
    t.order_at(tick, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    // Its full speed turning radius (`its_full_speed_turn_has_a_radius_of_about_300_su`), plus a tile for the tick's
    // flight on which it crosses the edge and its heading a little off square to it: one U-turn out, no straight course.
    let deepest = deepest(&mut t, 720);
    assert!(deepest <= 302.0 + 64.0, "{deepest}");
}

/// Its attack run on a Deployment Center goes past the south edge and comes in again, never farther out than its turning
/// circle takes it (`systems/units.md > UnitCollision > Air Collision`, Map edge): over 2000 ticks it crosses the edge out
/// and back at least twice. A turn toward its target may curve outward first, its circle's centre beyond the edge, so
/// its deepest point is bounded by two full speed turning radii, not one.
#[test]
fn its_attack_run_past_the_map_edge_comes_in_again() {
    let x = 1600.0;
    let mut t = quiet(
        against_gdo()
            .spawn(Talon, Some(P1), point(x, 200.0))
            .spawn(
                ObjectKind::DeploymentCenter,
                Some(P2),
                SpawnAt::Tile(TilePos::new(23, 23)),
            )
            .start(),
    );
    t.order_at(
        1,
        P1,
        &[id(1)],
        OrderKind::Move(Target::Point(Vec2::new(x, 1700.0))),
        false,
    );
    t.run(105);
    let tick = t.sim().tick() + 1;
    t.order_at(tick, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    let (mut deepest, mut passes, mut outside) = (f32::MIN, 0, false);
    for _ in 0..2000 {
        t.step();
        let past = t.pos(1).y - SOUTH_EDGE;
        deepest = deepest.max(past);
        if past > 0.0 && !outside {
            passes += 1;
        }
        outside = past > 0.0;
    }
    // Two full speed turning radii (`its_full_speed_turn_has_a_radius_of_about_300_su`), plus a tile for the ticks of
    // flight around the crossing; measured up to 521.
    assert!(deepest <= 2.0 * 302.0 + 64.0, "{deepest}");
    assert!(passes >= 2, "past the edge {passes} times");
}

/// Idle, circling its orbit one tile inside the south edge, it goes out only a little (`systems/units.md > Air
/// Collision`, Map edge).
#[test]
fn idle_circling_one_tile_inside_the_map_edge_it_goes_out_only_a_little() {
    let x = 1500.0;
    let mut t = quiet(against_gdo().spawn(Talon, Some(P1), point(x, 1000.0)).start());
    let orbit = Vec2::new(x, SOUTH_EDGE - 64.0);
    t.order_at(1, P1, &[id(1)], OrderKind::Move(Target::Point(orbit)), false);
    let deepest = deepest(&mut t, 900);
    assert!(deepest <= 40.0, "{deepest}");
}

/// Moved to a point on the south edge, it arrives and circles there, going out no farther than its 96 su circle
/// (`systems/units.md > Air Collision`, Map edge).
#[test]
fn moved_to_a_point_on_the_map_edge_it_goes_out_no_farther_than_its_circle() {
    let x = 1500.0;
    let mut t = quiet(against_gdo().spawn(Talon, Some(P1), point(x, 600.0)).start());
    t.order_at(
        1,
        P1,
        &[id(1)],
        OrderKind::Move(Target::Point(Vec2::new(x, SOUTH_EDGE))),
        false,
    );
    let deepest = deepest(&mut t, 900);
    assert!(deepest <= 104.0, "{deepest}");
}
