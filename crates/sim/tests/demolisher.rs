//! The Demolisher (`factions/colonists/units/demolisher.md`): a tracked vehicle trained at the Heavy Portal once a
//! Structural Analyzer stands, with a ground-only beam that out-ranges the static anti-ground defences and ramps with
//! the time it is held (`systems/mechanics/damage_ramp.md`).
//!
//! Player 1 is the Colonists, player 2 the Cults (the GDO for the Bunker of Rocketmen). Units are spawned directly.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, ProductionCommand,
    Reject, Shape, SimEvent, SpawnAt, Target, Tick, TilePos, Vec2,
};

use ObjectKind::{
    Bunker, Demolisher, EgressNode, FieldEngineer, HeavyPortal, LaserTurret, MissileTurret, PlasmaTurret, Rocketman,
    Seeker, Sparrow, StructuralAnalyzer, Transporter, Tunnel,
};
use sc_sim::math::PI;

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

/// R trains a Demolisher for 250 Space Crystals (100 and its 150 Alloys, charged as Space Crystals:
/// `sc_sim::defs::ColonistsRules::refined_as_crystals`) in 800 frames, with a Structural Analyzer standing; without one
/// the order is refused.
#[test]
fn the_heavy_portal_trains_it_for_250_crystals_in_800_frames_needing_a_structural_analyzer() {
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
    t.run_until(start + 780);
    assert_eq!(count(&t), 0, "not yet");
    t.run_until(start + 840);
    assert_eq!(count(&t), 1);
}

/// Every hit on `target` so far: the Shields and the HP it took.
fn taken(t: &TestSim, target: u32) -> Vec<(f32, f32)> {
    (t.events().iter())
        .filter_map(|(_, e)| match *e {
            SimEvent::Hit {
                target: hit,
                damage,
                shield_damage,
                ..
            } if hit == id(target) => Some((shield_damage, damage)),
            _ => None,
        })
        .collect()
}

/// `factions/colonists/units/demolisher.md > Placeholder stats`: a new Demolisher has 250 HP and 20 Shields, and
/// PointArmor 0, so each hit on its side takes the whole Damage, its Shields and its HP together: a Seeker's 5
/// (`factions/cults/units/seeker.md`; the sides' directional multiplier is 1: `systems/combat.md > DirectionalArmor`).
/// Its Shields regenerate between hits (`systems/combat.md > ShieldRegenRate`), so each takes a share of every hit.
#[test]
fn a_new_demolisher_has_250_hp_and_20_shields_and_takes_a_hit_whole() {
    let mut t = field(&flat())
        .spawn(Demolisher, Some(P1), point(600.0, 448.0))
        .spawn(Seeker, Some(P2), point(792.0, 448.0))
        .start();
    t.without_auto_targeting();
    // Turned outside the game's rules, the invariant checks started again from there.
    t.face(1, PI / 2.0).check_invariants(true);
    let o = t.sim().object(id(1)).unwrap();
    assert_eq!((o.max_hp(), o.max_shields()), (Some(250.0), Some(20.0)));
    assert_eq!((o.hp, o.shields), (Some(250.0), Some(20.0)));
    t.order_at(1, P2, &[id(2)], OrderKind::Attack(id(1)), false);
    t.run(200);
    let hits = taken(&t, 1);
    assert!(hits.iter().filter(|&&(_, hp)| hp > 0.0).count() >= 3, "{hits:?}");
    assert!(hits.iter().all(|&(shields, hp)| shields + hp == 5.0), "{hits:?}");
}

