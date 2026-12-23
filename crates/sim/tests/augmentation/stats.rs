//! The amounts as the accessors read them (`factions/cults/augmentation.md > Increments`: Constitution gives +10 MaxHP
//! and +1 melee Damage (unarmed units only), Metabolism +15% movement speed and, for unarmed units, +15% attack speed,
//! `systems/combat.md > AttackSpeed`), and phases 5d and 5e moving and striking by them.

use sc_sim::combat;
use sc_sim::{Increments, Level, Levels, Research, SimEvent, Target};

use super::*;

const RECRUIT: ObjectId = ObjectId(1);
const PLAIN: ObjectId = ObjectId(2);
const MILITANT: ObjectId = ObjectId(3);
const GUNNER: ObjectId = ObjectId(4);
const DISCIPLE: ObjectId = ObjectId(5);

/// Player 1's two Recruits, a Militant, a Gunner and a Disciple, ids 1 to 5, in a row.
fn infantry() -> TestSim {
    let kinds = [
        ObjectKind::Recruit,
        ObjectKind::Recruit,
        ObjectKind::Militant,
        ObjectKind::Gunner,
        ObjectKind::Disciple,
    ];
    let row = (kinds.iter().enumerate()).fold(cults(20, 8), |builder, (i, &kind)| {
        builder.spawn(kind, Some(P1), point(100.0 + 64.0 * i as f32, 200.0))
    });
    row.start()
}

fn levels(constitution: Level, metabolism: Level) -> Research<'static> {
    Research::at(Levels {
        constitution,
        metabolism,
    })
}

/// A Recruit's MaxHP, Damage, FiringDuration and MaxSpeed at `research`.
fn recruit_stats(o: &Object, research: Research) -> (Option<f32>, f32, u32, f32) {
    let weapon = combat::cycling_weapon(o, research).expect("a Recruit strikes");
    (
        o.max_hp_with(research),
        weapon.damage,
        weapon.firing_ticks,
        o.max_speed(research),
    )
}

/// A Militant (MaxHP 45) with Enhanced Constitution at no research: 65; at Level 2: 105: +2 Constitution increments,
/// +6 at Level 2 (`factions/cults/augmentation.md > Augmentation Effects`). A full unit stays full. Its kind's
/// MaxHP, before Augmentations, is still 45.
#[test]
fn a_militant_with_enhanced_constitution_has_65_max_hp_and_105_at_level_2() {
    let mut t = infantry();
    augment(&mut t, MILITANT, RecruitKind::Constitution);
    assert_eq!(hp(&t, MILITANT), (65.0, 65.0));
    let o = object(&t, MILITANT);
    let l2 = levels(Level::L2, Level::NoResearch);
    assert_eq!(
        (o.increments(l2), o.max_hp_with(l2)),
        (Increments::new(6, -3), Some(105.0))
    );
    assert_eq!((o.max_hp(), o.max_hp_with(Research::NONE)), (Some(45.0), Some(65.0)));
}

/// Both at no research are +1 Constitution / +1 Metabolism: a Recruit of MaxHP 55, Damage 4, FiringDuration 4 (its
/// cycle) and MaxSpeed 5.175 (a Plain one's 45, 3, 4 and 4.5: the Recruit's 144 su/s is 4.5 a tick, times
/// 1.15). With Improved Metabolism at Level 2 instead (+6
/// Metabolism / −3 Constitution), MaxHP 15, Damage 0, FiringDuration 2 and MaxSpeed 8.55 (4.5 times 1.9): there are no
/// floors on the results.
#[test]
fn a_recruit_s_amounts_follow_its_augmentations() {
    let mut t = infantry();
    augment(&mut t, RECRUIT, RecruitKind::Both);
    let research = t.sim().research();
    assert_eq!(object(&t, RECRUIT).increments(research), Increments::new(1, 1));
    assert_eq!(
        recruit_stats(object(&t, RECRUIT), research),
        (Some(55.0), 4.0, 4, 5.175)
    );
    assert_eq!(recruit_stats(object(&t, PLAIN), research), (Some(45.0), 3.0, 4, 4.5));
    augment(&mut t, PLAIN, RecruitKind::Metabolism);
    let l2 = levels(Level::NoResearch, Level::L2);
    assert_eq!(recruit_stats(object(&t, PLAIN), l2), (Some(15.0), 0.0, 2, 8.55));
    assert_eq!(hp(&t, PLAIN), (35.0, 35.0), "at no research, −1 Constitution increment");
}

/// `factions/cults/units/disciple.md > AttackAttributes`
#[test]
fn armed_infantry_get_only_the_max_hp_and_the_speed() {
    let mut t = infantry();
    for unit in [MILITANT, GUNNER, DISCIPLE] {
        augment(&mut t, unit, RecruitKind::Both);
    }
    let l2 = levels(Level::L2, Level::L2);
    for unit in [MILITANT, GUNNER, DISCIPLE] {
        let o = object(&t, unit);
        let own = o.def().unit.as_ref().expect("a unit").attack;
        // The Gunner's 128 su/s is 4 a tick, the others' 144 su/s 4.5, times Metabolism's 1.45.
        let speed = if unit == GUNNER { 5.8 } else { 6.525 };
        assert_eq!(
            (o.max_hp_with(l2), o.max_speed(l2)),
            (Some(75.0), speed),
            "{:?}",
            o.kind
        );
        assert_eq!(combat::cycling_weapon(o, l2), own, "{:?}", o.kind);
    }
}

