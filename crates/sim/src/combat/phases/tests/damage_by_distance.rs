//! `systems/mechanics/damage_by_distance.md`, through the whole sim: no type of the design built yet has damage by
//! distance, so a test gives the Guard (FullyConnected) an attack of MaxDamage 9, MinDamage 3 and Range 4 with
//! `defs::test_defs`, against a Peacekeeper of player 2.

use super::*;
use crate::combat::falloff_damage;
use crate::defs::test_defs::TestDef;
use crate::defs::{Armor, Falloff};
use crate::events::SimEvent;
use crate::orders::{OrderKind, Target};
use crate::shape::Shape;
use crate::testing::{ScenarioBuilder, TestSim};
use crate::units::{Tick, gu};

const P2: PlayerId = PlayerId(2);
const SHOOTER: ObjectId = ObjectId(1);
const TARGET: ObjectId = ObjectId(2);
/// Where the shooter stands.
const FROM: Vec2 = Vec2::new(200.0, 320.0);
/// The distance from the Guard's centre to the Peacekeeper's edge when the two touch: half the Guard's 36 su
/// Silhouette.
const TOUCHING: f32 = 18.0;

/// The Guard's attack given MaxDamage 9, MinDamage 3 and Range 4, Aim, Cooldown 1 and Reload 5, and `hits` hits
/// `interval` ticks apart in its Firing.
fn falloff(hits: u8, interval: u8) -> AttackAttrs {
    let guard = ObjectKind::Guard.def().unit.as_ref().unwrap().attack.unwrap();
    AttackAttrs {
        damage: 9.0,
        range: 4.0,
        aim_ticks: 1,
        firing_ticks: (u32::from(hits) - 1) * u32::from(interval) + 1,
        cooldown_ticks: 1,
        reload_ticks: 5,
        hit_count: hits,
        hit_interval: interval,
        falloff: Some(Falloff { min_damage: 3.0 }),
        ..guard
    }
}

/// While they live, the Guard attacks with `attack`, and the Peacekeeper has PointArmor `armor` and plenty of HP.
fn defs(attack: AttackAttrs, armor: f32) -> (TestDef, TestDef) {
    let mut target = ObjectKind::Peacekeeper.def().clone();
    (target.max_hp, target.armor) = (
        Some(1000.0),
        Armor {
            point: armor,
            full: 0.0,
        },
    );
    (
        TestDef::unit(ObjectKind::Guard, |unit| unit.attack = Some(attack)),
        TestDef::set(target),
    )
}

/// `map`, the Guard of player 1 at [`FROM`] and the Peacekeeper to the east, its near edge `distance` space units from
/// the Guard's centre (`systems/combat.md > Range Measurement`), which the Guard is ordered to attack.
fn scene(map: &str, distance: f32) -> TestSim {
    let mut t = ScenarioBuilder::new(map).start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Guard, MINE, FROM)
        .spawn_unit_at(1, ObjectKind::Peacekeeper, P2, FROM + Vec2::new(distance + 12.0, 0.0))
        .order_at(2, MINE, &[SHOOTER], OrderKind::Attack(TARGET), false);
    t
}

/// The distance between the two now, from the Guard's centre to the Peacekeeper's shape, space units.
fn distance(t: &TestSim) -> f32 {
    let shape = |id| {
        let o = t.sim().object(id).unwrap();
        Shape::silhouette(o.kind, o.pos, o.facing)
    };
    shape(SHOOTER).range_to(&shape(TARGET))
}

/// Runs to the shooter's next hit on the Peacekeeper: the HP it took, and the distance at the end of that tick.
fn next_hit(t: &mut TestSim) -> (f32, f32) {
    let start = t.events().len();
    loop {
        assert!(t.sim().tick() < 300, "it never hit\n{}", t.ascii(None));
        t.step();
        let hit = t.events()[start..].iter().find_map(|(_, e)| match *e {
            SimEvent::Hit {
                target: TARGET, damage, ..
            } => Some(damage),
            _ => None,
        });
        if let Some(damage) = hit {
            return (damage, distance(t));
        }
    }
}

/// 16 × 10 open tiles.
const OPEN: &str = "
    ................
    ................
    ................
    ................
    ................
    ................
    ................
    ................
    ................
    ................
";

/// By the distance from the Guard's centre (`systems/mechanics/damage_by_distance.md > Point-blank`): 9 (MaxDamage)
/// touching, at half its 36 su width; 8 at 30 su (9 less 6 x 12/238, rounded down); 6 at 137 su, halfway between 18 su
/// and its Range (exactly: not 5.9999 rounded down to 5); 3 at exactly 4 grid units, its Range; against PointArmor 1,
/// each one lower.
#[test]
fn a_hit_deals_less_the_farther_its_target() {
    for (armor, expected) in [(0.0, [9.0, 8.0, 6.0, 3.0]), (1.0, [8.0, 7.0, 5.0, 2.0])] {
        for (off, expected) in [TOUCHING, 30.0, 137.0, gu(4.0)].into_iter().zip(expected) {
            let _defs = defs(falloff(1, 0), armor);
            let mut t = scene(OPEN, off);
            let (damage, at) = next_hit(&mut t);
            assert_eq!(at, off, "the two kept their places");
            assert_eq!(damage, expected, "{off} su off, PointArmor {armor}");
        }
    }
}

/// 16 × 10 tiles: level 1 up to x = 256 su, a ramp down to level 0 across the next tile, and level 0 from x = 320 su.
const HIGH_GROUND: &str = "
    ................
    ................
    ................
    ................
    ................
    ................
    ................
    ................
    ................
    ................

    11111000000000000
    11111000000000000
    11111000000000000
    11111000000000000
    11111000000000000
    11111000000000000
    11111000000000000
    11111000000000000
    11111000000000000
    11111000000000000
    11111000000000000
";

/// From higher ground its Range is 5 grid units (`core/vision.md > ElevationModifier`): it hits a target 4.5 grid
/// units from its centre, beyond its base Range, for MinDamage.
#[test]
fn beyond_its_base_range_a_hit_deals_min_damage() {
    let _defs = defs(falloff(1, 0), 0.0);
    let mut t = scene(HIGH_GROUND, gu(4.5));
    assert_eq!(t.sim().map().elevation_level(FROM), 1);
    let (damage, at) = next_hit(&mut t);
    assert_eq!(at, gu(4.5));
    assert_eq!(damage, 3.0);
}

/// 3 hits 12 ticks apart at a Peacekeeper that runs east from point-blank as they land: each hit by its own distance as
/// it is delivered.
#[test]
fn each_hit_of_a_multi_hit_attack_takes_its_own_distance() {
    let attack = falloff(3, 12);
    let _defs = defs(attack, 0.0);
    let mut t = scene(OPEN, TOUCHING);
    let away = FROM + Vec2::new(gu(12.0), 0.0);
    t.order_at(6, P2, &[TARGET], OrderKind::Move(Target::Point(away)), false);
    let hits: Vec<(Tick, f32, f32)> = (0..3)
        .map(|_| {
            let (damage, at) = next_hit(&mut t);
            (t.sim().tick(), damage, at)
        })
        .collect();
    let falloff = attack.falloff.unwrap();
    for &(tick, damage, at) in &hits {
        assert_eq!(
            damage,
            falloff_damage(&attack, falloff, TOUCHING, at),
            "tick {tick}, {at} su off"
        );
    }
    assert!(hits[0].1 > hits[2].1, "it ran: {hits:?}");
}
