//! The Transporter's panel (`factions/colonists/units/transporter.md > Placeholder stats`), read from a game: F,
//! Transport, starts the targeting while a Transporter has the energy for the cheapest target, and is greyed when it
//! has not.

use bevy::math::Vec2;
use sc_sim::defs::OnUnitEffect;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Ability, Command, Faction, PlayerId, Reject, SpawnAt};

use super::*;

const P1: PlayerId = PlayerId(1);
const F: PanelCommand = PanelCommand::CastOn(OnUnitEffect::Transport);

/// Player 1's Transporter (1), Drone (2) and Rifle Legionnaire (3, 2 Beacon Capacity) on a flat map; tick 1 has run.
fn field() -> TestSim {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(24); 24].join("\n"))
        .faction(P1, Faction::Colonists)
        .spawn(
            ObjectKind::Transporter,
            Some(P1),
            SpawnAt::Point(Vec2::new(300.0, 300.0)),
        )
        .spawn(ObjectKind::Drone, Some(P1), SpawnAt::Point(Vec2::new(900.0, 300.0)))
        .spawn(
            ObjectKind::RifleLegionnaire,
            Some(P1),
            SpawnAt::Point(Vec2::new(900.0, 600.0)),
        )
        .start();
    t.run_until(1);
    t
}

fn panel_of(t: &TestSim) -> Panel {
    let selection = Selection::new([(id(1), ObjectKind::Transporter)]);
    let conditions = Conditions::of(t.sim(), P1, &selection);
    panel(&selection, InterfaceState::DefaultState, &conditions)
}

/// With its 50 energy F is live and starts the targeting; spent, it is greyed for the energy.
#[test]
fn the_transporters_f_starts_the_targeting_and_is_greyed_without_the_energy() {
    let mut t = field();
    let f = slot(1, 3);
    let shown = panel_of(&t);
    let button = shown.get(f).unwrap();
    assert_eq!(
        (button.button, button.look, button.why),
        (PanelButton::Command(F), ButtonLook::Common, None)
    );
    assert_eq!(button.label(), "Trans");
    assert_eq!(press(&shown, f), SlotPress::AwaitTarget(F));

    // A Rifle Legionnaire costs the 50 it has.
    let cast = Ability::CastOn {
        spell: OnUnitEffect::Transport,
        target: id(3),
    };
    t.at(
        2,
        P1,
        Command::Ability {
            units: vec![id(1)],
            ability: cast,
        },
    );
    t.run_until(3);
    let shown = panel_of(&t);
    let button = shown.get(f).unwrap();
    assert_eq!(
        (button.look, button.why),
        (
            ButtonLook::Disabled,
            Some(WhyUnavailable::Refused(Reject::NotEnoughEnergy))
        )
    );
}
