//! The Rig's numbers as the design's checks give them (`factions/gdo/units/artillery_rig.md > Placeholder stats`):
//! its movement (`systems/units.md > SpeedTurnRadiusMovement`), its size in a gap, its shell's share, its cadence, a
//! shell centred on a Rig, its sight and its turret.

use super::shell::spotted;
use super::*;
use sc_sim::combat::{LIGHT_INFANTRY_AREA, full_armor, overlap, turret_facing};
use sc_sim::math::wrap_angle;
use std::f32::consts::PI;

/// The mobile Rig's speed, su a frame.
fn speed(t: &TestSim) -> f32 {
    t.mover(UNIT.0).momentum.length()
}

/// The first of 200 ticks after `from` at which `reached` holds, stepping on from where `t` is.
fn first_tick(t: &mut TestSim, what: &str, mut reached: impl FnMut(&TestSim) -> bool) -> Tick {
    let from = t.sim().tick();
    for _ in 0..200 {
        if reached(t) {
            return t.sim().tick() - from;
        }
        t.step();
    }
    panic!("{what}: never, in 200 ticks");
}

/// From a standstill the Rig is at 128 su a second (4 su a frame) in about 1.5 s (48 frames), and from top speed
/// a Stop brings it to rest in about 0.5 s (16 frames).
#[test]
fn it_reaches_top_speed_in_1_5_seconds_and_stops_in_half_a_second() {
    let mut t = field(RIG, |b| b);
    let goal = from_home(gu(20.0), 0.0);
    let given = give(&mut t, P1, order(&[UNIT], OrderKind::Move(Target::Point(goal))));
    t.run_until(given + 24);
    assert!((1.5..2.5).contains(&speed(&t)), "half way up: {}", speed(&t));
    t.run_until(given + 40);
    assert!(speed(&t) < 3.9, "not yet at top speed: {}", speed(&t));
    t.run_until(given + 56);
    assert!((speed(&t) - 4.0).abs() < 0.05, "at top speed: {}", speed(&t));
    give(&mut t, P1, order(&[UNIT], OrderKind::Stop));
    let frames = first_tick(&mut t, "it stops", |t| speed(t) == 0.0);
    assert!((12..=20).contains(&frames), "stops in {frames} frames");
}

/// Stopped, the Rig turns right round in about 1.1 s (35 frames: the law's SpinRate, 2 × 128 ÷ 90 radians a second).
#[test]
fn stopped_it_turns_right_round_in_about_1_1_seconds() {
    let mut t = field(RIG, |b| b);
    assert_eq!(object(&t, UNIT).facing, 0.0);
    give(
        &mut t,
        P1,
        order(&[UNIT], OrderKind::Move(Target::Point(from_home(-gu(15.0), 0.0)))),
    );
    let frames = first_tick(&mut t, "it faces west", |t| {
        wrap_angle(object(t, UNIT).facing - PI).abs() < 0.1
    });
    assert!((30..=42).contains(&frames), "turns round in {frames} frames");
}

/// A Reverse order backs it up at up to 128 su a second with its facing held, as the law drives it going forward.
#[test]
fn a_reverse_order_backs_it_up_at_128_su_a_second() {
    let mut t = field(RIG, |b| b);
    give(
        &mut t,
        P1,
        order(&[UNIT], OrderKind::Reverse(from_home(-gu(15.0), 0.0))),
    );
    let mut top: f32 = 0.0;
    let mut trace = Vec::new();
    for _ in 0..80 {
        t.step();
        top = top.max(speed(&t));
        trace.push((object(&t, UNIT).facing, speed(&t), object(&t, UNIT).pos.x));
    }
    assert!(
        trace.iter().all(|&(facing, ..)| facing.abs() < 0.1),
        "it keeps facing east: {trace:?}"
    );
    assert!((top - 4.0).abs() < 0.05, "up to 4 su a frame, not past it: {top}");
    assert!(
        object(&t, UNIT).pos.x < HOME.x - gu(3.0),
        "backed up: {}",
        object(&t, UNIT).pos
    );
}

