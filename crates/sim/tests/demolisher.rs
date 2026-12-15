//! The Demolisher (`factions/colonists/units/demolisher.md`): a tracked vehicle trained at the Heavy Portal once a
//! Structural Analyzer stands, with a ground-only beam that out-ranges the static anti-ground defences and ramps with
//! the time it is held (`systems/mechanics/damage_ramp.md`).
//!
//! Player 1 is the Colonists, player 2 the Cults. Units are spawned directly.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, ProductionCommand,
    Reject, Shape, SimEvent, SpawnAt, Tick, TilePos, Vec2,
};

use ObjectKind::{
    Demolisher, EgressNode, HeavyPortal, LaserTurret, MissileTurret, PlasmaTurret, Sparrow, StructuralAnalyzer, Tunnel,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn point(x: f32, y: f32) -> SpawnAt {
    SpawnAt::Point(Vec2::new(x, y))
}

fn flat() -> String {
    vec![".".repeat(40); 14].join("\n")
}

fn field(map: &str) -> ScenarioBuilder {
    ScenarioBuilder::new(map)
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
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

/// Every hit so far: its tick, its attacker, its target and the HP and Shields it took together.
fn hits(t: &TestSim) -> Vec<(Tick, u32, u32, f32)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Hit {
                attacker,
                target,
                damage,
                shield_damage,
            } => Some((*tick, attacker.0, target.0, damage + shield_damage)),
            _ => None,
        })
        .collect()
}

/// A Heavy Portal (1) and an Egress Node (2, Beacon Capacity) of player 1, with 1000 Space Crystals, and a Structural
/// Analyzer (3) if `analyzer`.
fn portal(analyzer: bool) -> TestSim {
    let mut b = field(&flat())
        .spawn(HeavyPortal, Some(P1), SpawnAt::Tile(TilePos::new(12, 6)))
        .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 1)));
    if analyzer {
        b = b.spawn(StructuralAnalyzer, Some(P1), SpawnAt::Tile(TilePos::new(20, 6)));
    }
    let mut t = b.start();
    bank(&mut t, 1000);
    t.step().step();
    t
}

fn crystals(t: &TestSim) -> u32 {
    t.sim().player(P1).unwrap().crystals
}

/// R trains a Demolisher for 250 Space Crystals in 560 frames, with a Structural Analyzer standing; without one the
/// order is refused.
#[test]
fn the_heavy_portal_trains_it_for_250_crystals_in_560_frames_needing_a_structural_analyzer() {
    let t = portal(false);
    assert_eq!(
        validate(&t, production(1, ProductionCommand::Train(Demolisher))),
        Err(Reject::Requires(StructuralAnalyzer))
    );
    let mut t = portal(true);
    assert_eq!(
        validate(&t, production(1, ProductionCommand::Train(Demolisher))),
        Ok(())
    );
    let before = crystals(&t);
    t.at(
        t.sim().tick() + 1,
        P1,
        production(1, ProductionCommand::Train(Demolisher)),
    );
    t.step();
    let start = t.sim().tick();
    assert_eq!(crystals(&t), before - 250);
    let count = |t: &TestSim| t.sim().objects().filter(|o| o.kind == Demolisher).count();
    t.run_until(start + 550);
    assert_eq!(count(&t), 0, "not yet");
    t.run_until(start + 580);
    assert_eq!(count(&t), 1);
}

/// The placeholder stats, as the sim holds a spawned one.
#[test]
fn a_demolisher_has_the_designs_stats() {
    let t = field(&flat()).spawn(Demolisher, Some(P1), point(600.0, 400.0)).start();
    let o = t.sim().object(id(1)).unwrap();
    assert_eq!((o.max_hp(), o.max_shields()), (Some(400.0), Some(200.0)));
    let attack = Demolisher.def().unit.as_ref().unwrap().attack.unwrap();
    assert_eq!((attack.damage, attack.range), (6.0, 8.0));
    assert_eq!(attack.ramp.map(|r| (r.time, r.cap)), Some((80, 3.0)));
}

