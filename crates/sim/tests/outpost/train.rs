//! The Factory's E (`factions/gdo/structures/factory.md > Produces`): the Prospector.

use sc_sim::ProductionCommand;

use super::*;

const FACTORY: ObjectId = ObjectId(3);
const PROSPECTOR: ObjectKind = ObjectKind::Prospector;

/// Player 1's Factory (object 3) with Generators for its Power, and Advanced Mechanics if `mechanics`.
fn works(mechanics: bool, supplies: u32) -> TestSim {
    let mut builder = base()
        .spawn(ObjectKind::Factory, Some(P1), tile(16, 10))
        .spawn(ObjectKind::Generator, Some(P1), tile(2, 8))
        .spawn(ObjectKind::Generator, Some(P1), tile(5, 8))
        .spawn(ObjectKind::Generator, Some(P1), tile(8, 8));
    if mechanics {
        builder = builder.spawn(ObjectKind::AdvancedMechanics, Some(P1), tile(16, 16));
    }
    started(builder, supplies)
}

fn train() -> Command {
    Command::Production {
        objects: vec![FACTORY],
        command: ProductionCommand::Train(PROSPECTOR),
    }
}

fn bank(t: &TestSim) -> (u32, u32) {
    let player = t.sim().player(P1).expect("in the game");
    (player.crystals, player.supplies)
}

/// With Advanced Mechanics the Factory trains the Prospector for 200 Space Crystals and 8 Supplies, paid together at
/// queueing, and it comes out 800 frames after the command's tick, player 1's; its production takes 3 Unit Control
/// from its start.
#[test]
fn it_trains_the_prospector_with_advanced_mechanics() {
    let mut t = works(true, 8);
    assert_eq!(gate(&t, train()), Ok(()));
    t.at(2, P1, train());
    let control = t.sim().unit_control(P1);
    t.run_until(2);
    assert_eq!(bank(&t), (5000 - 200, 0));
    assert_eq!(t.sim().unit_control(P1), control + 3, "taken as production starts");
    t.run_until(2 + 799);
    let made: Vec<_> = (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            sc_sim::SimEvent::UnitProduced { producer, unit } if producer == FACTORY => Some((*tick, unit)),
            _ => None,
        })
        .collect();
    let [(tick, unit)] = made[..] else {
        panic!("one Prospector: {made:?}");
    };
    assert_eq!(tick, 2 + 799);
    let o = t.sim().object(unit).expect("out");
    assert_eq!((o.kind, o.owner), (PROSPECTOR, Some(P1)));
}

/// Without Advanced Mechanics E is refused (`Reject::Requires`), and nothing is paid; with it but too few Supplies it
/// is refused for them.
#[test]
fn it_is_refused_without_advanced_mechanics_or_supplies() {
    let t = works(false, 8);
    assert_eq!(gate(&t, train()), Err(Reject::Requires(ObjectKind::AdvancedMechanics)));
    assert_eq!(bank(&t), (5000, 8));
    let t = works(true, 7);
    assert_eq!(gate(&t, train()), Err(Reject::InsufficientSupplies));
}

/// Cancelled in production, the Prospector refunds its Space Crystals and its Supplies, and frees its Unit Control.
#[test]
fn cancelling_it_refunds_both() {
    let mut t = works(true, 8);
    let control = t.sim().unit_control(P1);
    t.at(2, P1, train());
    t.run_until(10);
    assert_eq!(bank(&t), (5000 - 200, 0));
    let cancel = Command::Production {
        objects: vec![FACTORY],
        command: ProductionCommand::CancelProduction,
    };
    t.at(11, P1, cancel);
    t.run_until(11);
    assert_eq!(bank(&t), (5000, 8), "both refunded");
    assert_eq!(t.sim().unit_control(P1), control);
}
