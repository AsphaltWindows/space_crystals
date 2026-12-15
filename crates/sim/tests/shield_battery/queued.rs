//! Overcharge and Stasis Shield Shift-queued (`systems/mechanics/energy_and_effects.md > Queueing`;
//! `factions/colonists/units/shield_battery.md`): the order `OrderKind::CastOn` behind a Move, cast at its turn if the
//! Battery has the energy then and its target is still one it may take within reach, paying then, else dropped with
//! nothing paid; and a queued cast through save and load.

use sc_sim::{OrderKind, SimEvent, Target};

use super::*;

/// The Move's end: 9 grid units east of the Battery and 3 north, within the Overcharge's range of the far Legionnaire.
fn a() -> Vec2 {
    Vec2::new(400.0 + 9.0 * GU, 448.0 - 3.0 * GU)
}

/// The Battery's Move to [`a`] in tick 3, then `spell` on `target` Shift-queued in tick 4, taken by the gate.
fn move_then(t: &mut TestSim, spell: OnUnitEffect, target: ObjectId) {
    t.order_at(3, P1, &[BATTERY], OrderKind::Move(Target::Point(a())), false);
    t.run_until(3);
    let queued = Command::Order {
        units: vec![BATTERY],
        kind: OrderKind::CastOn { spell, target },
        queue: true,
    };
    assert_eq!(validate(t, queued.clone()), Ok(()), "queued");
    t.at(4, P1, queued);
    t.run_until(4);
}

/// The orders `spell` on `target` dropped so far, with their `SimEvent::OrderDropped`.
fn dropped(t: &TestSim, spell: OnUnitEffect, target: ObjectId) -> usize {
    let order = OrderKind::CastOn { spell, target };
    (t.events().iter())
        .filter(|(_, e)| *e == SimEvent::OrderDropped { unit: BATTERY, order })
        .count()
}

/// Move to A, then an Overcharge on the Legionnaire near A Shift-queued: the Battery drives to A, then casts, paying
/// its 50 then.
#[test]
fn a_queued_overcharge_drives_to_its_move_end_then_casts() {
    let mut t = game().start();
    t.without_auto_targeting();
    move_then(&mut t, OnUnitEffect::Overcharge, FAR);
    let mut closest = f32::MAX;
    while max_shields(&t, FAR) < 60.0 {
        assert!(t.sim().tick() < 3 + TICKS_PER_SECOND * 20, "cast");
        closest = closest.min(t.sim().object(BATTERY).unwrap().pos.distance(a()));
        t.step();
    }
    assert!(closest < GU, "drove to A first: {closest}");
    assert!(energy_of(&t, BATTERY) < 10.0, "50 spent: {}", energy_of(&t, BATTERY));
}

/// A queued Overcharge whose target is gone at its turn is dropped, nothing paid.
#[test]
fn a_queued_overcharge_whose_target_died_is_dropped() {
    let mut t = game().start();
    t.without_auto_targeting();
    move_then(&mut t, OnUnitEffect::Overcharge, FAR);
    t.debug_at(5, DebugCommand::Remove { id: FAR });
    t.run(TICKS_PER_SECOND * 20);
    assert_eq!(dropped(&t, OnUnitEffect::Overcharge, FAR), 1);
    assert!(
        energy_of(&t, BATTERY) > 50.0,
        "nothing paid: {}",
        energy_of(&t, BATTERY)
    );
}

/// A queued Stasis Shield on the enemy Disciple, which is sent out of sight before its turn, is dropped: nothing held,
/// nothing paid.
#[test]
fn a_queued_stasis_shield_whose_target_went_out_of_reach_is_dropped() {
    let mut t = game().start();
    t.grant_at(1, P1, sc_sim::Tech::StasisShield);
    t.without_auto_targeting();
    move_then(&mut t, OnUnitEffect::Stasis, ENEMY);
    let away = Vec2::new(2400.0, 1200.0);
    t.debug_at(5, DebugCommand::SetPosition { id: ENEMY, pos: away });
    t.run(TICKS_PER_SECOND * 20);
    assert_eq!(dropped(&t, OnUnitEffect::Stasis, ENEMY), 1);
    assert!(!stasis::holds(t.sim().object(ENEMY).unwrap()), "nothing held");
    assert!(
        energy_of(&t, BATTERY) > 50.0,
        "nothing paid: {}",
        energy_of(&t, BATTERY)
    );
}

/// The Battery's energy spent on an Overcharge at once, then a Move and an Overcharge queued: short at its turn, it is
/// dropped, nothing cast and nothing paid.
#[test]
fn a_queued_overcharge_short_of_energy_at_its_turn_is_dropped() {
    let mut t = game().start();
    t.without_auto_targeting();
    t.at(1, P1, cast(OnUnitEffect::Overcharge, NEAR));
    t.run_until(2);
    let left = energy_of(&t, BATTERY);
    assert!(left < 1.0, "spent: {left}");
    move_then(&mut t, OnUnitEffect::Overcharge, FAR);
    let mut gained = 0.0;
    while dropped(&t, OnUnitEffect::Overcharge, FAR) == 0 {
        assert!(t.sim().tick() < 3 + TICKS_PER_SECOND * 20, "dropped");
        t.step();
        gained = 0.75 * (t.sim().tick() - 2) as f32 / TICKS_PER_SECOND as f32;
    }
    assert_eq!(max_shields(&t, FAR), 10.0, "not cast");
    let now = energy_of(&t, BATTERY);
    assert!((now - (left + gained)).abs() < 0.1, "nothing paid: {now}");
}

/// A save with the Move and a queued Overcharge loads as the same game, which goes on alike.
#[test]
fn a_queued_overcharge_goes_on_alike_after_a_save() {
    let mut t = game().start();
    t.without_auto_targeting();
    move_then(&mut t, OnUnitEffect::Overcharge, FAR);
    let mut loaded: sc_sim::Sim = serde_json::from_str(&serde_json::to_string(t.sim()).unwrap()).unwrap();
    assert_eq!(loaded.state_hash(), t.sim().state_hash());
    for _ in 0..TICKS_PER_SECOND * 15 {
        t.step();
        loaded.step(t.replay().inputs.last().unwrap());
        assert_eq!(loaded.state_hash(), t.sim().state_hash(), "tick {}", t.sim().tick());
    }
    assert_eq!(max_shields(&t, FAR), 60.0, "cast");
}
