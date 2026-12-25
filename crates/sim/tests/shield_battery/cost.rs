//! The Shield Battery's Essence (`factions/colonists/units/shield_battery.md`, its cost;
//! `systems/mechanics/production.md > Common rules`): queuing needs it and takes it with the Space Crystals, all or
//! none, and a cancel or the portal's destruction gives both back.

use sc_sim::SimEvent;

use super::*;

/// With 99 Essence the Heavy Portal refuses the Shield Battery (`Reject::InsufficientEssence`): nothing is queued, and
/// neither the crystals nor the Essence are taken.
#[test]
fn with_99_essence_it_is_refused_and_nothing_is_taken() {
    let train = || production(1, ProductionCommand::Train(ShieldBattery));
    let mut t = portal_with(true, true, 99);
    assert_eq!(validate(&t, train()), Err(Reject::InsufficientEssence));
    t.at(t.sim().tick() + 1, P1, train());
    t.run(10);
    assert_eq!((crystals(&t), essence(&t)), (1000, 99));
    let queued = |e: &SimEvent| matches!(e, SimEvent::ProductionQueued { .. });
    assert!(!t.events().iter().any(|(_, e)| queued(e)));
}

/// Cancelling a queued Shield Battery gives back its Space Crystals and its Essence.
#[test]
fn a_cancelled_shield_battery_gives_back_both() {
    let mut t = portal(true, true);
    let tick = t.sim().tick();
    t.at(tick + 1, P1, production(1, ProductionCommand::Train(ShieldBattery)));
    t.run_until(tick + 9);
    assert_eq!((crystals(&t), essence(&t)), (900, 0));
    t.at(tick + 10, P1, production(1, ProductionCommand::CancelProduction));
    t.run_until(tick + 20);
    assert_eq!((crystals(&t), essence(&t)), (1000, 100));
}

/// A Heavy Portal destroyed with a Shield Battery queued gives back its Space Crystals and its Essence, as if it were
/// cancelled. A debug removal stands for the destruction.
#[test]
fn a_destroyed_portal_gives_back_both() {
    let mut t = portal(true, true);
    let tick = t.sim().tick();
    t.at(tick + 1, P1, production(1, ProductionCommand::Train(ShieldBattery)));
    t.debug_at(tick + 10, DebugCommand::Remove { id: id(1) });
    t.run_until(tick + 9);
    assert_eq!((crystals(&t), essence(&t)), (900, 0));
    t.run_until(tick + 10);
    assert_eq!((crystals(&t), essence(&t)), (1000, 100));
}
