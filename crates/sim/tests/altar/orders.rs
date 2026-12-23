//! Augmentation orders (`factions/cults/augmentation.md > Altar > Augmentation Orders`): the costs and durations of the
//! three orders, and when the unit's AugmentationState is updated. Also the unit's HP as its MaxHP changes
//! (`factions/cults/augmentation.md > Increments`), and which unit an order takes.

use sc_sim::combat;

use super::*;

/// Unit `unit`'s MaxHP, Damage, FiringDuration and MaxSpeed, its Augmentations' at its owner's research levels (no
/// research until the Temple), on the map.
fn stats(t: &TestSim, unit: ObjectId) -> (Option<f32>, f32, u32, f32) {
    let research = t.sim().research();
    let o = t.sim().object(unit).expect("on the map");
    let weapon = combat::cycling_weapon(o, research).expect("it strikes");
    (
        o.max_hp_with(research),
        weapon.damage,
        weapon.firing_ticks,
        o.max_speed(research),
    )
}

/// The units that came out augmented so far, as `(tick, unit)`.
fn augmented(t: &TestSim) -> Vec<(Tick, ObjectId)> {
    produced(t).into_iter().map(|(tick, _, unit)| (tick, unit)).collect()
}

/// `factions/cults/augmentation.md > Augmentation Effects`
#[test]
fn w_q_q_gives_the_first_militant_in_enhanced_constitution_for_25_space_crystals_in_96_ticks() {
    let (mut t, order) = filled(&[MILITANT; 3], &[]);
    let start = t.sim().tick() + 1;
    t.at(start, P1, rally(&[A1], RALLY));
    let constitution = AugmentOrder::EnhancedConstitution;
    t.at(start, P1, augment(&[A1], MILITANT, RecruitKind::Plain, constitution));
    run_checked(&mut t, start);
    assert_eq!(bank(&t, P1), BANK - 25);
    assert_eq!(reserved(&t, A1), [[order[0]]]);
    assert_eq!(t.sim().free_units_of(A1, MILITANT, RecruitKind::Plain), order[1..]);
    assert_eq!(t.sim().pool_counts_of(A1, MILITANT), [2, 0, 0, 0]);
    assert_eq!(t.sim().room(A1), 7, "the reserved Militant is inside");
    let queued = SimEvent::AugmentQueued {
        producer: A1,
        unit: order[0],
        order: constitution,
    };
    assert!(t.events().iter().any(|(tick, e)| *tick == start && *e == queued));
    run_checked(&mut t, start + 94);
    assert_eq!(produced(&t), [], "augmenting");
    assert_eq!(augmentation(&t, order[0]), Augmentation::default(), "not yet");
    step_checked(&mut t);
    assert_eq!(
        produced(&t),
        [(start + 95, A1, order[0])],
        "96 ticks, the command's first"
    );
    let militant = t.sim().object(order[0]).expect("out");
    assert_eq!(
        (militant.kind, militant.augmentation),
        (MILITANT, Augmentation::of(RecruitKind::Constitution))
    );
    assert!(in_the_exit(militant.pos), "in the doorway of side C: {}", militant.pos);
    assert_eq!(hp(&t, order[0]), (65.0, 65.0));
    // The Militant's 144 su/s is 4.5 a tick; its -1 Metabolism takes 15%: 3.825
    // (`factions/cults/augmentation.md > Augmentation Effects`).
    assert_eq!(stats(&t, order[0]), (Some(65.0), 4.0, 2, 3.825));
    assert!(!(t.events().iter()).any(|(_, e)| matches!(e, SimEvent::KindChanged { .. })));
    assert!(exits(&t).is_empty(), "augmented, not let out");
    assert_eq!((inside(&t, A1), reserved(&t, A1)), (order[1..].to_vec(), Vec::new()));
    assert_eq!(t.sim().pool_counts_of(A1, MILITANT), [2, 0, 0, 0]);
    run_for(&mut t, 320);
    let militant = t.sim().object(order[0]).expect("out");
    assert!(
        militant.pos.distance(RALLY) < 40.0,
        "at the rally point: {}",
        militant.pos
    );
    assert_eq!(bank(&t, P1), BANK - 25);
}

/// `factions/cults/augmentation.md > Increments`
#[test]
fn a_hurt_militant_keeps_the_damage_it_took() {
    let (mut t, units) = spawned(&[MILITANT]);
    let left = hurt(&mut t, units[0], 32.0);
    assert!(left > 0.0 && left <= 32.0, "{left}");
    go_in(&mut t, &units);
    let start = t.sim().tick() + 1;
    let constitution = AugmentOrder::EnhancedConstitution;
    t.at(start, P1, augment(&[A1], MILITANT, RecruitKind::Plain, constitution));
    run_checked(&mut t, start + 95);
    assert_eq!(augmented(&t), [(start + 95, units[0])]);
    assert_eq!(hp(&t, units[0]), (left + 20.0, 65.0), "the damage stays");
}

