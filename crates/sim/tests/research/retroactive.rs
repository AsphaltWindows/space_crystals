//! A completed level changes everyone (`factions/cults/augmentation.md > Research applies to everyone`). HP follows the
//! MaxHP rule (`factions/cults/augmentation.md > Increments`), and the amounts are those of
//! `factions/cults/augmentation.md > Augmentation Effects`. Every stat is read through the accessors, at its owner's
//! research levels (`Sim::research`).

use sc_sim::{AugmentOrder, combat};

use super::*;

/// Unit `unit`'s melee Damage, FiringDuration and MaxSpeed at its owner's research levels, on the map.
fn stats(t: &TestSim, unit: ObjectId) -> (f32, u32, f32) {
    let research = t.sim().research();
    let o = t.sim().object(unit).expect("on the map");
    let weapon = combat::cycling_weapon(o, research).expect("it strikes");
    (weapon.damage, weapon.firing_ticks, o.max_speed(research))
}

/// Player 1's units of `kinds`, spawned in a column at x = 1500 around y = 300 in the next tick, each given the
/// Augmentations of its kind (a debug command, the tick after): their ids, with that tick run.
fn spawn_augmented(t: &mut TestSim, kinds: &[(ObjectKind, RecruitKind)]) -> Vec<ObjectId> {
    let now = t.sim().tick() + 1;
    let first = next_id(t);
    for (i, &(kind, _)) in (0..).zip(kinds) {
        t.spawn_unit_at(now, kind, P1, Vec2::new(1500.0, 200.0 + 64.0 * i as f32));
    }
    let units: Vec<ObjectId> = (0..kinds.len() as u32).map(|i| id(first + i)).collect();
    for (&unit, &(_, augmentation)) in units.iter().zip(kinds) {
        if augmentation != RecruitKind::Plain {
            set_augmentation(t, now + 1, unit, augmentation);
        }
    }
    run_checked(t, now + 1);
    units
}

/// Queues `tech` at the Temple in the next tick and runs until it completes: the tick it does.
fn complete(t: &mut TestSim, tech: Tech) -> Tick {
    let now = t.sim().tick() + 1;
    t.at(now, P1, research(&[T1], tech));
    let before = completed(t).len();
    while completed(t).len() == before {
        assert!(t.sim().tick() < now + L2_FRAMES, "{tech:?} never completes");
        step_checked(t);
    }
    let (done, _, completed_tech) = *completed(t).last().unwrap();
    assert_eq!(completed_tech, tech);
    done
}

/// Augment a Recruit, then complete Enhanced Constitution L1: the existing Recruit's MaxHP rises from +20 to +40, and
/// its HP rises by 20. Two Enhanced Constitution Recruits on the map, one hurt and one at full HP, 65 MaxHP (45, and +2
/// Constitution): in the tick Level 1 completes they go to 85, +4 Constitution, their HP 20 up, so the hurt one keeps
/// its damage and the other stays full; their melee Damage from 5 to 7, their FiringDuration 1 tick longer and their
/// MaxSpeed 3.15 (−2 Metabolism for −1, `systems/combat.md > AttackSpeed`), as an unarmed unit's. A Plain Recruit
/// doesn't change.
#[test]
fn level_1_raises_an_enhanced_constitution_recruits_max_hp_from_plus_20_to_plus_40_and_its_hp_by_20() {
    let (mut t, _) = staffed(6);
    let constitution = (RECRUIT, RecruitKind::Constitution);
    let units = spawn_augmented(&mut t, &[constitution, constitution, (RECRUIT, RecruitKind::Plain)]);
    let (hurt_one, full, plain) = (units[0], units[1], units[2]);
    let left = hurt(&mut t, hurt_one, 45.0);
    assert!(left > 20.0 && left <= 45.0, "{left}");
    assert_eq!(
        [hp(&t, hurt_one), hp(&t, full), hp(&t, plain)],
        [(left, 65.0), (65.0, 65.0), (45.0, 45.0)]
    );
    let (damage, firing, speed) = stats(&t, full);
    assert_eq!(damage, 5.0, "3, and +2 Constitution");
    assert_eq!(speed, 3.825, "−1 Metabolism: 0.85 times the Recruit's 4.5");
    let plain_stats = stats(&t, plain);
    let now = t.sim().tick() + 1;
    t.at(now, P1, research(&[T1], EC1));
    run_checked(&mut t, now + L1_FRAMES / 6 - 2);
    assert_eq!(hp(&t, hurt_one), (left, 65.0), "the tick before");
    step_checked(&mut t);
    assert_eq!(completed(&t), [(now + L1_FRAMES / 6 - 1, T1, EC1)]);
    assert_eq!(hp(&t, hurt_one), (left + 20.0, 85.0), "at once, its HP 20 up");
    assert_eq!(hp(&t, full), (85.0, 85.0), "full, it stays full");
    assert_eq!(stats(&t, full), (7.0, firing + 1, 3.15));
    assert_eq!(hp(&t, plain), (45.0, 45.0));
    assert_eq!(stats(&t, plain), plain_stats, "no Augmentation, no change");
}