/// Its Silhouette, 128 × 80 su (`factions/colonists/units/demolisher.md > Placeholder stats`), is its selection box
/// (its half extents, which the client's box and click follow) and its collision box, along its facing: another
/// Demolisher end to end with it overlaps it half a su nearer than 128 su apart and not half a su further; side by
/// side, 80 su apart. Turned a quarter, the box turns with it.
#[test]
fn its_selection_box_and_collision_are_128_by_80() {
    assert_eq!(Demolisher.def().half_extents(), Some(Vec2::new(64.0, 40.0)));
    let t = field(&flat()).spawn(Demolisher, Some(P1), point(600.0, 448.0)).start();
    let at = t.sim().object(id(1)).unwrap().pos;
    for (facing, along, across) in [(0.0, Vec2::X, Vec2::Y), (PI / 2.0, Vec2::Y, Vec2::X)] {
        let own = Shape::silhouette(Demolisher, at, facing);
        for (way, apart) in [(along, 128.0), (across, 80.0)] {
            let other = |gap: f32| Shape::silhouette(Demolisher, at + way * gap, facing);
            assert!(
                own.overlaps(&other(apart - 0.5)),
                "facing {facing}: {apart} along {way}"
            );
            assert!(
                !own.overlaps(&other(apart + 0.5)),
                "facing {facing}: {apart} along {way}"
            );
        }
    }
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

/// The Plasma Turret and the Laser Turret do fire at the Demolisher once it is in the turret's reach (a column nearer):
/// the test above is not vacuous.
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

/// Steps until `done`, at most `ticks` more ticks.
fn step_until(t: &mut TestSim, ticks: Tick, what: &str, done: impl Fn(&TestSim) -> bool) {
    let end = t.sim().tick() + ticks;
    while !done(t) {
        assert!(t.sim().tick() < end, "{what}: not by tick {end}");
        t.step();
    }
}

/// The id of the one `kind` on the map.
fn the(t: &TestSim, kind: ObjectKind) -> ObjectId {
    (t.sim().objects()).find(|o| o.kind == kind).expect("on the map").id
}

/// `factions/colonists/units/demolisher.md > Range constraint`: a Rocketman Bunker of player 2 (1) on tiles (24, 15) to
/// (25, 16), its centre (1600, 1024), its door the middle of its west side, holding four Rocketmen (2 to 5), each
/// reaching 7 + 1 grid units from the Bunker's centre (`factions/gdo/structures/bunker.md`,
/// `systems/mechanics/garrisoning.md`); a Demolisher of player 1 (6) at `at`. Level ground, 48 × 32 tiles. Player 1's
/// unarmed Transporter hovers by the Bunker's east side, inside the Rocketmen's MinRange, so that player 1 sees the
/// Bunker. Returned once the Rocketmen are in and player 1 sees the Bunker.
fn bunker_of_rocketmen(at: Vec2) -> TestSim {
    let bunker = id(1);
    let door = Vec2::new(1536.0, 1024.0);
    let mut b = ScenarioBuilder::new(&vec![".".repeat(48); 32].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Gdo)
        .spawn(Bunker, Some(P2), SpawnAt::Tile(TilePos::new(24, 15)));
    for i in 0..4 {
        b = b.spawn(Rocketman, Some(P2), point(door.x - 60.0 - 32.0 * i as f32, door.y));
    }
    let mut t = b.spawn(Demolisher, Some(P1), SpawnAt::Point(at)).start();
    t.order_at(1, P2, &[id(2), id(3), id(4), id(5)], OrderKind::Enter(bunker), false);
    step_until(&mut t, 300, "the Rocketmen in", |t| t.sim().held_in(bunker).len() == 4);
    let now = t.sim().tick() + 1;
    t.spawn_unit_at(now, Transporter, P1, Vec2::new(1696.0, 1024.0));
    step_until(&mut t, 10, "player 1 sees the Bunker", |t| {
        t.sim().vision().sees(P1, t.sim().object(bunker).unwrap())
    });
    let now = t.sim().tick() + 1;
    t.order_at(now, P1, &[the(&t, Transporter)], OrderKind::Hold, false);
    t
}

/// The Demolisher's (6) centre to the Bunker (1) along the line between their centres, and the Bunker's centre to the
/// Demolisher (`systems/combat.md > Range Measurement`), su.
fn reaches(t: &TestSim) -> (f32, f32) {
    let shape = |n: u32| Shape::of(t.sim().object(id(n)).unwrap());
    (shape(6).line_range_to(&shape(1)), shape(1).line_range_to(&shape(6)))
}

/// Player 2's unarmed Field Engineer set down `behind` su beyond the Demolisher (6), on the line from the Bunker
/// through it, holding there, so that player 2 sees the Demolisher.
fn spotter_behind(t: &mut TestSim, behind: f32) {
    let at = t.sim().object(id(6)).unwrap().pos;
    let away = (at - Vec2::new(1600.0, 1024.0)).normalize();
    let now = t.sim().tick() + 1;
    t.spawn_unit_at(now, FieldEngineer, P2, at + away * behind);
    t.run_until(now + 1);
    t.order_at(now + 2, P2, &[the(t, FieldEngineer)], OrderKind::Hold, false);
    t.run_until(now + 2);
    assert!(
        t.sim().vision().sees(P2, t.sim().object(id(6)).unwrap()),
        "player 2 sees the Demolisher"
    );
}

/// `factions/colonists/units/demolisher.md > Range constraint`, from a corner: moved onto the Bunker's diagonal, 600 su
/// from its centre, and then given an Attack on it, the Demolisher is already in Range of the Bunker's corner, 90.5 su
/// from its centre along the line (509.5 su, within its 512), while the Rocketmen reach its nose, 64 su from its
/// centre, 536 su off (beyond their 512): it fires without moving and burns the Bunker down, never hit.
#[test]
fn from_the_bunker_s_corner_it_out_ranges_the_rocketmen() {
    let bunker = id(1);
    let diagonal = Vec2::new(-1.0, 1.0).normalize();
    let centre = Vec2::new(1600.0, 1024.0);
    let mut t = bunker_of_rocketmen(centre + diagonal * 1100.0);
    let spot = centre + diagonal * 600.0;
    let now = t.sim().tick() + 1;
    t.order_at(now, P1, &[id(6)], OrderKind::Move(Target::Point(spot)), false);
    t.run_until(now);
    step_until(&mut t, 600, "the Demolisher on its spot", |t| {
        t.sim().object(id(6)).unwrap().pos.distance(spot) < 1.0 && t.mover(6).velocity == Vec2::ZERO
    });
    let now = t.sim().tick() + 1;
    t.order_at(now, P1, &[id(6)], OrderKind::Attack(bunker), false);
    t.run_until(now);
    let at = t.sim().object(id(6)).unwrap().pos;
    spotter_behind(&mut t, 128.0);
    let fired = |t: &TestSim| hits(t).iter().any(|&(_, a, tg, _)| (a, tg) == (6, 1));
    step_until(&mut t, 100, "its first hit on the Bunker", fired);
    let firing = reaches(&t);
    println!("from the corner: (its reach to the Bunker, the Bunker's to it) {firing:?} su");
    assert!(firing.0 <= 512.0 && firing.1 > 512.0, "{firing:?}");
    let end = t.sim().tick() + 2000;
    while t.sim().object(bunker).is_some() {
        assert!(t.sim().tick() < end, "the Bunker stands at tick {end}");
        t.step();
        assert_eq!(
            t.sim().object(id(6)).unwrap().pos,
            at,
            "tick {}: it stands",
            t.sim().tick()
        );
    }
    let on_it: Vec<_> = (hits(&t).into_iter()).filter(|&(_, _, tg, _)| tg == 6).collect();
    assert!(on_it.is_empty(), "hit {on_it:?}; firing from {firing:?}");
}

/// `factions/colonists/units/demolisher.md > Range constraint`, head-on: its nose, 64 su from its centre, as far out as
/// the Bunker's west face is from the Bunker's centre, so its Range of 8 and the Rocketmen's 7 + 1 meet at the same
/// distance. Ordered to attack from 13 grid units west, the Demolisher coasts on past the edge of its Range as it
/// stops (`factions/colonists/units/demolisher.md > Placeholder stats`: about 30 su), into the Rocketmen's reach, and
/// they trade fire: it hits the Bunker, and their missiles hit it.
#[test]
fn head_on_it_coasts_into_the_rocketmen_s_reach_and_they_trade_fire() {
    let bunker = id(1);
    let mut t = bunker_of_rocketmen(Vec2::new(1536.0 - 768.0, 1024.0));
    let now = t.sim().tick() + 1;
    t.order_at(now, P1, &[id(6)], OrderKind::Attack(bunker), false);
    let fired = |t: &TestSim| hits(t).iter().any(|&(_, a, tg, _)| (a, tg) == (6, 1));
    step_until(&mut t, 400, "its first hit on the Bunker", fired);
    spotter_behind(&mut t, 128.0);
    // Their volley may destroy it in the tick it lands: where it stood the tick before.
    let hit = |t: &TestSim| hits(t).iter().any(|&(_, a, tg, _)| (2..=5).contains(&a) && tg == 6);
    let (end, mut standing) = (t.sim().tick() + 200, reaches(&t));
    while !hit(&t) {
        assert!(
            t.sim().tick() < end,
            "a Rocketman's hit on the Demolisher by tick {end}"
        );
        standing = reaches(&t);
        t.step();
    }
    println!("head-on: (its reach to the Bunker, the Bunker's to it) {standing:?} su");
    assert!(standing.0 <= 512.0 && standing.1 <= 512.0, "{standing:?}");
    assert!(
        512.0 - standing.0 > 20.0,
        "it coasted past the edge of its Range: {standing:?}"
    );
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

/// A Demolisher (1) of player 1 facing two Demolishers of player 2 (2 and 3), 4 grid units east, either side of its
/// line, each turned side-on to it.
fn ramp_scene() -> TestSim {
    let mut t = field(&flat())
        .spawn(Demolisher, Some(P1), point(400.0, 448.0))
        .spawn(Demolisher, Some(P2), point(800.0, 368.0))
        .spawn(Demolisher, Some(P2), point(800.0, 528.0))
        .start();
    t.without_auto_targeting();
    // Turned outside the game's rules, the invariant checks started again from there.
    t.face(2, PI / 2.0).face(3, PI / 2.0).check_invariants(true);
    t.order_at(1, P1, &[id(1)], OrderKind::Attack(id(2)), false);
    t
}

/// Its hits on one target climb from 2 by 2 a hit without a cap (on a target side-on to it, its Shields and its HP
/// taking them whole), and fall back to 2 on a switch to another target.
#[test]
fn its_hits_climb_with_each_hit_and_fall_back_on_a_switch() {
    let mut t = ramp_scene();
    t.run(200);
    let held = hits(&t);
    assert!(held.len() >= 7, "{held:?}");
    for (k, &(tick, attacker, target, damage)) in held.iter().enumerate() {
        // The kth hit (from 0): 2 (k + 1).
        assert_eq!((attacker, target), (1, 2));
        assert_eq!(damage, 2.0 * (k + 1) as f32, "tick {tick}");
    }
    let now = t.sim().tick();
    t.order_at(now + 1, P1, &[id(1)], OrderKind::Attack(id(3)), false);
    t.run(80);
    let all = hits(&t);
    let switched = all
        .iter()
        .find(|&&(_, _, target, _)| target == 3)
        .expect("it hit the other");
    assert_eq!(switched.3, 2.0, "the ramp starts again");
}

/// `systems/combat.md > Range Measurement`: its Range is measured from its centre, as its SightRange is (8 grid units
/// each), so alone on level ground it sees a target at the far end of its Range and keeps attacking it. Ordered to
/// attack a Demolisher of player 2 whose near edge lies 512 su east of its centre (the tile there is seen: its centre
/// is 512 su off), it fires from where it stands, every few ticks to the end of the run, and still sees it then. 1 su
/// further the target is out of its Range: it closes in to fire.
#[test]
fn alone_on_level_ground_it_sees_a_target_at_the_far_end_of_its_range_and_keeps_attacking() {
    // Its centre on the centre of tile (6, 7); the target faces east too, 64 su from its centre to its near edge.
    let at = Vec2::new(416.0, 480.0);
    for beyond in [0.0, 1.0] {
        let mut t = field(&flat())
            .spawn(Demolisher, Some(P1), SpawnAt::Point(at))
            .spawn(Demolisher, Some(P2), point(at.x + 512.0 + beyond + 64.0, at.y))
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
            assert!(shots.windows(2).all(|w| w[1] - w[0] <= 24), "{shots:?}");
            assert!(shots.last().unwrap() + 24 >= 200, "to the end: {shots:?}");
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
/// from low ground the Demolisher's range against a Plasma Turret on high ground, 7 grid units (its Range 8, one less
/// uphill), is the same as the turret's against it (its Range 6, one more downhill), each measured from its own centre
/// to the other's shape (`systems/combat.md > Range Measurement`), and each sees as far as it reaches
/// (`core/vision.md > Visible > Objects seen by their edge`). The turret's centre lies 64 su inside its footprint's
/// edge, and the Demolisher's 64 su inside its Silhouette's nose, so with the turret on tile column 13 (its centre at
/// x = 896) and the Demolisher's centre at x = 384, each lies 448 su from the other's edge and both fire; 1 su further
/// west, neither does.
/// Neither unit is ordered, so none moves. When the question is answered this is the test that changes.
#[test]
fn uphill_the_demolisher_and_a_plasma_turret_reach_each_other_alike() {
    for (x, fire) in [(384.0, (true, true)), (383.0, (false, false))] {
        let mut t = field(&uphill())
            .spawn(Demolisher, Some(P1), point(x, 448.0))
            .spawn(PlasmaTurret, Some(P2), SpawnAt::Tile(TilePos::new(13, 6)))
            .start();
        t.run(200);
        let shots = hits(&t);
        let fired = |from, at| shots.iter().any(|&(_, a, tg, _)| (a, tg) == (from, at));
        assert_eq!((fired(1, 2), fired(2, 1)), fire, "at x = {x}");
    }
}