/// Both, on a Recruit: 50 Space Crystals and 192 ticks. Result: MaxHP 55, Damage 4, speed 5.175 a tick (the Recruit's
/// 144 su/s is 4.5 a tick, times Improved Metabolism's 1.15),
/// FiringDuration 14 (`factions/cults/augmentation.md > Augmentation Effects`: both at no research are +1 Constitution /
/// +1 Metabolism; a Plain Recruit's are 45, 3, 4 and 8, and the Recruit is unarmed, so it gets +1 melee Damage and +15%
/// attack speed, `systems/combat.md > AttackSpeed`). One order, applying both, for the Recruit that entered first: out after 192 ticks (6 s),
/// full.
#[test]
fn both_gives_a_recruit_55_max_hp_4_damage_a_speed_of_2_3_and_14_ticks_of_firing_for_50_space_crystals() {
    let (mut t, order) = filled(&[RECRUIT; 2], &[]);
    let start = t.sim().tick() + 1;
    t.at(
        start,
        P1,
        augment(&[A1], RECRUIT, RecruitKind::Plain, AugmentOrder::Both),
    );
    run_checked(&mut t, start);
    assert_eq!(bank(&t, P1), BANK - 50);
    assert_eq!(reserved(&t, A1), [[order[0]]]);
    run_checked(&mut t, start + 190);
    assert_eq!(produced(&t), [], "augmenting");
    step_checked(&mut t);
    assert_eq!(augmented(&t), [(start + 191, order[0])], "192 ticks");
    let recruit = t.sim().object(order[0]).expect("out");
    assert_eq!(
        (recruit.kind, recruit.augmentation),
        (RECRUIT, Augmentation::of(RecruitKind::Both))
    );
    assert_eq!(stats(&t, order[0]), (Some(55.0), 4.0, 4, 5.175));
    assert_eq!(hp(&t, order[0]), (55.0, 55.0));
    assert_eq!(inside(&t, A1), [order[1]]);
    assert_eq!(t.sim().pool_counts_of(A1, RECRUIT), [1, 0, 0, 0]);
}

/// `factions/cults/augmentation.md > Increments`
#[test]
fn improved_metabolism_caps_a_hurt_recruit_s_hp_and_never_kills() {
    let (mut t, units) = spawned(&[RECRUIT; 2]);
    let (scratched, wounded) = (units[0], units[1]);
    let above = hurt(&mut t, scratched, 36.0);
    assert!(above > 35.0, "{above}");
    let below = hurt(&mut t, wounded, 10.0);
    assert!(below > 0.0 && below <= 10.0, "{below}");
    assert_eq!(go_in(&mut t, &[scratched]), [scratched]);
    assert_eq!(go_in(&mut t, &[wounded]), [scratched, wounded]);
    let start = t.sim().tick() + 1;
    let metabolism = AugmentOrder::ImprovedMetabolism;
    t.at(start, P1, augment(&[A1], RECRUIT, RecruitKind::Plain, metabolism));
    t.at(start, P1, augment(&[A1], RECRUIT, RecruitKind::Plain, metabolism));
    run_checked(&mut t, start);
    assert_eq!(reserved(&t, A1), [[scratched], [wounded]]);
    run_checked(&mut t, start + 191);
    assert_eq!(augmented(&t), [(start + 95, scratched), (start + 191, wounded)]);
    assert_eq!(hp(&t, scratched), (35.0, 35.0), "capped");
    assert_eq!(hp(&t, wounded), (below, 35.0), "unchanged");
    for unit in [scratched, wounded] {
        // The Recruit's 4.5 a tick, times 1.30 for its +2 Metabolism: 5.85.
        assert_eq!(stats(&t, unit), (Some(35.0), 2.0, 3, 5.85));
    }
    assert!(!(t.events().iter()).any(|(_, e)| matches!(e, SimEvent::Died { .. })));
}

/// `factions/cults/augmentation.md > Augmentation Orders`
#[test]
fn the_unit_of_the_type_and_state_that_entered_first_is_augmented_first() {
    let kinds = [RECRUIT, MILITANT, RECRUIT, MILITANT, MILITANT, MILITANT];
    let (mut t, order) = filled(&kinds, &[(5, RecruitKind::Constitution)]);
    let plain = inside_of(&t, A1, MILITANT, RecruitKind::Plain);
    let constitution = inside_of(&t, A1, MILITANT, RecruitKind::Constitution);
    let recruits = inside_of(&t, A1, RECRUIT, RecruitKind::Plain);
    assert_eq!((plain.len(), constitution.len(), recruits.len()), (3, 1, 2));
    let start = t.sim().tick() + 1;
    let metabolism = AugmentOrder::ImprovedMetabolism;
    t.at(start, P1, augment(&[A1], MILITANT, RecruitKind::Plain, metabolism));
    t.at(
        start,
        P1,
        augment(&[A1], MILITANT, RecruitKind::Constitution, metabolism),
    );
    let enhanced = AugmentOrder::EnhancedConstitution;
    t.at(start, P1, augment(&[A1], MILITANT, RecruitKind::Plain, enhanced));
    run_checked(&mut t, start);
    assert_eq!(bank(&t, P1), BANK - 75);
    assert_eq!(reserved(&t, A1), [[plain[0]], [constitution[0]], [plain[1]]]);
    assert_eq!(t.sim().free_units_of(A1, MILITANT, RecruitKind::Plain), [plain[2]]);
    assert_eq!(t.sim().pool_counts_of(A1, RECRUIT), [2, 0, 0, 0]);
    run_for(&mut t, 300);
    assert_eq!(
        augmented(&t),
        [
            (start + 95, plain[0]),
            (start + 191, constitution[0]),
            (start + 287, plain[1])
        ]
    );
    let out = [plain[0], constitution[0], plain[1]];
    assert_eq!(
        out.map(|unit| augmentation(&t, unit).kind()),
        [RecruitKind::Metabolism, RecruitKind::Both, RecruitKind::Constitution]
    );
    let left: Vec<ObjectId> = order.into_iter().filter(|unit| !out.contains(unit)).collect();
    assert_eq!(inside(&t, A1), left, "the two Recruits and the third Plain Militant");
}
