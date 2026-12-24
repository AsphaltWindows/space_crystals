//! The missile's blast (`factions/cults/units/hand_of_heaven.md > Placeholder stats`; `systems/combat.md > AoEDamage`):
//! a 3x3 building wholly inside takes all the damage, a lone infantry about 12; AoERadius 96 su (1.5 GU). A unit's
//! damage share and effective armour scale with its overlap, and friendly fire applies.

use std::f32::consts::PI;

use super::verification::shooting_range;
use super::*;

/// The circle's area, π × 96² su².
const CIRCLE: f32 = PI * RADIUS * RADIUS;

/// The Junkyard's PointArmor (`factions/cults/structures/junkyard.md > Placeholder stats`), and the armour it meets:
/// PointArmor for each light infantry area of its footprint the circle of 96 su covers (`systems/units.md >
/// FullArmor`).
const JUNKYARD_POINT_ARMOR: f32 = 1.0;
const BUILDING_ARMOR: f32 = JUNKYARD_POINT_ARMOR * CIRCLE / sc_sim::combat::LIGHT_INFANTRY_AREA;

/// A lone infantry's share of the blast: its round Silhouette wholly inside the circle.
const INFANTRY: f32 = DAMAGE * sc_sim::combat::LIGHT_INFANTRY_AREA / CIRCLE;

#[test]
fn a_3x3_building_takes_all_600_less_its_armour() {
    let mut t = shooting_range();
    order(&mut t, 1, P1, &[1], OrderKind::Attack(id(2)));
    until(&mut t, 400, "the landing", |t| !blasts(t).is_empty());
    let [(_, _, taken)] = hits_on(&t, 2)[..] else {
        panic!("one hit: {:?}", hits_on(&t, 2));
    };
    let expected = DAMAGE - BUILDING_ARMOR;
    assert!((taken - expected).abs() < 1e-2, "{taken} for {expected}");
    assert!((expected - 549.43).abs() < 1e-2);
    assert!(t.sim().object(id(2)).is_none(), "450 HP: it fell");
}

/// A lone infantry takes about 12, and friendly fire. Player 2's Militant (2) stands 12 tiles east of the Hand of
/// Heaven, and player 1's own Recruit (3), its spotter, 40 su south of it, both wholly inside the circle as the missile
/// lands on the Militant's centre: each takes 600 × its area / (π × 96²) ≈ 11.87, its FullArmor 0 taking nothing off.
/// The Hand of Heaven, far off, takes nothing.
#[test]
fn a_lone_infantry_takes_about_12_and_own_units_in_the_circle_are_hit_too() {
    let target = centre(18, 12);
    let mut t = cults(40, 24)
        .spawn(HAND, Some(P1), point(centre(6, 12)))
        .spawn(ObjectKind::Militant, Some(P2), point(target))
        .spawn(ObjectKind::Recruit, Some(P1), point(target + Vec2::new(0.0, 40.0)))
        .spawn(ObjectKind::Storage, Some(P2), tile(36, 1))
        .start();
    t.without_auto_targeting();
    order(&mut t, 1, P1, &[1], OrderKind::Attack(id(2)));
    until(&mut t, 400, "the landing", |t| !blasts(t).is_empty());
    assert!((INFANTRY - 11.865).abs() < 5e-3, "{INFANTRY}");
    for n in [2, 3] {
        let [(_, attacker, taken)] = hits_on(&t, n)[..] else {
            panic!("#{n} hit once: {:?}", hits_on(&t, n));
        };
        assert_eq!(attacker, id(1));
        assert!((taken - INFANTRY).abs() < 1e-3, "#{n}: {taken}");
    }
    assert_eq!(hits_on(&t, 1), [], "not the Hand of Heaven");
}

#[test]
fn a_target_that_walks_off_in_the_flight_dodges_the_missile() {
    let target = centre(18, 12);
    let mut t = cults(40, 24)
        .spawn(HAND, Some(P1), point(centre(6, 12)))
        .spawn(ObjectKind::Militant, Some(P2), point(target))
        .spawn(ObjectKind::Recruit, Some(P1), point(centre(22, 12)))
        .spawn(ObjectKind::Storage, Some(P2), tile(36, 1))
        .start();
    t.without_auto_targeting();
    order(&mut t, 1, P1, &[1], OrderKind::Attack(id(2)));
    until(&mut t, 160, "the launch", |t| !launches(t).is_empty());
    let launch = launches(&t)[0];
    assert_eq!(launch.to, target);
    order(
        &mut t,
        launch.tick + 1,
        P2,
        &[2],
        OrderKind::Move(sc_sim::Target::Point(centre(18, 2))),
    );
    until(&mut t, 200, "the landing", |t| !blasts(t).is_empty());
    assert_eq!(blasts(&t), [(launch.lands_at, Some(id(1)), target)]);
    assert!(
        t.pos(2).distance(target) > RADIUS + sc_sim::defs::LIGHT_INFANTRY_DIAMETER / 2.0,
        "out of the circle: {}",
        t.pos(2)
    );
    assert_eq!(hits_on(&t, 2), [], "dodged");
}
