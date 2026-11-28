//! Each surge is one attack of the normal cycle (`factions/syndicate/units/laser_battery.md > Attack: constant beam
//! with surges`; design change 0494's Verification): Aim 2 + Firing 2 + Cooldown 2 + Reload 10, 16 frames.

use sc_sim::AttackPhase;

use super::*;

/// The Battery's attack phase now.
fn phase(t: &TestSim) -> Option<AttackPhase> {
    object(t, UNIT).attack.as_ref().and_then(|a| a.phase)
}

/// Held on one target, a surge every 16 frames, each after an aim of its own; a new Battery starts full, and its
/// surges are full ones from the first.
#[test]
fn held_on_one_target_it_surges_every_16_frames_each_after_its_aim() {
    let mut t = against_a_factory(BATTERY);
    assert_eq!(charge(&t), 100.0, "a new Battery is full");
    give(&mut t, order(attack(TARGET), false));
    let mut aiming = Vec::new();
    while surges_on(&t, TARGET, ARMOR).len() < 6 {
        assert!(t.sim().tick() < 400, "{:?}", surges_on(&t, TARGET, ARMOR));
        t.step();
        if matches!(phase(&t), Some(AttackPhase::Aiming { .. })) {
            aiming.push(t.sim().tick());
        }
    }
    let surges = surges_on(&t, TARGET, ARMOR);
    assert!(
        surges.iter().all(|s| (s.1 - 18.566_355).abs() < 1e-4),
        "full surges: {surges:?}"
    );
    for pair in surges.windows(2) {
        assert_eq!(pair[1].0 - pair[0].0, 16, "a surge every 16 frames: {pair:?}");
        assert!(
            aiming.iter().any(|&tick| pair[0].0 < tick && tick < pair[1].0),
            "an aim between {pair:?}: {aiming:?}"
        );
    }
}

/// The target killed, with another enemy in the arc: the first surge at it comes one cycle after the last at the
/// dead one, 16 frames.
#[test]
fn after_a_kill_the_next_target_is_surged_16_frames_after_the_last() {
    let other = ObjectId(3);
    let mut t = field(BATTERY, |b| {
        let pk = |b: ScenarioBuilder, dy: f32| {
            b.spawn(
                ObjectKind::Peacekeeper,
                Some(P2),
                SpawnAt::Point(from_home(gu(5.0), dy)),
            )
        };
        pk(pk(b, 0.0), 48.0)
    });
    give(&mut t, order(attack(TARGET), false));
    give(&mut t, order(attack(other), true));
    let on_other = loop {
        let hits = surges_on(&t, other, 1.0);
        if !hits.is_empty() {
            break hits;
        }
        assert!(t.sim().tick() < 400, "no surge at the other");
        t.step();
    };
    assert!(t.sim().object(TARGET).is_none(), "the first is dead");
    let last = *surges_on(&t, TARGET, 1.0).last().unwrap();
    assert_eq!(on_other[0].0 - last.0, 16, "{last:?}, then {on_other:?}");
}

/// Aiming is interruptible, as every weapon's: a Stop during the aim fires no surge and spends no charge.
#[test]
fn a_stop_during_the_aim_fires_no_surge_and_spends_no_charge() {
    let mut t = against_a_factory(BATTERY);
    give(&mut t, order(attack(TARGET), false));
    while !matches!(phase(&t), Some(AttackPhase::Aiming { .. })) {
        assert!(t.sim().tick() < 60, "it aims");
        t.step();
    }
    give(&mut t, order(OrderKind::Stop, false));
    t.run(40);
    assert_eq!(surges_on(&t, TARGET, ARMOR), [], "no surge");
    assert_eq!(charge(&t), 100.0, "no charge spent");
}
