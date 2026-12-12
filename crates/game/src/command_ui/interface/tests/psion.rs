//! The Psion's panel (`factions/colonists/units/psion.md > Placeholder stats`), read from a game: the basic combat
//! unit's commands but W and D Attack Ground, and R, F and D, its Disable, Phase Anchor (Phase Shift while its anchor
//! flies) and Preserve, greyed in stasis and while cooling down. Its clicks are `tests/commands/psion_ui.rs`'s.

use bevy::math::Vec2;
use sc_sim::defs::{OnSelfEffect, OnUnitEffect};
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Ability, Command, Faction, PlayerId, Reject, SpawnAt};

use super::*;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const DISABLE: PanelCommand = PanelCommand::CastOn(OnUnitEffect::Disable);
const PRESERVE: PanelCommand = PanelCommand::CastSelf(OnSelfEffect::Stasis);

/// Player 1's Psion (1) and player 2's Assault Bike (2), 3 grid units apart, within the Disable's range, on a flat map;
/// tick 1 has run.
fn field() -> TestSim {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(32); 32].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Syndicate)
        .spawn(ObjectKind::Psion, Some(P1), SpawnAt::Point(Vec2::new(600.0, 600.0)))
        .spawn(
            ObjectKind::AssaultBike,
            Some(P2),
            SpawnAt::Point(Vec2::new(792.0, 600.0)),
        )
        .start();
    t.run_until(1);
    t
}

fn panel_of(t: &TestSim) -> Panel {
    let selection = Selection::new([(id(1), ObjectKind::Psion)]);
    let conditions = Conditions::of(t.sim(), P1, &selection);
    panel(&selection, InterfaceState::DefaultState, &conditions)
}

/// Player 1's Psion uses `ability` at `tick`, which then runs.
fn use_at(t: &mut TestSim, tick: u32, ability: Ability) {
    let units = vec![id(1)];
    t.at(tick, P1, Command::Ability { units, ability });
    t.run_until(tick + 1);
}

/// The slots of R, F and D.
fn rfd() -> [CommandSlot; 3] {
    [slot(0, 3), slot(1, 3), slot(1, 2)]
}

/// Why each of R, F and D is greyed.
fn greyed(t: &TestSim) -> [Option<WhyUnavailable>; 3] {
    let shown = panel_of(t);
    rfd().map(|at| shown.get(at).and_then(|s| s.why))
}

/// Q Move, E Hold Position, A Attack, S Patrol and X Stop, W Reverse greyed (a HeavyInfantry can't back up) and no D
/// Attack Ground (a melee attack), and R
/// Disable, F Phase Anchor and D Preserve, each live: R and F await their targets, D casts at once. Their labels fit.
#[test]
fn the_psions_panel_has_the_basic_combat_commands_and_its_three_abilities() {
    use PanelCommand::{Attack, HoldPosition, Move, Patrol, PhaseAnchor, Reverse, Stop};
    let t = field();
    let now = panel_of(&t);
    let commands: Vec<_> = shown(&now).into_iter().map(|(at, button, _)| (at, button)).collect();
    let c = PanelButton::Command;
    let [r, f, d] = rfd();
    assert_eq!(
        commands,
        [
            (slot(0, 0), c(Move)),
            (slot(0, 1), c(Reverse)),
            (slot(0, 2), c(HoldPosition)),
            (r, c(DISABLE)),
            (slot(1, 0), c(Attack)),
            (slot(1, 1), c(Patrol)),
            (d, c(PRESERVE)),
            (f, c(PhaseAnchor)),
            (slot(2, 1), c(Stop)),
        ]
    );
    let reverse = now.get(slot(0, 1)).and_then(|s| s.why);
    assert_eq!(reverse, Some(WhyUnavailable::NotForThisType));
    assert_eq!(greyed(&t), [None; 3]);
    let labels = rfd().map(|at| now.get(at).unwrap().label());
    assert_eq!(labels, ["Disab.", "Anchor", "Pres."]);
    assert_eq!(press(&now, r), SlotPress::AwaitTarget(DISABLE));
    assert_eq!(press(&now, f), SlotPress::AwaitTarget(PhaseAnchor));
    let preserve = Ability::CastSelf {
        spell: OnSelfEffect::Stasis,
    };
    assert_eq!(press(&now, d), SlotPress::UseAbility(PRESERVE, preserve));
    assert!(!DISABLE.queues() && !PhaseAnchor.queues() && !PRESERVE.queues());
    assert!(PanelCommand::CastOn(OnUnitEffect::Transport).queues());
}

/// While its anchor flies, F is Phase Shift, which teleports at once; once the anchor lands, F is Phase Anchor again,
/// greyed while it cools down.
#[test]
fn f_is_phase_shift_while_the_anchor_flies() {
    use PanelCommand::{PhaseAnchor, PhaseShift};
    let mut t = field();
    let f = slot(1, 3);
    use_at(
        &mut t,
        2,
        Ability::PhaseAnchor {
            at: Vec2::new(600.0, 1200.0),
        },
    );
    let shown = panel_of(&t);
    let button = shown.get(f).unwrap();
    assert_eq!((button.button, button.why), (PanelButton::Command(PhaseShift), None));
    assert_eq!(button.label(), "Shift");
    assert_eq!(press(&shown, f), SlotPress::UseAbility(PhaseShift, Ability::PhaseShift));
    t.run_until(40);
    let shown = panel_of(&t);
    let button = shown.get(f).unwrap();
    assert_eq!(button.button, PanelButton::Command(PhaseAnchor));
    assert_eq!(button.why, Some(WhyUnavailable::Refused(Reject::CoolingDown)));
}

/// In Preserve's stasis, R, F and D are greyed for it; once it ends, D is still greyed while it cools down, R and F
/// live.
#[test]
fn r_f_and_d_are_greyed_in_stasis_and_while_cooling_down() {
    let mut t = field();
    use_at(
        &mut t,
        2,
        Ability::CastSelf {
            spell: OnSelfEffect::Stasis,
        },
    );
    let stasis = Some(WhyUnavailable::Refused(Reject::InStasis));
    assert_eq!(greyed(&t), [stasis; 3]);
    t.run_until(60);
    let cooling = Some(WhyUnavailable::Refused(Reject::CoolingDown));
    assert_eq!(greyed(&t), [None, None, cooling]);
}

/// After the Disable on the Bike, R is greyed while it cools down.
#[test]
fn r_is_greyed_while_the_disable_cools_down() {
    let mut t = field();
    let disable = Ability::CastOn {
        spell: OnUnitEffect::Disable,
        target: id(2),
    };
    use_at(&mut t, 2, disable);
    assert!(t.sim().object(id(2)).is_some_and(sc_sim::disable::holds));
    let cooling = Some(WhyUnavailable::Refused(Reject::CoolingDown));
    assert_eq!(greyed(&t), [cooling, None, None]);
}
