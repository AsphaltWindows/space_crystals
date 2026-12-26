//! The Shield Battery's cost (`factions/colonists/units/shield_battery.md`, its cost;
//! `systems/mechanics/production.md > Common rules`), its Essence charged as Space Crystals
//! (`sc_sim::defs::ColonistsRules::refined_as_crystals`): queuing needs all 200 and takes them, all or none, and a
//! cancel or the portal's destruction gives them back.

use sc_sim::SimEvent;

use super::*;

/// With 199 Space Crystals the Heavy Portal refuses the Shield Battery (`Reject::InsufficientCrystals`), the 100
/// Essence in the bank notwithstanding: nothing is queued, and nothing is taken.
#[test]
fn with_199_crystals_it_is_refused_and_nothing_is_taken() {
    let train = || production(1, ProductionCommand::Train(ShieldBattery));
    let mut t = portal_with(true, true, 199);
    assert_eq!(validate(&t, train()), Err(Reject::InsufficientCrystals));
    t.at(t.sim().tick() + 1, P1, train());
    t.run(10);
    assert_eq!((crystals(&t), essence(&t)), (199, 100));
    let queued = |e: &SimEvent| matches!(e, SimEvent::ProductionQueued { .. });
    assert!(!t.events().iter().any(|(_, e)| queued(e)));
}

/// Cancelling a queued Shield Battery gives back the 200 Space Crystals it took.
#[test]
fn a_cancelled_shield_battery_gives_back_its_crystals() {
    let mut t = portal(true, true);
    let tick = t.sim().tick();
    t.at(tick + 1, P1, production(1, ProductionCommand::Train(ShieldBattery)));
    t.run_until(tick + 9);
    assert_eq!((crystals(&t), essence(&t)), (800, 100));
    t.at(tick + 10, P1, production(1, ProductionCommand::CancelProduction));
    t.run_until(tick + 20);
    assert_eq!((crystals(&t), essence(&t)), (1000, 100));
}

/// A Heavy Portal destroyed with a Shield Battery queued gives back the 200 Space Crystals it took, as if it were
/// cancelled. A debug removal stands for the destruction.
#[test]
fn a_destroyed_portal_gives_back_its_crystals() {
    let mut t = portal(true, true);
    let tick = t.sim().tick();
    t.at(tick + 1, P1, production(1, ProductionCommand::Train(ShieldBattery)));
    t.debug_at(tick + 10, DebugCommand::Remove { id: id(1) });
    t.run_until(tick + 9);
    assert_eq!((crystals(&t), essence(&t)), (800, 100));
    t.run_until(tick + 10);
    assert_eq!((crystals(&t), essence(&t)), (1000, 100));
}
