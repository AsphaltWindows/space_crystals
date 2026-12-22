//! The Lancer (`factions/colonists/units/lancer.md`): the Heavy Portal's hover vehicle, trained for 125 Space Crystals
//! over 480 frames. Its beam is FullyConnected at ground targets only, MaxDamage 9 falling to MinDamage 3 over its Range
//! of 2 grid units (`systems/mechanics/damage_by_distance.md`); it stops in range like every unit
//! (`systems/controls/command_behaviors.md > AttackingObject`), turning its hull to its target when it is outside its
//! narrow turret arc, and it moves on DragMovement at up to 10 su a frame, half that on Rugged ground.
//!
//! Player 1 is the Colonists, player 2 the Cults: a Recruit (PointArmor 0, 40 HP, no Shields) and a GDO Peacekeeper
//! (PointArmor 1, no directional armour) take its hits. Units are spawned directly, with auto-targeting off.

use sc_sim::combat::falloff_damage;
use sc_sim::shape::Shape;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, ProductionCommand,
    Reject, SU_PER_GU, SimEvent, SpawnAt, Target, Tick, TilePos, Vec2,
};

use ObjectKind::{Dragonfly, EgressNode, HeavyPortal, Lancer, Peacekeeper, Recruit};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// The space between the centres of a Lancer facing the target and a Recruit when their edges touch: half the Lancer's
/// 48 su length and half the Recruit's 24.
const TOUCHING: f32 = 36.0;
/// Half a Recruit's 24 su width: how far its edge is from its centre, and so from a Lancer whose centre is at it.
const RECRUIT_HALF: f32 = 12.0;
/// The Lancer's turret arc, ±15°, and its hull's TurnRate, 45° a frame, radians.
const HALF_ARC: f32 = 15.0 * std::f32::consts::PI / 180.0;
const HULL_TURN: f32 = 22.5 * std::f32::consts::PI / 180.0;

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

/// A Heavy Portal (1) and an Egress Node for Beacon Capacity, with 500 Space Crystals: Q trains a Lancer for 125 over 240
/// frames.
#[test]
fn the_heavy_portal_trains_a_lancer_for_125_crystals_in_480_frames() {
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
    assert_eq!(t.sim().player(P1).unwrap().crystals, 500 - 125);
    let lancers = |t: &TestSim| t.sim().objects().filter(|o| o.kind == Lancer).count();
    t.run_until(2 + 460);
    assert_eq!(lancers(&t), 0, "not yet");
    t.run_until(2 + 480 + 40);
    assert_eq!(lancers(&t), 1, "trained");
    let def = Lancer.def().unit.as_ref().unwrap();
    assert_eq!(def.beacon_capacity_cost, Some(2));
}

/// Its hit falls with the distance from its centre to the target's edge
/// (`systems/mechanics/damage_by_distance.md > Point-blank, The gap`, `factions/colonists/units/lancer.md`): a target
/// touching its front, 24 su from its centre, its own extent straight ahead, takes the full 9; one 76 su off, 6 (9
/// less 6 x 52/104, exactly); and one at 2 grid units, its Range, 3; against PointArmor 1 one less
/// each.
#[test]
fn a_target_touching_its_front_takes_9_and_one_at_its_range_3() {
    for (target, expected) in [(Recruit, [9.0, 6.0, 3.0]), (Peacekeeper, [8.0, 5.0, 2.0])] {
        let half = 12.0;
        for (distance, expected) in [24.0, 76.0, 2.0 * SU_PER_GU].into_iter().zip(expected) {
            let mut t = duel(target, Vec2::new(200.0 + half + distance, 320.0));
            attack(&mut t, 1, 2);
            t.run(20);
            let hits = hits_on(&t, 2);
            let (_, damage) = *hits
                .first()
                .unwrap_or_else(|| panic!("{target:?} at {distance}: no hit"));
            assert_eq!(damage, expected, "{target:?} at a distance of {distance} su");
            assert_eq!(t.pos(1), Vec2::new(200.0, 320.0), "it fired from where it stood");
        }
    }
}

/// It opens fire at 2 grid units and not beyond (`factions/colonists/units/lancer.md > AttackAttributes`; the in-range
/// side is [`a_target_touching_its_front_takes_9_and_one_at_its_range_3`]'s 128 su): a Recruit 4 su inside its Range
/// takes a hit from where the Lancer stands; one 8 su beyond it makes the Lancer drive up first.
#[test]
fn it_opens_fire_at_2_grid_units_and_not_beyond() {
    for (distance, fires_in_place) in [(2.0 * SU_PER_GU - 4.0, true), (2.0 * SU_PER_GU + 8.0, false)] {
        let mut t = duel(Recruit, Vec2::new(200.0 + 12.0 + distance, 320.0));
        attack(&mut t, 1, 2);
        t.run(8);
        let moved = t.pos(1).distance(Vec2::new(200.0, 320.0)) > 0.5;
        assert_eq!(moved, !fires_in_place, "a Recruit {distance} su off");
        t.run(20);
        assert!(!hits_on(&t, 2).is_empty(), "it hits it in the end, at {distance} su");
    }
}