/// Improved Metabolism Level 1 lowers the MaxHP of every unit with Improved Metabolism, from −1 Constitution to −2, and
/// HP above the new MaxHP becomes it: an Improved Metabolism Recruit at full HP goes from 35/35 to 25/25, one hurt to
/// 30 or below but above 25 to 25/25, one at 20 or below keeps its HP, of 25; a Recruit with Both from 55/55 (+1
/// Constitution) to 45/45 (+0), its MaxSpeed 1.35 higher (+3 Metabolism for +1); an Improved Metabolism Militant,
/// armed,
/// from 35/35 to 25/25 and 1.35 su a tick faster, its weapon unchanged. An Enhanced Constitution Recruit, of the other
/// line, doesn't change.
#[test]
fn improved_metabolism_level_1_lowers_max_hp_and_caps_hp_of_its_units_with_both_too() {
    let (mut t, _) = staffed(6);
    let metabolism = (RECRUIT, RecruitKind::Metabolism);
    let kinds = [
        metabolism,
        metabolism,
        metabolism,
        (RECRUIT, RecruitKind::Both),
        (MILITANT, RecruitKind::Metabolism),
        (RECRUIT, RecruitKind::Constitution),
    ];
    let units = spawn_augmented(&mut t, &kinds);
    let middle = hurt(&mut t, units[1], 30.0);
    assert!(middle > 25.0, "{middle}");
    let low = hurt(&mut t, units[2], 20.0);
    let before: Vec<(f32, f32)> = units.iter().map(|&unit| hp(&t, unit)).collect();
    assert_eq!(
        before,
        [
            (35.0, 35.0),
            (middle, 35.0),
            (low, 35.0),
            (55.0, 55.0),
            (35.0, 35.0),
            (65.0, 65.0)
        ]
    );
    let speeds = |t: &TestSim| units.iter().map(|&unit| stats(t, unit).2).collect::<Vec<f32>>();
    let (speed, militant) = (speeds(&t), stats(&t, units[4]));
    complete(&mut t, IM1);
    let after: Vec<(f32, f32)> = units.iter().map(|&unit| hp(&t, unit)).collect();
    assert_eq!(
        after,
        [
            (25.0, 25.0),
            (25.0, 25.0),
            (low, 25.0),
            (45.0, 45.0),
            (25.0, 25.0),
            (65.0, 65.0)
        ]
    );
    let faster: Vec<f32> = speeds(&t).iter().zip(&speed).map(|(now, then)| now - then).collect();
    let expected = [1.35, 1.35, 1.35, 1.35, 1.35, 0.0];
    let near = faster.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-4);
    assert!(near, "{faster:?}: two increments, 30% of the base 4.5");
    let (damage, firing, _) = stats(&t, units[4]);
    assert_eq!((damage, firing), (militant.0, militant.1), "the Militant's weapon");
}

