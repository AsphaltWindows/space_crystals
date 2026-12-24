//! The Lancer (`factions/colonists/units/lancer.md`): the Heavy Portal's hover vehicle, trained for 175 Space Crystals
//! over 480 frames. Its beam is FullyConnected at ground targets only, ramping by 1 a hit from 1
//! (`systems/mechanics/damage_ramp.md`) at any distance within its Range of 2 grid units; it stops in range like
//! every unit (`systems/controls/command_behaviors.md > AttackingObject`), turning its hull to its target when it is
//! outside its narrow turret arc, and it moves on DragMovement at up to 10 su a tick (320 su/s), half that on Rugged
//! ground.
//!
//! Player 1 is the Colonists, player 2 the Cults: a Recruit (PointArmor 0, 40 HP, no Shields) and a GDO Peacekeeper
//! (PointArmor 1, no directional armour) take its hits. Units are spawned directly, with auto-targeting off.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, ProductionCommand,
    Reject, SU_PER_GU, SimEvent, SpawnAt, Target, Tick, TilePos, Vec2,
};

use ObjectKind::{Dragonfly, EgressNode, HeavyPortal, Lancer, Peacekeeper, Recruit};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// The space between the centres of a Lancer facing the target and a Recruit when their edges touch: half the Lancer's
/// length and the Recruit's radius.
const TOUCHING: f32 = 42.0 + RECRUIT_HALF;
/// A Recruit's radius, as it is round (`systems/units.md > Unit > Silhouette`): how far its edge is from its centre,
/// and so from a Lancer whose centre is at it.
const RECRUIT_HALF: f32 = sc_sim::defs::LIGHT_INFANTRY_DIAMETER / 2.0;
/// The Lancer's turret arc, ±15°, and its hull's TurnRate, 240° a second (7.5° a tick), radians.
const HALF_ARC: f32 = 15.0 * std::f32::consts::PI / 180.0;
const HULL_TURN: f32 = 7.5 * std::f32::consts::PI / 180.0;

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn point(x: f32, y: f32) -> SpawnAt {
    SpawnAt::Point(Vec2::new(x, y))
}

/// A map of `rows` (40 tiles wide), player 1 the Colonists and player 2 the Cults.
fn field(rows: &[&str]) -> ScenarioBuilder {
    ScenarioBuilder::new(&rows.join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
}

fn open() -> Vec<&'static str> {
    vec!["........................................"; 20]
}

/// Lancer 1 at (200, 320), facing east, and `target` of player 2 as unit 2 at `at`, without auto-targeting.
fn duel(target: ObjectKind, at: Vec2) -> TestSim {
    let mut t = field(&open())
        .spawn(Lancer, Some(P1), point(200.0, 320.0))
        .spawn(target, Some(P2), SpawnAt::Point(at))
        .spawn(ObjectKind::Storage, Some(P2), SpawnAt::Tile(TilePos::new(35, 1)))
        .start();
    t.without_auto_targeting();
    t
}

/// The hits on unit `target` so far: (tick, damage).
fn hits_on(t: &TestSim, target: u32) -> Vec<(Tick, f32)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Hit {
                target: hit, damage, ..
            } if hit == id(target) => Some((*tick, damage)),
            _ => None,
        })
        .collect()
}

fn attack(t: &mut TestSim, tick: Tick, target: u32) {
    t.order_at(tick, P1, &[id(1)], OrderKind::Attack(id(target)), false);
}

fn facing(t: &TestSim, n: u32) -> f32 {
    t.sim().object(id(n)).expect("on the map").facing
}

fn validate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
}

/// A Heavy Portal (1) and an Egress Node for Beacon Capacity, with 500 Space Crystals: Q trains a Lancer for 125 over
/// 240 frames.
#[test]
fn the_heavy_portal_trains_a_lancer_for_175_crystals_in_480_frames() {
    let mut t = field(&open())
        .spawn(HeavyPortal, Some(P1), SpawnAt::Tile(TilePos::new(12, 6)))
        .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 1)))
        .start();
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals: 500,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
    t.at(
        2,
        P1,
        Command::Production {
            objects: vec![id(1)],
            command: ProductionCommand::Train(Lancer),
        },
    );
    t.step().step().step();
    assert_eq!(t.sim().player(P1).unwrap().crystals, 500 - 175);
    let lancers = |t: &TestSim| t.sim().objects().filter(|o| o.kind == Lancer).count();
    t.run_until(2 + 460);
    assert_eq!(lancers(&t), 0, "not yet");
    t.run_until(2 + 480 + 40);
    assert_eq!(lancers(&t), 1, "trained");
    let def = Lancer.def().unit.as_ref().unwrap();
    assert_eq!(def.beacon_capacity_cost, Some(2));
}