/// Point-blank (`systems/mechanics/damage_by_distance.md > Point-blank`): its hit is the full 9 up to its own extent
/// from its centre toward the target, 24 su straight ahead (half its 48 su length) and 16 su straight out of a side
/// (half its 32 su width: a target touching its side, which its hull, turning to the target, can't turn into, so the
/// damage is computed for it); a su beyond, 8 (rounded down from 8.94); then 6 at 76 su, straight ahead (9 less
/// 6 x 52/104, exactly) or out of a side (9 less 6 x 60/112, rounded down from 5.79 to 5); 3 at its Range, 128 su,
/// and beyond it.
#[test]
fn its_hit_is_9_up_to_its_extent_toward_the_target_24_su_ahead_and_16_su_aside() {
    let attack = Lancer.def().unit.as_ref().unwrap().attack.unwrap();
    let lancer = Shape::silhouette(Lancer, Vec2::new(200.0, 320.0), 0.0);
    let ahead = lancer.extent_toward(Vec2::new(500.0, 320.0));
    let aside = lancer.extent_toward(Vec2::new(200.0, 500.0));
    assert_eq!(
        (ahead, aside),
        (24.0, 16.0),
        "half its 48 su length, half its 32 su width"
    );
    let falloff = attack.falloff.expect("damage by distance");
    for (point_blank, distance, expected) in [
        (ahead, 0.0, 9.0),
        (ahead, 24.0, 9.0),
        (ahead, 25.0, 8.0),
        (ahead, 76.0, 6.0),
        (ahead, 128.0, 3.0),
        (ahead, 300.0, 3.0),
        (aside, 16.0, 9.0),
        (aside, 17.0, 8.0),
        (aside, 76.0, 5.0),
        (aside, 128.0, 3.0),
    ] {
        assert_eq!(
            falloff_damage(&attack, falloff, point_blank, distance),
            expected,
            "{distance} su, point-blank up to {point_blank} su"
        );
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
    assert_eq!(hits_on(&t, 2)[0].1, 4.0);
}

/// It slides east at about 10 su a frame and is ordered to attack a Recruit to its north-east, in range but outside its
/// arc: it stops steering, and while it slides on east, braking, its hull turns to the target, and it fires before it
/// comes to rest.
#[test]
fn a_sliding_lancer_turns_while_it_slides_and_fires() {
    let mut t = duel(Recruit, Vec2::new(520.0, 228.0));
    t.order_at(
        1,
        P1,
        &[id(1)],
        OrderKind::Move(Target::Point(Vec2::new(1400.0, 320.0))),
        false,
    );
    t.run_until(60);
    assert!(t.mover(1).velocity.x > 4.5, "at speed: {}", t.mover(1).velocity);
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
            .all(|&(v, turn)| v.y.abs() < 0.01 && v.x >= 0.0 && turn.abs() <= HULL_TURN + 1e-5),
        "it slid on east, turning at most 45° a tick: {ticks:?}"
    );
    assert!(
        t.pos(1).x > from.x + 10.0,
        "it kept sliding east: {from} to {}",
        t.pos(1)
    );
}

/// Open ground: up to about 10 su a frame; Rugged ground: half.
#[test]
fn its_top_speed_is_5_su_a_frame_and_half_that_on_rugged_ground() {
    for (row, expected) in [
        ("........................................", 5.0),
        ("rrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrr", 2.5),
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

/// Like every unit, an Attack from 8 grid units away stops it once its target is in Range: it hits for 4 as it stops
/// a little inside it, then for 5 as it rests further in.
#[test]
fn an_attack_from_afar_stops_in_range_and_hits_for_3() {
    let (gap, hits) = attack_from_afar();
    assert!(gap < 2.0, "in range: a distance of {gap} grid units");
    assert!(hits.len() >= 4, "{hits:?}");
    assert_eq!(hits[0].1, 4.0, "the first, as it stops in Range: {hits:?}");
    assert!(
        hits[1..].iter().all(|&(_, damage)| damage == 5.0),
        "then at rest 1.25 grid units off, 80 su: 9 less 6 x 56/104, rounded down: {hits:?}"
    );
}

/// An Attack from 8 grid units away brakes it once its target is in Range, and it slides on to rest a little inside
/// it, at about 1.25 grid units (`factions/colonists/units/lancer.md > How close it fights`).
#[test]
fn an_attack_from_afar_slides_to_rest_inside_its_range() {
    let (gap, _) = attack_from_afar();
    assert!((1.2..1.3).contains(&gap), "a distance of {gap} grid units");
}

/// Moved from 8 grid units away to a few su from its target, it comes to rest there; ordered to attack, it fires from
/// where it stands, without backing off to its Range, for 8 or 9 a hit (9 up to 24 su straight ahead, touching its
/// front, a little less beyond).
#[test]
fn moved_next_to_its_target_it_fires_from_there_for_9() {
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
    t.run(60);
    let hits = hits_on(&t, 2);
    assert!(hits.len() >= 2, "{hits:?}");
    assert!(
        hits.iter().all(|&(_, damage)| (8.0..=9.0).contains(&damage)),
        "{hits:?}"
    );
    assert!(t.pos(1).distance(rest) < 0.5, "no backing off: {rest} to {}", t.pos(1));
}
