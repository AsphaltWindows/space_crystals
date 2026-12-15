//! The Psion's panel (`factions/colonists/units/psion.md > Placeholder stats`), read from a game: the basic combat
//! unit's commands but W and D Attack Ground, and R, F and D, its Disable, Phase Anchor (Phase Shift while its anchor
//! flies) and Preservation, greyed in stasis and while cooling down. Its clicks are `tests/commands/psion_ui.rs`'s.

use bevy::math::Vec2;
use sc_sim::defs::{OnSelfEffect, OnUnitEffect, SpellKey};
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Ability, Command, Faction, PlayerId, Reject, SpawnAt, TICKS_PER_SECOND, Tech};

use super::*;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const DISABLE: PanelCommand = PanelCommand::CastOn(OnUnitEffect::Disable);
const PRESERVATION: PanelCommand = PanelCommand::CastSelf(OnSelfEffect::Stasis);

/// Player 1's Psion (1) and player 2's Assault Bike (2), 3 grid units apart, within the Disable's range, on a flat map;
/// tick 1 has run, with the Preservation researched.
fn field() -> TestSim {
    let mut t = unresearched();
    t.grant_at(2, P1, Tech::Preservation);
    t.run_until(2);
    t
}

/// [`field`] without the research.
fn unresearched() -> TestSim {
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

/// Player 1's Psion uses `ability` in the next tick, which runs.
fn use_at(t: &mut TestSim, ability: Ability) {
    let tick = t.sim().tick() + 1;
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
/// Attack Ground (a melee attack), and R Disable, F Phase Anchor and D Preservation, each live: R and F await their
/// targets, D casts at once. Their labels fit.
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
            (d, c(PRESERVATION)),
            (f, c(PhaseAnchor)),
            (slot(2, 1), c(Stop)),
        ]
    );
    let reverse = now.get(slot(0, 1)).and_then(|s| s.why);
    assert_eq!(reverse, Some(WhyUnavailable::NotForThisType));
    assert_eq!(
        greyed(&t),
        [None, None, Some(WhyUnavailable::Refused(Reject::NotEnoughEnergy))],
        "D costs 75 of the 50 a new Psion has"
    );
    let labels = rfd().map(|at| now.get(at).unwrap().label());
    assert_eq!(labels, ["Disab.", "Anchor", "Pres."]);
    assert_eq!(press(&now, r), SlotPress::AwaitTarget(DISABLE));
    assert_eq!(press(&now, f), SlotPress::AwaitTarget(PhaseAnchor));
    let preservation = Ability::CastSelf {
        spell: OnSelfEffect::Stasis,
    };
    let mut charged = field();
    charged.run_until(charged.sim().tick() + 40 * TICKS_PER_SECOND);
    let now = panel_of(&charged);
    assert_eq!(press(&now, d), SlotPress::UseAbility(PRESERVATION, preservation));
    assert!(DISABLE.queues(), "its def's");
    assert!(PhaseAnchor.queues() && PRESERVATION.queues() && PanelCommand::PhaseShift.queues());
    assert!(PanelCommand::CastOn(OnUnitEffect::Transport).queues());
}

/// While its anchor flies, F is Phase Shift, which teleports at once, with no cooldown shown; once the anchor lands, F
/// is Phase Anchor again, greyed while it cools down, showing the time left.
#[test]
fn f_is_phase_shift_while_the_anchor_flies() {
    use PanelCommand::{PhaseAnchor, PhaseShift};
    let mut t = field();
    let f = slot(1, 3);
    use_at(
        &mut t,
        Ability::PhaseAnchor {
            at: Vec2::new(600.0, 1200.0),
        },
    );
    let shown = panel_of(&t);
    let button = shown.get(f).unwrap();
    assert_eq!((button.button, button.why), (PanelButton::Command(PhaseShift), None));
    assert_eq!(button.cooldown, None);
    assert_eq!(button.label(), "Shift");
    assert_eq!(press(&shown, f), SlotPress::UseAbility(PhaseShift, Ability::PhaseShift));
    t.run_until(40);
    let shown = panel_of(&t);
    let button = shown.get(f).unwrap();
    assert_eq!(button.button, PanelButton::Command(PhaseAnchor));
    assert_eq!(button.why, Some(WhyUnavailable::CoolingDown(SpellKey::Anchor)));
    let left = sc_sim::ability_cooldown::left(t.sim().object(id(1)).unwrap(), SpellKey::Anchor);
    let spells = ObjectKind::Psion.def().unit.as_ref().unwrap().spells;
    let total = (spells.iter())
        .find(|spell| spell.key() == Some(SpellKey::Anchor))
        .unwrap()
        .cooldown();
    assert_eq!(
        button.cooldown,
        Some(Cooldown {
            left: left.unwrap(),
            total
        })
    );
}