/// Its hits ramp 1, 2, 3 ... on one target, at whatever distance in its Range (touching its front, 42 su from its
/// centre to the target's edge, half way from there to its Range, and at its Range)
/// (`systems/mechanics/damage_ramp.md > Rules`, `factions/colonists/units/lancer.md`), before armour; against
/// PointArmor 1 each hit is one less (to a least of 0.5).
#[test]
fn its_hits_ramp_by_one_a_hit_at_any_distance_in_its_range() {
    for (target, armour) in [(Recruit, 0.0), (Peacekeeper, 1.0)] {
        for distance in [42.0, 85.0, 2.0 * SU_PER_GU] {
            let mut t = duel(target, Vec2::new(200.0 + RECRUIT_HALF + distance, 320.0));
            attack(&mut t, 1, 2);
            t.run(100);
            let hits = hits_on(&t, 2);
            assert!(hits.len() >= 3, "{target:?} at {distance}: {hits:?}");
            for (k, &(_, damage)) in hits.iter().take(3).enumerate() {
                let expected = (k as f32 + 1.0 - armour).max(0.5);
                assert_eq!(damage, expected, "{target:?} at a distance of {distance} su, hit {k}");
            }
            assert_eq!(t.pos(1), Vec2::new(200.0, 320.0), "it fired from where it stood");
        }
    }
}

/// It opens fire at 2 grid units and not beyond (`factions/colonists/units/lancer.md > AttackAttributes`; the in-range
/// side is [`its_hits_ramp_by_one_a_hit_at_any_distance_in_its_range`]'s 128 su): a Recruit 4 su inside its Range
/// takes a hit from where the Lancer stands; one 8 su beyond it makes the Lancer drive up first.
#[test]
fn it_opens_fire_at_2_grid_units_and_not_beyond() {
    for (distance, fires_in_place) in [(2.0 * SU_PER_GU - 4.0, true), (2.0 * SU_PER_GU + 8.0, false)] {
        let radius = sc_sim::defs::LIGHT_INFANTRY_DIAMETER / 2.0;
        let mut t = duel(Recruit, Vec2::new(200.0 + radius + distance, 320.0));
        attack(&mut t, 1, 2);
        t.run(8);
        let moved = t.pos(1).distance(Vec2::new(200.0, 320.0)) > 0.5;
        assert_eq!(moved, !fires_in_place, "a Recruit {distance} su off");
        t.run(20);
        assert!(!hits_on(&t, 2).is_empty(), "it hits it in the end, at {distance} su");
    }
}

/// It attacks ground only, at units only: an Attack on an aircraft and an Attack Ground are refused.
#[test]
fn it_refuses_an_aircraft_and_an_attack_ground() {
    let t = field(&open())
        .spawn(Lancer, Some(P1), point(200.0, 320.0))
        .spawn(Dragonfly, Some(P2), point(300.0, 320.0))
        .spawn(Recruit, Some(P2), point(300.0, 400.0))
        .start();
    let order = |kind| Command::Order {
        units: vec![id(1)],
        kind,
        queue: false,
    };
    assert_eq!(
        validate(&t, order(OrderKind::Attack(id(2)))),
        Err(Reject::CannotHit(id(2)))
    );
    assert_eq!(validate(&t, order(OrderKind::Attack(id(3)))), Ok(()));
    assert_eq!(
        validate(&t, order(OrderKind::AttackGround(Vec2::new(500.0, 320.0)))),
        Err(Reject::CannotTargetGround)
    );
}

