//! The Psion's panel (`factions/colonists/units/psion.md > Placeholder stats`), read from a game: the basic combat
//! unit's commands but W and D Attack Ground, and R, F and D, its Disable, Phase Anchor (Phase Shift while its anchor
//! flies) and Preserve, greyed in stasis and while cooling down. Its clicks are `tests/commands/psion_ui.rs`'s.

use bevy::math::Vec2;
use sc_sim::defs::{OnSelfEffect, OnUnitEffect, SpellKey};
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
    assert!(DISABLE.queues(), "its def's");
    assert!(PhaseAnchor.queues() && PRESERVE.queues() && PanelCommand::PhaseShift.queues());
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
        2,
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
    let cooling = Some(WhyUnavailable::CoolingDown(SpellKey::OnSelf(OnSelfEffect::Stasis)));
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
    assert!(t.sim().object(id(2)).is_some_and(sc_sim::disabled::holds));
    let cooling = Some(WhyUnavailable::CoolingDown(SpellKey::OnUnit(OnUnitEffect::Disable)));
    assert_eq!(greyed(&t), [cooling, None, None]);
}

/// After the Disable, R's slot carries its cooldown's time left, of the Disable's Cooldown, one tick less each tick,
/// none once it ends, R live again; the others carry none. Its press says the Disable is cooling down.
#[test]
fn r_shows_the_disables_cooldown_counting_down() {
    let mut t = field();
    let disable = Ability::CastOn {
        spell: OnUnitEffect::Disable,
        target: id(2),
    };
    use_at(&mut t, 2, disable);
    let spells = ObjectKind::Psion.def().unit.as_ref().unwrap().spells;
    let key = SpellKey::OnUnit(OnUnitEffect::Disable);
    let total = spells.iter().find(|spell| spell.key() == Some(key)).unwrap().cooldown();
    let [r, f, d] = rfd();
    let cooldown = |t: &TestSim| panel_of(t).get(r).and_then(|s| s.cooldown);
    let first = cooldown(&t).expect("R cools down");
    assert_eq!(first.total, total);
    assert!(first.left > 0 && first.left <= total);
    let shown = panel_of(&t);
    assert_eq!([f, d].map(|at| shown.get(at).and_then(|s| s.cooldown)), [None, None]);
    let why = shown.get(r).and_then(|s| s.why).unwrap();
    assert_eq!(
        crate::command_ui::feedback::unavailable_text(why),
        "Disable is cooling down"
    );
    let start = t.sim().tick();
    t.run_until(start + 1);
    let next = cooldown(&t).unwrap();
    assert_eq!(next.left, first.left - 1);
    assert!(shown.same_but_progress(&panel_of(&t)));
    t.run_until(start + first.left);
    assert_eq!(cooldown(&t), None);
    assert_eq!(greyed(&t)[0], None);
}

/// While R cools down, no other slot of the Psion's carries a cooldown, nor any of the disabled Bike's panel.
#[test]
fn other_slots_carry_no_cooldown() {
    let mut t = field();
    let disable = Ability::CastOn {
        spell: OnUnitEffect::Disable,
        target: id(2),
    };
    use_at(&mut t, 2, disable);
    let r = rfd()[0];
    let cooling: Vec<_> = (panel_of(&t).slots())
        .filter(|(_, shown)| shown.is_some_and(|shown| shown.cooldown.is_some()))
        .map(|(at, _)| at)
        .collect();
    assert_eq!(cooling, [r]);
    let bike = Selection::new([(id(2), ObjectKind::AssaultBike)]);
    let conditions = Conditions::of(t.sim(), P2, &bike);
    let shown = panel(&bike, InterfaceState::DefaultState, &conditions);
    assert!(
        shown
            .slots()
            .all(|(_, shown)| shown.is_none_or(|shown| shown.cooldown.is_none()))
    );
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
        "Preserve is cooling down"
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
