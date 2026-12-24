//! The augmentation lines' Level 3 (`factions/cults/structures/temple.md > Research (first set)`): behind its Level 2
//! and a finished Shrine, and its amounts (`factions/cults/augmentation.md > Augmentation Effects`) on every unit with
//! that Augmentation, HP following MaxHP (`factions/cults/augmentation.md > Increments`).

use sc_sim::{ResearchLine, combat};

use super::*;

const EC3: Tech = Tech::EnhancedConstitutionL3;
const IM3: Tech = Tech::ImprovedMetabolismL3;
const SHRINE: ObjectKind = ObjectKind::Shrine;

/// `factions/cults/structures/temple.md > Placeholder stats`: Level 3 costs 200 Space Crystals and 3840 frames.
const L3_PRICE: u32 = 200;
const L3_FRAMES: Tick = 3840;

/// Grants player 1 `techs` in the next tick (`DebugCommand::CompleteResearch`), and runs it.
fn grant(t: &mut TestSim, techs: &[Tech]) {
    let now = t.sim().tick() + 1;
    for &tech in techs {
        t.grant_at(now, P1, tech);
    }
    run_checked(t, now);
}

/// Unit `unit`'s MaxSpeed and its own attack's Damage, at its owner's levels.
fn speed_and_damage(t: &TestSim, unit: ObjectId) -> (f32, f32) {
    let research = t.sim().research();
    let o = t.sim().object(unit).expect("on the map");
    let weapon = combat::cycling_weapon(o, research).expect("it strikes");
    (o.max_speed(research), weapon.damage)
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

/// With Level 2 done, Level 3 is the line's next level, and wants a Shrine (`Reject::Requires`) until one is finished;
/// with one, spawned complete, it is taken and paid, 200 Space Crystals, and completes in its 3840 frames over six,
/// 320 ticks; the line has no next level then. The other line's Level 3 wants its own Level 2 first.
#[test]
fn level_3_wants_a_shrine_then_is_queued_and_completes() {
    let (mut t, _) = staffed(6);
    grant(&mut t, &[EC1, EC2]);
    let constitution = ResearchLine::EnhancedConstitution;
    assert_eq!(t.sim().next_tech(P1, constitution), Some(EC3));
    assert_eq!(validate(&t, research(&[T1], EC3)), Err(Reject::Requires(SHRINE)));
    assert_eq!(validate(&t, research(&[T1], IM3)), Err(Reject::RequiresTech(IM2)));
    let now = t.sim().tick() + 1;
    let shrine = spawn_structure(&mut t, now, SHRINE, tile(20, 16));
    run_checked(&mut t, now);
    assert!(
        t.sim()
            .object(shrine)
            .is_some_and(|o| o.kind == SHRINE && o.is_operational())
    );
    assert_eq!(validate(&t, research(&[T1], EC3)), Ok(()));
    let queue_at = now + 1;
    t.at(queue_at, P1, research(&[T1], EC3));
    run_checked(&mut t, queue_at);
    assert_eq!(bank(&t, P1), BANK - L3_PRICE);
    assert_eq!(queue(&t, T1), [EC3]);
    run_checked(&mut t, queue_at + L3_FRAMES / 6 - 1);
    assert_eq!(completed(&t), [(queue_at + L3_FRAMES / 6 - 1, T1, EC3)]);
    assert_eq!(techs(&t, P1), [EC1, EC2, EC3]);
    assert_eq!(validate(&t, research(&[T1], EC3)), Err(Reject::Researched(EC3)));
    assert_eq!(t.sim().next_tech(P1, constitution), None, "the line is done");
}

/// Level 3's amounts on Recruits (MaxHP 45, Damage 3, MaxSpeed 4.5) at both lines' Level 2, then Improved Metabolism
/// Level 3, then Enhanced Constitution Level 3:
/// - Improved Metabolism, −3/+6 then −4/+8: full at 15/15, capped at its new MaxHP, 5/5; at Level 3 it moves at 9.9,
///   2.2 times its base speed, and its Damage is −1, so each of its hits on a Plain Recruit does the minimum, 0.5
///   (`systems/combat.md > MinimumDamage`). One hurt to 4 or below keeps its HP, below the new 5.
/// - Enhanced Constitution, +6/−3 then +8/−4: 105/105 to 125/125, still full, moving at 1.8, 40% of its base speed;
///   one hurt keeps its damage, its HP 20 up.
/// - Both: +3/+3 (75/75), then +2/+5 (65/65, capped), then +4/+4: 85/85, full, at 7.2, 1.6 times its base speed.
#[test]
fn level_3_amounts_follow_on_every_unit_with_its_augmentation() {
    let (mut t, _) = staffed(6);
    grant(&mut t, &[EC1, EC2, IM1, IM2]);
    let now = t.sim().tick() + 1;
    let first = next_id(&t);
    let kinds = [
        RecruitKind::Metabolism,
        RecruitKind::Metabolism,
        RecruitKind::Constitution,
        RecruitKind::Constitution,
        RecruitKind::Both,
    ];
    for i in 0..kinds.len() {
        t.spawn_unit_at(now, RECRUIT, P1, Vec2::new(1500.0, 200.0 + 96.0 * i as f32));
    }
    let units: Vec<ObjectId> = (0..kinds.len() as u32).map(|i| id(first + i)).collect();
    for (&unit, &kind) in units.iter().zip(&kinds) {
        set_augmentation(&mut t, now + 1, unit, kind);
    }
    run_checked(&mut t, now + 1);
    let [im, im_hurt, ec, ec_hurt, both] = units[..] else {
        unreachable!()
    };
    assert_eq!(
        [im, im_hurt, ec, ec_hurt, both].map(|unit| hp(&t, unit)),
        [(15.0, 15.0), (15.0, 15.0), (105.0, 105.0), (105.0, 105.0), (75.0, 75.0)]
    );
    let low = hurt(&mut t, im_hurt, 4.0);
    assert!(low > 0.0 && low <= 4.0, "{low}");
    let ec_low = hurt(&mut t, ec_hurt, 90.0);

    grant(&mut t, &[IM3]);
    assert_eq!(hp(&t, im), (5.0, 5.0), "capped at its new MaxHP");
    assert_eq!(hp(&t, im_hurt), (low, 5.0), "below it, kept");
    assert_eq!(hp(&t, both), (65.0, 65.0));
    assert_eq!(hp(&t, ec), (105.0, 105.0), "the other line's");
    let (speed, damage) = speed_and_damage(&t, im);
    assert!(near(speed, 9.9) && near(speed / 2.0, 4.95), "{speed}");
    assert_eq!(damage, -1.0);

    grant(&mut t, &[EC3]);
    assert_eq!(hp(&t, ec), (125.0, 125.0), "a full unit stays full");
    assert_eq!(hp(&t, ec_hurt), (ec_low + 20.0, 125.0), "its damage kept");
    assert_eq!(hp(&t, both), (85.0, 85.0));
    assert_eq!(hp(&t, im), (5.0, 5.0));
    let (speed, damage) = speed_and_damage(&t, ec);
    assert!(near(speed, 1.8) && near(speed / 2.0, 0.9), "{speed}");
    assert_eq!(damage, 11.0);
    let (speed, damage) = speed_and_damage(&t, both);
    assert!(near(speed, 7.2), "{speed}");
    assert_eq!(damage, 7.0);

    // The Improved Metabolism Recruit strikes a Plain Recruit of player 2's: each hit does the minimum.
    let now = t.sim().tick() + 1;
    let at = t.sim().object(im).expect("on the map").pos + Vec2::new(28.0, 0.0);
    t.spawn_unit_at(now, RECRUIT, P2, at);
    run_checked(&mut t, now);
    let target = (t.events().iter().rev())
        .find_map(|(_, e)| match *e {
            SimEvent::Spawned(spawned) => Some(spawned),
            _ => None,
        })
        .expect("the target spawned");
    t.order_at(now + 1, P1, &[im], OrderKind::Attack(target), false);
    run_checked(&mut t, now + 60);
    let hits: Vec<f32> = (t.events().iter())
        .filter_map(|(_, e)| match *e {
            SimEvent::Hit { attacker, damage, .. } if attacker == im => Some(damage),
            _ => None,
        })
        .collect();
    assert!(hits.len() >= 2 && hits.iter().all(|&d| d == 0.5), "{hits:?}");
}