/// Every unit that has that Augmentation: held ones too. The Temple's six staff, Enhanced Constitution Recruits at
/// 65/65, are 85/85 once their own research is done, and an Enhanced Constitution Recruit hurt and then sent into an
/// Armory (3) of player 1's comes out of it later with its HP 20 up and its damage kept.
#[test]
fn held_units_take_the_new_amounts_too() {
    let armory = id(3);
    let scenario = base().spawn(ARMORY, Some(P1), tile(20, 14)); // 3
    let (mut t, staff) = staffed_with(scenario, &[RecruitKind::Constitution; 6]);
    for &unit in &staff {
        assert_eq!(hp(&t, unit), (65.0, 65.0));
    }
    let [held] = spawn_augmented(&mut t, &[(RECRUIT, RecruitKind::Constitution)])[..] else {
        unreachable!()
    };
    let left = hurt(&mut t, held, 45.0);
    let now = t.sim().tick() + 1;
    t.at(now, P1, enter(&[held], armory));
    run_checked(&mut t, now);
    fill(&mut t, armory, 1);
    assert_eq!(hp(&t, held), (left, 65.0), "inside the Armory");
    complete(&mut t, EC1);
    for &unit in &staff {
        assert!(t.sim().held_unit(unit).is_some(), "still inside");
        assert_eq!(hp(&t, unit), (85.0, 85.0), "#{}", unit.0);
    }
    assert_eq!(hp(&t, held), (left + 20.0, 85.0), "held in the Armory");
    let now = t.sim().tick() + 1;
    t.at(now, P1, eject_all(&[armory]));
    while t.sim().object(held).is_none() {
        assert!(t.sim().tick() < now + 200, "it comes out");
        step_checked(&mut t);
    }
    assert_eq!(hp(&t, held), (left + 20.0, 85.0), "out, as it was");
}

/// Along with units augmented later: after Enhanced Constitution Level 1, an Altar's Enhanced Constitution order (25
/// Space Crystals, 48 frames) on a Plain Recruit at full HP gives it +4 Constitution: it comes out at 85/85.
#[test]
fn a_unit_augmented_after_level_1_gets_its_amounts() {
    let altar = id(3);
    let scenario = base().spawn(ALTAR, Some(P1), tile(20, 4)); // 3
    let (mut t, _) = staffed_with(scenario, &[RecruitKind::Plain; 6]);
    complete(&mut t, EC1);
    let [recruit] = spawn_augmented(&mut t, &[(RECRUIT, RecruitKind::Plain)])[..] else {
        unreachable!()
    };
    let now = t.sim().tick() + 1;
    t.at(now, P1, enter(&[recruit], altar));
    run_checked(&mut t, now);
    fill(&mut t, altar, 1);
    let order = ProductionCommand::Augment {
        kind: RECRUIT,
        from: RecruitKind::Plain,
        order: AugmentOrder::EnhancedConstitution,
    };
    let start = t.sim().tick() + 1;
    t.at(start, P1, production(&[altar], order));
    while t.sim().object(recruit).is_none() {
        assert!(t.sim().tick() < start + 400, "augmented and out");
        step_checked(&mut t);
    }
    assert_eq!(
        t.sim().object(recruit).map(|o| o.augmentation),
        Some(Augmentation::of(RecruitKind::Constitution))
    );
    assert_eq!(hp(&t, recruit), (85.0, 85.0));
}