/// A target due north, a quarter turn off its heading and 1.5 grid units off: it stands, turns its hull at 45° a frame
/// until part of the target is in its ±15°, and fires, the Recruit's centre still a little outside its arc: it needn't
/// face its target squarely (`systems/controls/command_behaviors.md > AttackingObject > Algorithm`, Approach to a
/// firing position), so it turns 45° and then about 25°, not on to face it, and hits for 4, as it would facing it.
#[test]
fn a_target_outside_its_arc_turns_its_hull_till_part_of_it_is_in_its_arc_then_it_fires() {
    let at = Vec2::new(200.0, 320.0 - RECRUIT_HALF - 1.5 * SU_PER_GU);
    let mut t = duel(Recruit, at);
    attack(&mut t, 1, 2);
    let start = t.pos(1);
    let mut turns = Vec::new();
    while hits_on(&t, 2).is_empty() {
        let was = facing(&t, 1);
        t.step();
        turns.push(sc_sim::math::wrap_angle(facing(&t, 1) - was));
        assert!(t.sim().tick() < 20, "{turns:?}");
        assert_eq!(t.pos(1), start, "on the spot");
    }
    assert!(turns.iter().all(|turn| turn.abs() <= HULL_TURN + 1e-5), "{turns:?}");
    let off = sc_sim::math::wrap_angle(sc_sim::math::vector_angle(at - start) - facing(&t, 1));
    // The Recruit's half width seen from where the Lancer stands: how far past its arc its centre may be.
    let half_seen = sc_sim::math::asin(RECRUIT_HALF / at.distance(start));
    assert!(
        off.abs() > HALF_ARC && off.abs() <= HALF_ARC + half_seen,
        "its centre outside its arc, part of it inside, when it fires: {:.1}° off its heading, {turns:?}",
        off.to_degrees()
    );
    assert_eq!(hits_on(&t, 2)[0].1, 1.0, "the first hit of the ramp");
}

/// It slides east at about 9.5 su a tick (about 305 su/s after 60 ticks from rest) and is ordered to attack a Recruit
/// to its north-east, 100 su ahead and 60 off, in range but outside its arc: it stops steering, and while it slides on
/// east, braking, its hull turns to the target at 7.5° a tick, and it fires before it comes to rest.
#[test]
fn a_sliding_lancer_turns_while_it_slides_and_fires() {
    let mut t = duel(Recruit, Vec2::new(700.0, 260.0));
    t.order_at(
        1,
        P1,
        &[id(1)],
        OrderKind::Move(Target::Point(Vec2::new(1400.0, 320.0))),
        false,
    );
    t.run_until(60);
    assert!(t.mover(1).velocity.x > 9.0, "at speed: {}", t.mover(1).velocity);
    attack(&mut t, 61, 2);
    let from = t.pos(1);
    // Each tick until the first hit: its velocity and how far its hull turned.
    let mut ticks = Vec::new();
    while hits_on(&t, 2).is_empty() {
        let was = facing(&t, 1);
        t.step();
        ticks.push((t.mover(1).velocity, sc_sim::math::wrap_angle(facing(&t, 1) - was)));
        assert!(t.sim().tick() < 120, "never hit: {ticks:?}");
    }
    let (velocity, _) = *ticks.last().unwrap();
    assert!(velocity.x > 0.25, "it fired while it slid: {ticks:?}");
    assert!(
        ticks.iter().any(|&(v, turn)| v.x > 0.5 && turn.abs() > 0.05),
        "its hull turned while it slid: {ticks:?}"
    );
    assert!(
        ticks
            .iter()
            .all(|&(v, turn)| v.y.abs() < 0.6 && v.x >= 0.0 && turn.abs() <= HULL_TURN + 1e-5),
        "it slid on east, turning at most 7.5° a tick: {ticks:?}"
    );
    assert!(
        t.pos(1).x > from.x + 10.0,
        "it kept sliding east: {from} to {}",
        t.pos(1)
    );
}

/// Open ground: up to 10 su a tick (the thrust 480 su/s² over the drag 1.5 a second: 320 su/s); Rugged ground: half.
#[test]
fn its_top_speed_is_10_su_a_tick_and_half_that_on_rugged_ground() {
    for (row, expected) in [
        ("........................................", 10.0),
        ("rrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrr", 5.0),
    ] {
        // The Storage stands on open ground, in the top rows.
        let mut rows = vec![open()[0]; 3];
        rows.extend(vec![row; 17]);
        let mut t = field(&rows)
            .spawn(Lancer, Some(P1), point(100.0, 320.0))
            .spawn(ObjectKind::Storage, Some(P2), SpawnAt::Tile(TilePos::new(35, 1)))
            .start();
        t.order_at(
            1,
            P1,
            &[id(1)],
            OrderKind::Move(Target::Point(Vec2::new(1200.0, 320.0))),
            false,
        );
        let mut fastest: f32 = 0.0;
        for _ in 0..240 {
            let from = t.pos(1);
            fastest = fastest.max(t.step().pos(1).distance(from));
        }
        assert!(
            (expected * 0.97..=expected + 0.01).contains(&fastest),
            "{expected}: {fastest}"
        );
    }
}