/// In Preservation's stasis, R, F and D are greyed for it; once it ends, R and D are greyed for the energy it left
/// (5 of the 80 it had), F live; with no cooldown shown on any.
#[test]
fn r_f_and_d_are_greyed_in_stasis_and_for_the_energy_after_it() {
    let mut t = field();
    t.run_until(t.sim().tick() + 40 * TICKS_PER_SECOND);
    use_at(
        &mut t,
        Ability::CastSelf {
            spell: OnSelfEffect::Stasis,
        },
    );
    let stasis = Some(WhyUnavailable::Refused(Reject::InStasis));
    assert_eq!(greyed(&t), [stasis; 3]);
    t.run_until(t.sim().tick() + 4 * TICKS_PER_SECOND);
    let short = Some(WhyUnavailable::Refused(Reject::NotEnoughEnergy));
    assert_eq!(greyed(&t), [short, None, short]);
    assert!(
        panel_of(&t)
            .slots()
            .all(|(_, shown)| shown.is_none_or(|s| s.cooldown.is_none()))
    );
}

/// Before its research, D is greyed `Requires Preservation`, R and F live.
#[test]
fn d_is_greyed_until_preservation_is_researched() {
    let t = unresearched();
    let gated = WhyUnavailable::Refused(Reject::RequiresTech(Tech::Preservation));
    assert_eq!(greyed(&t), [None, None, Some(gated)]);
    assert_eq!(
        crate::command_ui::feedback::unavailable_text(gated),
        "Requires Preservation"
    );
}

/// After the Disable on the Bike, R is greyed for the energy (all 50 spent), with no cooldown shown on any slot; it is
/// live again once 50 have regenerated.
#[test]
fn r_is_greyed_for_energy_after_the_disable_with_no_cooldown() {
    let mut t = field();
    let disable = Ability::CastOn {
        spell: OnUnitEffect::Disable,
        target: id(2),
    };
    use_at(&mut t, disable);
    assert!(t.sim().object(id(2)).is_some_and(sc_sim::disabled::holds));
    let short = Some(WhyUnavailable::Refused(Reject::NotEnoughEnergy));
    assert_eq!(greyed(&t)[0], short);
    let shown = panel_of(&t);
    assert!(shown.slots().all(|(_, s)| s.is_none_or(|s| s.cooldown.is_none())));
    let why = shown.get(rfd()[0]).and_then(|s| s.why).unwrap();
    assert!(!crate::command_ui::feedback::unavailable_text(why).contains("cooling"));
    t.run_until(t.sim().tick() + 68 * TICKS_PER_SECOND);
    assert_eq!(greyed(&t)[0], None);
}

/// Each cooldown names its spell, the Scan's keeps its text, and the gate's other refusals of the Psion's spells say
/// why in a line of their own.
#[test]
fn the_refusals_name_their_reasons() {
    use crate::command_ui::feedback::{reject_text, unavailable_text};
    let cooling = |spell| unavailable_text(WhyUnavailable::CoolingDown(spell));
    assert_eq!(
        cooling(SpellKey::OnUnit(OnUnitEffect::Disable)),
        "Disable is cooling down"
    );
    assert_eq!(cooling(SpellKey::Anchor), "Phase Anchor is cooling down");
    assert_eq!(
        cooling(SpellKey::OnSelf(OnSelfEffect::Stasis)),
        "Preservation is cooling down"
    );
    let anchor = SpellKey::Anchor;
    assert!(std::ptr::eq(cooling(anchor), cooling(anchor)), "made once");
    assert_eq!(
        unavailable_text(WhyUnavailable::Refused(Reject::CoolingDown)),
        "Cooling down"
    );
    let texts = [
        Reject::InStasis,
        Reject::Disabled,
        Reject::NoAnchor,
        Reject::AnchorInFlight,
        Reject::TargetDisabled,
    ]
    .map(reject_text);
    assert_eq!(
        texts,
        [
            "Cannot act in stasis",
            "Cannot act while disabled",
            "No anchor in flight",
            "Anchor already in flight",
            "Target is already disabled",
        ]
    );
}
