//! Mode switches are not queueable (`systems/mechanics/energy_and_effects.md > Queueing`,
//! `systems/mechanics/modes.md > Toggle`): Shift on one uses it at once and leaves the queue as it was. A
//! `Command::Ability` carries no Shift, so Shift + R and R send the same command.

use sc_sim::riot_shield;

use super::*;

/// The current order of unit `n` and its queue.
fn orders_of(t: &TestSim, n: u32) -> (Option<OrderKind>, Vec<OrderKind>) {
    let orders = object(t.sim(), n).orders.as_ref().unwrap();
    let current = orders.current.as_ref().map(|active| active.order.kind);
    (current, orders.queue.iter().map(|order| order.kind).collect())
}

/// Unit 1's Move to `first`, then a Shift-queued Move to `last`, both given in tick 2, run to tick 9.
fn walking(t: &mut TestSim, first: Vec2, last: Vec2) {
    t.order_at(2, P1, &[id(1)], OrderKind::Move(Target::Point(first)), false)
        .order_at(2, P1, &[id(1)], OrderKind::Move(Target::Point(last)), true)
        .run_until(9);
}

#[test]
fn a_legionnaires_shift_convert_converts_at_once_and_keeps_its_queued_moves() {
    let (first, last) = (Vec2::new(500.0, 100.0), Vec2::new(900.0, 200.0));
    let mut t = builder().spawn(SABRE, Some(P1), point(100.0, 100.0)).start();
    walking(&mut t, first, last);
    let orders = orders_of(&t, 1);
    assert_eq!(
        orders,
        (
            Some(OrderKind::Move(Target::Point(first))),
            vec![OrderKind::Move(Target::Point(last))]
        )
    );
    t.at(10, P1, convert(&[1])).run_until(10);
    assert!(object(t.sim(), 1).conversion().is_some(), "converting at once");
    assert_eq!(orders_of(&t, 1), orders, "the queue untouched");
    t.run_until(10 + CONVERT_TICKS);
    assert_eq!(toggle::form(object(t.sim(), 1)), RIFLE);
    assert_eq!(orders_of(&t, 1), orders, "the queue untouched once converted");
}

#[test]
fn a_peacekeepers_shift_riot_shield_raises_at_once_and_keeps_its_queued_moves() {
    let (first, last) = (Vec2::new(500.0, 100.0), Vec2::new(900.0, 200.0));
    let mut t = ScenarioBuilder::new(&flat(16, 6))
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Gdo)
        .spawn(PK, Some(P1), point(100.0, 100.0))
        .start();
    walking(&mut t, first, last);
    let orders = orders_of(&t, 1);
    let down = riot_shield::mode(object(t.sim(), 1));
    // `factions/gdo/units/peacekeeper.md > Riot Shield`: its Tech gate.
    t.grant_at(10, P1, sc_sim::Tech::ShieldTraining)
        .ability_at(10, P1, &[id(1)], Ability::RiotShield { raise: true })
        .run_until(10);
    assert_ne!(riot_shield::mode(object(t.sim(), 1)), down, "raising at once");
    assert_eq!(orders_of(&t, 1), orders, "the queue untouched");
}