/// A Lancer ordered to attack the Recruit from 8 grid units away (its centre to the Recruit's edge), run until it has
/// come to rest and hit it a few times: the gap where it rests, grid units, and the hits. A Drone of its own (4) beside
/// the Recruit lets it see it from there.
fn attack_from_afar() -> (f32, Vec<(Tick, f32)>) {
    let at = Vec2::new(200.0 + RECRUIT_HALF + 8.0 * SU_PER_GU, 320.0);
    let mut t = field(&open())
        .spawn(Lancer, Some(P1), point(200.0, 320.0))
        .spawn(Recruit, Some(P2), SpawnAt::Point(at))
        .spawn(ObjectKind::Storage, Some(P2), SpawnAt::Tile(TilePos::new(35, 1)))
        .spawn(ObjectKind::Drone, Some(P1), SpawnAt::Point(at + Vec2::new(0.0, 200.0)))
        .start();
    t.without_auto_targeting();
    attack(&mut t, 1, 2);
    t.run_until(160);
    assert_eq!(t.mover(1).velocity, Vec2::ZERO, "at rest");
    let gap = (t.pos(2).x - t.pos(1).x - RECRUIT_HALF) / SU_PER_GU;
    (gap, hits_on(&t, 2))
}

/// Like every unit, an Attack from 8 grid units away stops it once its target is in Range: its hits ramp 1, 2, 3 ...
/// wherever it stops and rests (`systems/mechanics/damage_ramp.md > Rules`).
#[test]
fn an_attack_from_afar_stops_in_range_and_its_hits_ramp() {
    let (gap, hits) = attack_from_afar();
    assert!(gap < 2.0, "in range: a distance of {gap} grid units");
    assert!(hits.len() >= 3, "{hits:?}");
    for (k, &(_, damage)) in hits.iter().enumerate() {
        assert_eq!(damage, k as f32 + 1.0, "{hits:?}");
    }
}

/// An Attack from 8 grid units away brakes it once its target is in Range, and it slides on to rest well inside it,
/// against the Recruit, its front 42 su from its centre (0.66 grid units): its slide from some 9 su a tick is some 150
/// su, its Range 128 su.
#[test]
fn an_attack_from_afar_slides_to_rest_inside_its_range() {
    let (gap, _) = attack_from_afar();
    assert!((0.6..0.7).contains(&gap), "a distance of {gap} grid units");
}

/// Moved from 8 grid units away to a few su from its target, it comes to rest there; ordered to attack, it fires from
/// where it stands, without backing off to its Range, its hits 1, 2, 3 ...
#[test]
fn moved_next_to_its_target_it_fires_from_there() {
    let target = Vec2::new(200.0 + RECRUIT_HALF + 8.0 * SU_PER_GU, 320.0);
    let mut t = duel(Recruit, target);
    let next_to = Vec2::new(target.x - TOUCHING - 4.0, 320.0);
    t.order_at(1, P1, &[id(1)], OrderKind::Move(Target::Point(next_to)), false);
    t.run_until(160);
    let rest = t.pos(1);
    assert_eq!(t.mover(1).velocity, Vec2::ZERO, "at rest");
    assert!(rest.distance(next_to) < 2.0, "next to it: {rest}");
    assert!(hits_on(&t, 2).is_empty());
    attack(&mut t, 161, 2);
    t.run(100);
    let hits = hits_on(&t, 2);
    assert!(hits.len() >= 2, "{hits:?}");
    for (k, &(_, damage)) in hits.iter().enumerate() {
        assert_eq!(damage, k as f32 + 1.0, "{hits:?}");
    }
    assert!(t.pos(1).distance(rest) < 0.5, "no backing off: {rest} to {}", t.pos(1));
}
