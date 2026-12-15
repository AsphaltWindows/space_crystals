//! The Hand of Heaven's R Payload as plain data, read from a game (`factions/cults/units/hand_of_heaven.md > Payloads:
//! Smite and Blight`; its ObjectInterfaceState): its key, its label, and what the gate says greys it.

use bevy::math::Vec2;
use sc_sim::blight::Payload;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Command, Faction, PlayerId, SpawnAt, Tech};

use super::*;
use crate::blight_view::tests::found;
use crate::command_ui::feedback::{requires_tech_text, unavailable_text};

const HAND: ObjectKind = ObjectKind::HandOfHeaven;
const P1: PlayerId = PlayerId(1);
/// R, switching to Blight, and to Smite.
const TO_BLIGHT: PanelCommand = PanelCommand::Payload { blight: true };
const TO_SMITE: PanelCommand = PanelCommand::Payload { blight: false };

/// Where player 1's two Hands of Heaven stand, su.
const HANDS_AT: [Vec2; 2] = [Vec2::new(600.0, 600.0), Vec2::new(600.0, 800.0)];

/// Player 1's two Hands of Heaven on a flat map, and their ids; tick 1 has run.
fn field() -> (TestSim, [ObjectId; 2]) {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(24); 24].join("\n"))
        .faction(P1, Faction::Cults)
        .spawn(HAND, Some(P1), SpawnAt::Point(HANDS_AT[0]))
        .spawn(HAND, Some(P1), SpawnAt::Point(HANDS_AT[1]))
        .start();
    t.run_until(1);
    let hands = HANDS_AT.map(|at| found(t.sim(), HAND, at));
    (t, hands)
}

/// `selection`'s DefaultState panel in `t`.
fn panel_of(t: &TestSim, selection: &Selection) -> Panel {
    let conditions = Conditions::of(t.sim(), P1, selection);
    panel(selection, InterfaceState::DefaultState, &conditions)
}

/// R's button, look, label and name in `panel`.
fn r_of(panel: &Panel) -> (PanelButton, ButtonLook, &'static str, Option<String>) {
    let r = slot(0, 3);
    let shown = panel.get(r).expect("R shown");
    (shown.button, shown.look, shown.label(), panel.name(r))
}

/// R shows Smite, the payload every Hand of Heaven starts with, and a press switches to Blight: greyed `Requires
/// Blight Payload` until the research (`sc_sim::Reject::RequiresTech`), a press doing nothing; ready after it, an
/// ability that keeps the orders and that Shift changes nothing for, to every Hand of Heaven of the ActiveGroup.
#[test]
fn r_payload_is_greyed_before_the_research_and_ready_after() {
    use ButtonLook::{Common, Disabled};
    let (mut t, [one_id, two_id]) = field();
    let r = slot(0, 3);
    let two = Selection::new([(one_id, HAND), (two_id, HAND)]);
    assert_eq!(two.groups().len(), 1, "Groupable");
    let before = panel_of(&t, &two);
    let smite = Some("Smite Payload".into());
    assert_eq!(
        r_of(&before),
        (PanelButton::Command(TO_BLIGHT), Disabled, "Smite", smite.clone())
    );
    let why = before.get(r).and_then(|shown| shown.why).map(unavailable_text);
    assert_eq!(why, Some(requires_tech_text(Tech::BlightPayload)));
    assert_eq!(why, Some("Requires Blight Payload"));
    assert_eq!(press(&before, r), SlotPress::Nothing);
    t.grant_at(2, P1, Tech::BlightPayload);
    t.run_until(2);
    let after = panel_of(&t, &two);
    assert_eq!(r_of(&after), (PanelButton::Command(TO_BLIGHT), Common, "Smite", smite));
    assert_eq!(
        press(&after, r),
        SlotPress::UseAbility(TO_BLIGHT, Ability::Payload { blight: true })
    );
    assert_eq!(recipients(&two, TO_BLIGHT), [one_id, two_id]);
    assert!(!TO_BLIGHT.queues() && !TO_BLIGHT.needs_target() && !TO_BLIGHT.instance_only());
}

/// The label follows the payload: on Blight, R shows `Blight` and a press switches to Smite, never greyed. Two Hands
/// of Heaven on different payloads: a press switches both to the payload the ActiveGroup's first one wasn't using, and
/// the sim takes it for both (`sc_sim::Ability::Payload`).
#[test]
fn r_payload_shows_the_payload_and_flips_a_group_to_the_one_the_first_wasnt_using() {
    use ButtonLook::Common;
    let (mut t, [one_id, two_id]) = field();
    let r = slot(0, 3);
    t.grant_at(2, P1, Tech::BlightPayload);
    let to_blight = Command::Ability {
        units: vec![one_id],
        ability: Ability::Payload { blight: true },
    };
    t.at(3, P1, to_blight);
    t.run_until(3);
    let payload = |t: &TestSim, o| t.sim().object(o).map(|o| o.payload);
    assert_eq!(payload(&t, one_id), Some(Payload::Blight));
    let one = Selection::new([(one_id, HAND)]);
    assert_eq!(
        r_of(&panel_of(&t, &one)),
        (
            PanelButton::Command(TO_SMITE),
            Common,
            "Blight",
            Some("Blight Payload".into())
        )
    );
    let two = Selection::new([(one_id, HAND), (two_id, HAND)]);
    let first = two.active_group().and_then(|group| group.instances.first().copied());
    assert_eq!(first, Some(one_id), "the ActiveGroup's first, on Blight");
    let mixed = panel_of(&t, &two);
    assert_eq!(r_of(&mixed).0, PanelButton::Command(TO_SMITE));
    let SlotPress::UseAbility(command, ability) = press(&mixed, r) else {
        panic!("R is an ability");
    };
    assert_eq!(ability, Ability::Payload { blight: false });
    let units = recipients(&two, command);
    assert_eq!(units, [one_id, two_id]);
    t.at(4, P1, Command::Ability { units, ability });
    t.run_until(4);
    assert_eq!(
        [payload(&t, one_id), payload(&t, two_id)],
        [Some(Payload::Smite); 2],
        "both on Smite"
    );
    assert_eq!(r_of(&panel_of(&t, &two)).2, "Smite");
}