/// The same tick: the research level in effect at that moment includes research finishing that frame (with fixed
/// amounts either order gives the same). An Altar's Enhanced Constitution order on a hurt Plain Recruit (h/45) and
/// Enhanced Constitution Level 1 finish in the same tick, 320 ticks after the research is queued: the order, 96 ticks
/// long, is queued 224 ticks after it. The Recruit comes out with +4 Constitution, at 85 MaxHP, its HP 40 up.
#[test]
fn an_augmentation_finishing_in_the_tick_level_1_completes_gets_level_1() {
    let altar = id(3);
    let scenario = base().spawn(ALTAR, Some(P1), tile(20, 4)); // 3
    let (mut t, _) = staffed_with(scenario, &[RecruitKind::Plain; 6]);
    let [recruit] = spawn_augmented(&mut t, &[(RECRUIT, RecruitKind::Plain)])[..] else {
        unreachable!()
    };
    let left = hurt(&mut t, recruit, 30.0);
    let now = t.sim().tick() + 1;
    t.at(now, P1, enter(&[recruit], altar));
    run_checked(&mut t, now);
    fill(&mut t, altar, 1);
    let order = ProductionCommand::Augment {
        kind: RECRUIT,
        from: RecruitKind::Plain,
        order: AugmentOrder::EnhancedConstitution,
    };
    let start = t.sim().tick() + 1;
    t.at(start, P1, research(&[T1], EC1));
    t.at(start + 224, P1, production(&[altar], order));
    run_checked(&mut t, start + 318);
    assert!(
        t.sim().object(recruit).is_none() && completed(&t).is_empty(),
        "neither yet"
    );
    step_checked(&mut t);
    assert_eq!(completed(&t), [(start + 319, T1, EC1)]);
    let out = (t.events().iter()).any(|(tick, e)| {
        *tick == start + 319
            && *e
                == SimEvent::UnitProduced {
                    producer: altar,
                    unit: recruit,
                }
    });
    assert!(out, "out in the same tick");
    assert_eq!(hp(&t, recruit), (left + 40.0, 85.0), "+4 Constitution, its damage kept");
}

/// Speed and weapon are read live through the accessors, so a level completing mid-move breaks nothing: an Enhanced
/// Constitution Militant and an Improved Metabolism Militant walk east along the south of the map while Enhanced
/// Constitution Level 1 and then Improved Metabolism Level 1 complete; `TestSim`'s invariants, I3 (a unit moves at most
/// its speed a tick) among them, hold every tick, and each walks at its new speed from the tick after: the first
/// 0.675 su
/// a tick slower (3.825 to 3.15), the second 1.35 faster (5.85 to 7.2). A Militant walks in strides
/// (`systems/units.md > StrideMovement`), its cycle played at its speed over its def's 4.5 su a tick: a tick's move is
/// the stride's step from where the tick finds it in its cycle ([`stride_step`]), at the speed before in the tick a
/// research completes and at the new one in the tick after.
#[test]
fn walking_units_take_their_new_speed_from_the_next_tick() {
    let (mut t, _) = staffed(6);
    let now = t.sim().tick() + 1;
    let first = next_id(&t);
    t.spawn_unit_at(now, MILITANT, P1, Vec2::new(60.0, 1250.0));
    t.spawn_unit_at(now, MILITANT, P1, Vec2::new(60.0, 1320.0));
    let (constitution, metabolism) = (id(first), id(first + 1));
    set_augmentation(&mut t, now + 1, constitution, RecruitKind::Constitution);
    set_augmentation(&mut t, now + 1, metabolism, RecruitKind::Metabolism);
    run_checked(&mut t, now + 1);
    let walk = |unit: ObjectId, x: f32, y: f32, queue: bool| Command::Order {
        units: vec![unit],
        kind: OrderKind::Move(Target::Point(Vec2::new(x, y))),
        queue,
    };
    let start = t.sim().tick() + 1;
    t.at(start, P1, walk(constitution, 1850.0, 1250.0, false));
    // At 5.85 su a tick the Improved Metabolism Militant is across the map in 306 ticks, and its research completes in
    // the 640th: it sets off in the 400th, so that the research completes on its way.
    t.at(start + 400, P1, walk(metabolism, 1850.0, 1320.0, false));
    t.at(start + 1, P1, research(&[T1], EC1));
    t.at(start + 1, P1, research(&[T1], IM1));
    let speed = |t: &TestSim, unit| t.sim().object(unit).unwrap().max_speed(t.sim().research());
    assert_eq!((speed(&t, constitution), speed(&t, metabolism)), (3.825, 5.85));
    let (mut moved, mut phases) = (Vec::new(), Vec::new());
    while completed(&t).len() < 2 || moved.len() < 4 {
        assert!(t.sim().tick() < start + 800, "both done");
        let pos = |t: &TestSim, unit| t.sim().object(unit).unwrap().pos;
        let before = [pos(&t, constitution), pos(&t, metabolism)];
        let phase = [t.mover(constitution.0).stride, t.mover(metabolism.0).stride];
        let done = completed(&t).len();
        step_checked(&mut t);
        if completed(&t).len() > done || moved.len() % 2 == 1 {
            let after = [pos(&t, constitution), pos(&t, metabolism)];
            moved.push([before[0].distance(after[0]), before[1].distance(after[1])]);
            phases.push(phase);
        }
    }
    assert_eq!((speed(&t, constitution), speed(&t, metabolism)), (3.15, 7.2));
    let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
    let step = |tick: usize, unit: usize, speed: f32| stride_step(phases[tick][unit], speed / 4.5);
    // The tick Enhanced Constitution Level 1 completes, the moves are those of the speeds before; the tick after, the
    // Enhanced Constitution Militant's is its new speed, and the old one would have moved it otherwise.
    assert!(
        near(moved[0][0], step(0, 0, 3.825)) && near(moved[1][0], step(1, 0, 3.15)),
        "{moved:?}"
    );
    assert!(!near(step(1, 0, 3.15), step(1, 0, 3.825)), "{phases:?}");
    assert!(
        near(moved[2][1], step(2, 1, 5.85)) && near(moved[3][1], step(3, 1, 7.2)),
        "{moved:?}"
    );
    assert!(!near(step(3, 1, 7.2), step(3, 1, 5.85)), "{phases:?}");
}