/// A wall across a 30 × 12 map with a gap of `rows` open rows in it; the Rig west of it, to drive to the far side.
fn through_a_gap(rows: &[usize]) -> TestSim {
    let map = (0..12)
        .map(|y| {
            (0..30)
                .map(|x| if x == 12 && !rows.contains(&y) { 'M' } else { '.' })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");
    let start = Vec2::new(5.5 * 64.0, 6.0 * 64.0);
    let mut t = ScenarioBuilder::new(&map)
        .spawn(RIG, Some(P1), SpawnAt::Point(start))
        .start();
    t.without_auto_targeting();
    t.run_until(1);
    let goal = Vec2::new(20.5 * 64.0, 6.0 * 64.0);
    give(&mut t, P1, order(&[UNIT], OrderKind::Move(Target::Point(goal))));
    t.run(1200);
    t
}

/// It is 120 su across: it fits through a gap of two tiles and not through one tile.
#[test]
fn it_fits_through_a_two_tile_gap_and_not_a_narrower_one() {
    let wall = 12.0 * 64.0;
    let through = through_a_gap(&[5, 6]);
    assert!(
        object(&through, UNIT).pos.x > wall + 128.0,
        "through: {}",
        object(&through, UNIT).pos
    );
    let blocked = through_a_gap(&[5]);
    assert!(
        object(&blocked, UNIT).pos.x < wall,
        "stopped at the wall: {}",
        object(&blocked, UNIT).pos
    );
}

/// A Disciple (light infantry) wholly inside the blast takes its share of the 750: its area's part of the circle's,
/// less its PointArmor for each 576 su² of it (`systems/combat.md > AoEDamage`): about 15 for a 24 su square.
#[test]
fn light_infantry_inside_the_blast_takes_about_15() {
    let disciple = ObjectKind::Disciple;
    let spot = east_of_rig(6.0, 0.0, 0.0);
    let mut t = field(DEPLOYED, |b| b.spawn(disciple, Some(P2), SpawnAt::Point(spot)));
    give(&mut t, P1, order(&[UNIT], OrderKind::AttackGround(spot)));
    t.run(60);
    let size = disciple.def().silhouette().expect("a unit");
    let area = size.x * size.y;
    let circle = PI * RADIUS * RADIUS;
    let expected = 750.0 * area / circle - disciple.def().armor.point * area / LIGHT_INFANTRY_AREA;
    let hit = hits_on(&t, id(2));
    let [(_, UNIT, damage)] = hit[..] else {
        panic!("one hit: {hit:?}");
    };
    assert!((damage - expected).abs() < 1e-3, "{damage}, not {expected}");
    assert!((14.0..16.0).contains(&damage), "about 15: {damage}");
}

/// An attack given against a target already in the turret's arc lands its blast 1 s later (32 frames: Aim 0.5 s, Firing
/// 0.5 s), and the next one a cycle of 4 s (128 frames) after it.
#[test]
fn a_shell_lands_a_second_after_an_attack_on_a_target_in_the_arc_and_every_4_seconds() {
    let mut t = spotted(5.0, true);
    let given = give(&mut t, P1, order(&[UNIT], OrderKind::Attack(id(2))));
    t.run(200);
    let blasts = blasts_by(&t, UNIT);
    assert_eq!(blasts.len(), 2, "{blasts:?}");
    assert!(
        (31..=33).contains(&(blasts[0].0 - given)),
        "{} frames",
        blasts[0].0 - given
    );
    assert_eq!(blasts[1].0 - blasts[0].0, 128);
}

/// A shell landing exactly on a stationary Rig's centre does its side-on share (`systems/combat.md >
/// DirectionalArmor`): the 750 over the part of its 184 × 120 box inside the circle, less its PointArmor 2 for each
/// 576 su² of that part, the side multiplier on it all; about 471 by the design, within 2%. Its FullArmor by the area
/// rule is about 77.
#[test]
fn a_shell_centred_on_a_stationary_rig_does_its_side_on_share() {
    let spot = east_of_rig(6.0, 0.0, 0.0) + Vec2::new(92.0, 0.0);
    let mut t = field(DEPLOYED, |b| b.spawn(RIG, Some(P2), SpawnAt::Point(spot)));
    let size = RIG.def().silhouette().expect("a unit");
    let full = full_armor(RIG.def().armor.point, size.x * size.y);
    assert!((full - 77.0).abs() < 0.02 * 77.0, "FullArmor {full}");
    assert_eq!(object(&t, id(2)).facing, 0.0, "stationary, facing east");
    give(&mut t, P1, order(&[UNIT], OrderKind::AttackGround(spot)));
    t.run(60);
    let half = size / 2.0;
    let inside = overlap(spot, RADIUS, spot - half, spot + half);
    let side = sc_sim::rules().tuning.combat.directional_side;
    let circle = PI * RADIUS * RADIUS;
    let expected = (750.0 * inside / circle - RIG.def().armor.point * inside / LIGHT_INFANTRY_AREA) * side;
    let hit = hits_on(&t, id(2));
    let [(_, UNIT, damage)] = hit[..] else {
        panic!("one hit: {hit:?}");
    };
    assert!((damage - expected).abs() < 1e-2, "{damage}, not {expected}");
    assert!((damage - 471.0).abs() < 0.02 * 471.0, "about 471: {damage}");
    assert_eq!(object(&t, id(2)).hp, Some(500.0 - damage));
}

/// It reveals 8 grid units round it: an enemy 7 off is seen by its owner, one 9 off isn't.
#[test]
fn it_sees_8_grid_units() {
    let mut t = field(RIG, |b| {
        b.spawn(PK, Some(P2), SpawnAt::Point(east_of_rig(7.0, half(PK), 0.0)))
            .spawn(PK, Some(P2), SpawnAt::Point(from_home(0.0, gu(9.0) + half(PK))))
    });
    t.run(4);
    assert!(t.sim().is_visible(P1, object(&t, id(2))), "7 grid units off");
    assert!(!t.sim().is_visible(P1, object(&t, id(3))), "9 grid units off");
}

/// The deployed turret turns 135° a second: half a circle in about 1.3 s (43 frames), so a full one in about 2.7 s.
#[test]
fn the_deployed_turret_turns_a_full_circle_in_about_2_7_seconds() {
    let mut t = field(DEPLOYED, |b| b);
    let turret = |t: &TestSim| turret_facing(object(t, UNIT)).expect("a turret");
    let start = turret(&t);
    give(
        &mut t,
        P1,
        order(&[UNIT], OrderKind::AttackGround(from_home(-gu(6.0), 0.0))),
    );
    let mut last = start;
    let mut widest: f32 = 0.0;
    let frames = first_tick(&mut t, "it faces west", |t| {
        widest = widest.max(wrap_angle(turret(t) - last).abs());
        last = turret(t);
        wrap_angle(turret(t) - start).abs() > PI - 0.05
    });
    let rate = 135.0_f32.to_radians() / 32.0;
    assert!((widest - rate).abs() < 0.002, "{widest} rad a frame, not {rate}");
    assert!((40..=48).contains(&frames), "half a circle in {frames} frames");
}