/// A Demolisher (1) of player 1 at x = 400 su and a `kind` (2) of player 2 on tile column `column`, 2x2, on `map`
/// (auto-targeting on, so that a turret fires at it if it can reach); the Demolisher is ordered to attack it. Its
/// edge is `column` x 64 - 440 su from the Demolisher's.
fn siege(kind: ObjectKind, column: i32, map: &str) -> TestSim {
    let mut b = field(map).spawn(Demolisher, Some(P1), point(400.0, 448.0)).spawn(
        kind,
        Some(P2),
        SpawnAt::Tile(TilePos::new(column, 6)),
    );
    if kind == LaserTurret {
        // It rises and fires only while its Tunnel's area stands, 5 tiles west of it.
        b = b.spawn(Tunnel, Some(P2), SpawnAt::Tile(TilePos::new(column - 5, 8)));
        if column >= 12 {
            // It is hidden while lowered and rises only for a target in its own Range: a bait of player 1, a second
            // Demolisher, stands 3 grid units from it, so that the first sees it raised.
            b = b.spawn(Demolisher, Some(P1), point((column as f32 + 0.5) * 64.0 - 192.0, 448.0));
        }
    }
    let mut t = b.start();
    t.order_at(60, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    t
}

/// It burns each turret down from 7.75 grid units (centre to centre, a turret on tile column 13) on `map`, and none of
/// them can reach it.
fn assert_outranges_the_turrets(map: &str) {
    for (kind, column) in [(PlasmaTurret, 13), (MissileTurret, 13), (LaserTurret, 12)] {
        let mut t = siege(kind, column, map);
        t.run(120);
        let shots = hits(&t);
        assert!(
            shots.iter().any(|&(_, a, tg, _)| (a, tg) == (1, 2)),
            "{kind:?} was never hit"
        );
        assert!(
            shots.iter().all(|&(_, a, tg, _)| tg != 1 || a == 1),
            "{kind:?} reached it: {shots:?}"
        );
    }
}

/// From 7.75 grid units it attacks each static anti-ground turret, and none of them can reach it.
#[test]
fn it_out_ranges_the_static_anti_ground_defences() {
    assert_outranges_the_turrets(&flat());
}

/// The Plasma Turret and the Laser Turret do fire at the Demolisher once it is in the turret's reach (a column nearer): the test above is not
/// vacuous.
#[test]
fn the_turrets_do_fire_when_it_is_in_their_reach() {
    for (kind, column) in [(PlasmaTurret, 10), (LaserTurret, 9)] {
        let mut t = siege(kind, column, &flat());
        t.run(400);
        assert!(hits(&t).iter().any(|&(_, a, tg, _)| (a, tg) == (2, 1)), "{kind:?}");
    }
}

/// A Missile Turret fires at the Demolisher too, once it is powered: a Generator of its owner stands (with none
/// generated the Power ratio is 0 and a turret never fires, as `defense_system` has it; unpowered, it never fired at
/// the Demolisher at any distance). The turret stands on tile column 10, 4.75 grid units from it (centre to centre) on
/// level ground, inside the turret's own Range: its missile launches and hits.
#[test]
fn a_powered_missile_turret_fires_at_a_demolisher_within_its_range() {
    let launches = |t: &TestSim| {
        (t.events().iter())
            .filter(|(_, e)| matches!(e, SimEvent::ProjectileLaunched { shooter, .. } if *shooter == id(2)))
            .count()
    };
    let scene = |powered: bool| {
        let mut b = field(&flat()).spawn(Demolisher, Some(P1), point(400.0, 448.0)).spawn(
            MissileTurret,
            Some(P2),
            SpawnAt::Tile(TilePos::new(10, 6)),
        );
        if powered {
            b = b.spawn(ObjectKind::Generator, Some(P2), SpawnAt::Tile(TilePos::new(1, 1)));
        }
        let mut t = b.start();
        t.order_at(60, P1, &[id(1)], OrderKind::Attack(id(2)), false);
        t.run(150);
        t
    };
    let t = scene(true);
    assert!(launches(&t) > 0, "the turret never launched a missile");
    assert!(
        hits(&t).iter().any(|&(_, a, tg, _)| (a, tg) == (2, 1)),
        "its missiles never hit"
    );
    assert_eq!(launches(&scene(false)), 0, "unpowered, it fires");
}

/// 40 x 14 tiles; level 1 from tile 4 east.
fn high_ground() -> String {
    let level = vec![format!("{}{}", "0".repeat(4), "1".repeat(37)); 15].join("\n");
    format!("{}\n\n{level}\n", flat())
}

/// On high ground with the turrets on the same level the elevation modifier is 0, and nothing changes.
#[test]
fn it_out_ranges_turrets_on_the_same_high_ground() {
    assert_outranges_the_turrets(&high_ground());
}

/// With auto-targeting on, a Sparrow in its Range is left alone.
#[test]
fn it_ignores_aircraft() {
    let mut t = field(&flat())
        .spawn(Demolisher, Some(P1), point(600.0, 448.0))
        .spawn(Sparrow, Some(P2), point(900.0, 448.0))
        .start();
    t.run(100);
    assert!(hits(&t).iter().all(|&(_, a, _, _)| a != 1));
}

/// A Demolisher (1) of player 1 facing two Demolishers of player 2 (2 and 3), 4 grid units east, either side of its line.
fn ramp_scene() -> TestSim {
    let mut t = field(&flat())
        .spawn(Demolisher, Some(P1), point(400.0, 448.0))
        .spawn(Demolisher, Some(P2), point(800.0, 400.0))
        .spawn(Demolisher, Some(P2), point(800.0, 500.0))
        .start();
    t.without_auto_targeting();
    t.order_at(1, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    t
}

/// Its hits on one target climb from 6 to 18 over 80 frames (on the target's Shields, which take them whole), and fall
/// back to 6 on a switch to another target.
#[test]
fn its_hits_climb_with_the_time_held_and_fall_back_on_a_switch() {
    let mut t = ramp_scene();
    t.run(100);
    let held = hits(&t);
    let (first, _, _, damage) = held[0];
    assert_eq!(damage, 6.0);
    for &(tick, attacker, target, damage) in &held {
        let expected = 6.0 * (1.0 + 2.0 * ((tick - first) as f32 / 80.0).min(1.0));
        assert_eq!((attacker, target), (1, 2));
        assert!(
            (damage - expected).abs() < 1e-3,
            "tick {tick}: {damage} against {expected}"
        );
    }
    assert_eq!(held.last().unwrap().3, 18.0, "the cap");
    let now = t.sim().tick();
    t.order_at(now + 1, P1, &[id(1)], OrderKind::Attack(id(3)), false);
    t.run(40);
    let all = hits(&t);
    let switched = all
        .iter()
        .find(|&&(_, _, target, _)| target == 3)
        .expect("it hit the other");
    assert_eq!(switched.3, 6.0, "the ramp starts again");
}

/// `systems/combat.md > Range Measurement`: its Range is measured from its centre, as its SightRange is (8 grid units
/// each), so alone on level ground it sees a target at the far end of its Range and keeps attacking it. Ordered to
/// attack a Demolisher of player 2 whose near edge lies 512 su east of its centre (the tile there is seen: its centre
/// is 512 su off), it fires from where it stands, every few ticks to the end of the run, and still sees it then. 1 su
/// further the target is out of its Range: it closes in to fire.
#[test]
fn alone_on_level_ground_it_sees_a_target_at_the_far_end_of_its_range_and_keeps_attacking() {
    // Its centre on the centre of tile (6, 7); the target faces east too, 40 su from its centre to its near edge.
    let at = Vec2::new(416.0, 480.0);
    for beyond in [0.0, 1.0] {
        let mut t = field(&flat())
            .spawn(Demolisher, Some(P1), SpawnAt::Point(at))
            .spawn(Demolisher, Some(P2), point(at.x + 512.0 + beyond + 40.0, at.y))
            .start();
        t.without_auto_targeting();
        t.order_at(1, P1, &[id(1)], OrderKind::Attack(id(2)), false);
        let distance = |t: &TestSim| {
            let shape = |n| {
                let o = t.sim().object(id(n)).unwrap();
                Shape::silhouette(o.kind, o.pos, o.facing)
            };
            shape(1).range_to(&shape(2))
        };
        assert_eq!(distance(&t), 512.0 + beyond, "placed");
        t.run_until(200);
        let shots: Vec<Tick> = (hits(&t).into_iter())
            .filter(|&(_, attacker, target, _)| (attacker, target) == (1, 2))
            .map(|(tick, ..)| tick)
            .collect();
        assert!(shots.len() > 5, "{beyond}: {shots:?}");
        let moved = t.sim().object(id(1)).unwrap().pos != at;
        if beyond == 0.0 {
            assert!(!moved, "it fires from where it stands");
            assert!(shots.windows(2).all(|w| w[1] - w[0] <= 16), "{shots:?}");
            assert!(shots.last().unwrap() + 16 >= 200, "to the end: {shots:?}");
            assert!(t.sim().vision().sees(P1, t.sim().object(id(2)).unwrap()));
        } else {
            assert!(moved, "it closes in");
            assert!(distance(&t) <= 512.0);
        }
    }
}

/// 40 x 14 tiles; level 1 from tile 8 east, so the Demolisher stands low and the turret high.
fn uphill() -> String {
    let level = vec![format!("{}{}", "0".repeat(8), "1".repeat(33)); 15].join("\n");
    format!("{}\n\n{level}\n", flat())
}

/// The open question of firing uphill (`artifacts/director/questions/`, the Demolisher firing uphill), pinned as built:
/// from low ground the Demolisher's range against a Plasma Turret on high ground is the same as the turret's against
/// it, so with a turret on tile column 12 (each measured from its own centre to the other's shape,
/// `systems/combat.md > Range Measurement`) both fire and with one on column 13 neither does.
/// Neither unit is ordered, so none moves. When the question is answered this is the test that changes.
#[test]
fn uphill_the_demolisher_and_a_plasma_turret_reach_each_other_alike() {
    for (column, both_fire) in [(12, true), (13, false)] {
        let mut t = field(&uphill())
            .spawn(Demolisher, Some(P1), point(400.0, 448.0))
            .spawn(PlasmaTurret, Some(P2), SpawnAt::Tile(TilePos::new(column, 6)))
            .start();
        t.run(200);
        let shots = hits(&t);
        let fired = |from, at| shots.iter().any(|&(_, a, tg, _)| (a, tg) == (from, at));
        assert_eq!((fired(1, 2), fired(2, 1)), (both_fire, both_fire), "column {column}");
    }
}