/// Phase 5d moves a unit at its top speed with its Augmentations': a Recruit with Improved Metabolism at no research
/// (+2 Metabolism increments) walks 5.85 space units a tick (4.5 times 1.3), a Plain one 4.5. They walk in strides
/// (`systems/units.md > StrideMovement`), each part of a cycle covering the same share of it, the faster in less time:
/// measured over 80 ticks, five of a Plain one's cycles of 16 ticks (72 su) and six and a half of the other's of
/// 16 ÷ 1.3 ticks (a whole number of their half cycles, which their patterns repeat), to a grain, each facing its goal
/// from the start, alone in its lane.
#[test]
fn a_recruit_with_improved_metabolism_walks_faster() {
    // Two Recruits 400 su apart, each with a lane of 1000 su east to itself.
    let mut t = cults(40, 12)
        .spawn(ObjectKind::Recruit, Some(P1), point(200.0, 200.0))
        .spawn(ObjectKind::Recruit, Some(P1), point(200.0, 600.0))
        .start();
    augment(&mut t, RECRUIT, RecruitKind::Metabolism);
    for (unit, (x, y)) in [(RECRUIT, (1200.0, 200.0)), (PLAIN, (1200.0, 600.0))] {
        let (goal, from) = (Vec2::new(x, y), object(&t, unit).pos);
        t.face(unit.0, sc_sim::math::vector_angle(goal - from));
        t.order_at(next(&t), P1, &[unit], OrderKind::Move(Target::Point(goal)), false);
    }
    let start = object(&t, PLAIN).pos;
    while object(&t, PLAIN).pos == start {
        assert!(t.sim().tick() < 40, "it never set off");
        t.step();
    }
    let mut walked = [RECRUIT, PLAIN].map(|unit| object(&t, unit).pos.distance(object(&t, unit).prev_pos));
    for _ in 1..80 {
        t.step();
        for (sum, unit) in walked.iter_mut().zip([RECRUIT, PLAIN]) {
            *sum += object(&t, unit).pos.distance(object(&t, unit).prev_pos);
        }
    }
    let speeds = walked.map(|sum| sum / 80.0);
    assert!(
        (speeds[0] - 5.85).abs() < 1e-2 && (speeds[1] - 4.5).abs() < 1e-3,
        "{speeds:?}"
    );
}

/// The HP damage of each of `attacker`'s hits, and the ticks of its attacks.
fn blows(t: &TestSim, attacker: ObjectId) -> (Vec<f32>, Vec<Tick>) {
    let hits = (t.events().iter()).filter_map(|(_, e)| match *e {
        SimEvent::Hit {
            attacker: a, damage, ..
        } if a == attacker => Some(damage),
        _ => None,
    });
    let ticks = (t.events().iter()).filter_map(|&(tick, ref e)| match *e {
        SimEvent::Attacked { attacker: a, .. } if a == attacker => Some(tick),
        _ => None,
    });
    (hits.collect(), ticks.collect())
}

/// Phase 5e strikes with the weapon as the Augmentations make it: a Recruit with both at no research hits for 4 where
/// a Plain one, in the same place against the same kind of target, hits for 3, and strikes every 21 ticks rather
/// than every 24 (+15% attack speed, `systems/combat.md > AttackSpeed`; `factions/cults/units/recruit.md >
/// AttackAttributes`: Aim 4, Fire 16, Cooldown 2, Reload 2).
#[test]
fn a_recruit_with_both_strikes_harder_and_faster() {
    let mut t = cults(20, 12)
        .spawn(ObjectKind::Recruit, Some(P1), point(200.0, 200.0))
        .spawn(ObjectKind::Recruit, Some(P2), point(240.0, 200.0))
        .spawn(ObjectKind::Recruit, Some(P1), point(200.0, 600.0))
        .spawn(ObjectKind::Recruit, Some(P2), point(240.0, 600.0))
        .start();
    t.without_auto_targeting();
    augment(&mut t, id(1), RecruitKind::Both);
    t.at(next(&t), P1, attack(&[id(1)], id(2)));
    t.at(next(&t), P1, attack(&[id(3)], id(4)));
    t.run(120);
    let ((both, both_at), (plain, plain_at)) = (blows(&t, id(1)), blows(&t, id(3)));
    assert!(both.len() >= 3 && plain.len() >= 3, "{both:?} {plain:?}");
    assert!(
        both.iter().all(|&d| (d * 3.0 - plain[0] * 4.0).abs() < 1e-3),
        "{both:?} {plain:?}"
    );
    assert!(plain.iter().all(|&d| d == plain[0]), "{plain:?}");
    assert!(both_at.windows(2).all(|w| w[1] - w[0] == 21), "{both_at:?}");
    assert!(plain_at.windows(2).all(|w| w[1] - w[0] == 24), "{plain_at:?}");
}