/// A Militant's step from `phase` of its stride cycle played `factor` times its own pace: the default stride, 72 su a
/// cycle of 16 ticks in four parts covering 40%, 10%, 40% and 10% of it (`systems/units.md > StrideMovement >
/// Placeholder`), its distances from the cycle's start rounded to 1/64 su.
fn stride_step(phase: f32, factor: f32) -> f32 {
    const SHARES: [f32; 4] = [0.4, 0.1, 0.4, 0.1];
    let reached = |p: f32| {
        let at = p * 4.0;
        let part = (at.floor() as usize).min(3);
        let covered: f32 = SHARES[..part].iter().sum::<f32>() + SHARES[part] * (at - part as f32);
        (72.0 * covered * 64.0).round() / 64.0
    };
    let end = phase + factor / 16.0;
    let cycles = end.floor();
    cycles * reached(1.0) + reached(end - cycles) - reached(phase)
}

/// The debug grant (`DebugCommand::CompleteResearch`) gives a technology as a completed research does, without a queue,
/// a price or a time: an Enhanced Constitution Recruit at 65 MaxHP goes to 85 in the tick it applies, its HP 20 up,
/// and the bank is untouched. No `SimEvent::ResearchCompleted` tells it (no structure completed it); a second grant is
/// refused (`Reject::Researched`), as is one for a player not in the game.
#[test]
fn the_debug_grant_gives_a_technology_at_once_and_its_units_follow() {
    let (mut t, _) = staffed(6);
    let units = spawn_augmented(&mut t, &[(RECRUIT, RecruitKind::Constitution)]);
    assert_eq!(hp(&t, units[0]), (65.0, 65.0));
    let banked = bank(&t, P1);
    let now = t.sim().tick() + 1;
    t.grant_at(now, P1, EC1);
    run_checked(&mut t, now);
    assert_eq!(techs(&t, P1), [EC1]);
    assert_eq!(hp(&t, units[0]), (85.0, 85.0), "at once");
    assert_eq!(bank(&t, P1), banked, "no price");
    assert_eq!(completed(&t), [], "no structure completed it");
    let grant = |player, tech| Command::Debug(DebugCommand::CompleteResearch { player, tech });
    assert_eq!(validate(&t, grant(P1, EC1)), Err(Reject::Researched(EC1)));
    assert_eq!(
        validate(&t, grant(PlayerId(9), EC1)),
        Err(Reject::UnknownPlayer(PlayerId(9)))
    );
    assert_eq!(validate(&t, grant(P2, EC1)), Ok(()), "another player's own techs");
}
