//! The Propulsion Labs' panel (`factions/gdo/structures/propulsion_labs.md > Research > Panel`): Q Reinforced
//! Airframes' next level, W and E its two one-offs, X Cancel Upgrade, as plain data; Q's line gone after its Level 3
//! and each one-off's key gone once researched, each `In progress` while under way; and read from a game, Level 2
//! greyed for want of a Supply Tower, and X taking a queued level off with its full refund.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Command, Faction, PlayerId, ProductionCommand, SpawnAt, Tech, TilePos};

use super::*;
use crate::command_ui::feedback::{requires_tech_text, unavailable_text};

const LABS: ObjectKind = ObjectKind::PropulsionLabs;
const P1: PlayerId = PlayerId(1);
const RA1: Tech = Tech::ReinforcedAirframesL1;
const RA2: Tech = Tech::ReinforcedAirframesL2;
const RA3: Tech = Tech::ReinforcedAirframesL3;
const AR: Tech = Tech::AutomatedRearming;
const ECB: Tech = Tech::ExpandedCargoBay;

/// What the button in `slot` shows: its command and its look.
fn key(panel: &Panel, slot: CommandSlot) -> Option<(PanelButton, ButtonLook)> {
    panel.get(slot).map(|s| (s.button, s.look))
}

fn why_text(panel: &Panel, slot: CommandSlot) -> Option<&'static str> {
    panel.get(slot).and_then(|s| s.why).map(unavailable_text)
}

/// The Labs' DefaultState with no research done: Q Reinforced Airframes Level 1, W Automated Rearming, E Expanded
/// Cargo Bay, each issued at once as its Research; X Cancel Upgrade. Nothing else, and no other technology offered.
#[test]
fn propulsion_labs_keys_research_its_line_and_its_one_offs() {
    use ButtonLook::{Common, Disabled};
    use PanelCommand::{CancelProduction, Research};
    let labs = Selection::new([(id(1), LABS)]);
    let conditions = Conditions::default().refusing(CancelProduction, Reject::NothingQueued);
    let shown = panel(&labs, InterfaceState::DefaultState, &conditions);
    let command = PanelButton::Command;
    assert_eq!(InterfaceTemplate::of(LABS), Some(InterfaceTemplate::Structure));
    assert_eq!(
        CommandSlot::all()
            .filter_map(|at| Some((at, key(&shown, at)?)))
            .collect::<Vec<_>>(),
        [
            (slot(0, 0), (command(Research(RA1)), Common)),
            (slot(0, 1), (command(Research(AR)), Common)),
            (slot(0, 2), (command(Research(ECB)), Common)),
            (CommandSlot::CANCEL_PRODUCTION, (command(CancelProduction), Disabled)),
        ]
    );
    let labels: Vec<&str> = shown.slots().filter_map(|(_, s)| Some(s?.label())).collect();
    assert_eq!(labels, ["RA L1", "AR", "ECB", "Cancel"]);
    let names: Vec<String> = shown.slots().filter_map(|(slot, _)| shown.name(slot)).collect();
    assert_eq!(
        names,
        [
            "Research Reinforced Airframes Level 1",
            "Research Automated Rearming",
            "Research Expanded Cargo Bay",
            "Cancel Upgrade",
        ]
    );
    for (at, tech) in [(slot(0, 0), RA1), (slot(0, 1), AR), (slot(0, 2), ECB)] {
        assert_eq!(
            press(&shown, at),
            SlotPress::Produce(Research(tech), ProductionCommand::Research(tech))
        );
    }
    let research = LABS.def().structure.as_ref().and_then(|s| s.research.as_ref());
    for &tech in research.expect("the Labs research").techs {
        assert!(offers(LABS, Research(tech)), "{tech:?}");
    }
    for tech in [Tech::VehiclePlatingL1, Tech::FieldArmorL1] {
        assert!(!offers(LABS, Research(tech)), "{tech:?}");
    }
}

/// Q shows the line's next level, and the level after it (greyed, pressing nothing) while that one is under way, and
/// nothing once Level 3 is completed or queued; W and E are each gone while under way and once researched
/// (`core/tech_and_research.md > Research > Research buttons`).
#[test]
fn the_labs_keys_follow_their_research() {
    use ButtonLook::{Common, Disabled};
    use PanelCommand::Research;
    let labs = Selection::new([(id(1), LABS)]);
    let (q, w, e) = (slot(0, 0), slot(0, 1), slot(0, 2));
    let keys = |conditions: &Conditions| {
        let shown = panel(&labs, InterfaceState::DefaultState, conditions);
        [q, w, e].map(|at| key(&shown, at))
    };
    let command = PanelButton::Command;
    let ar = Some((command(Research(AR)), Common));
    let ecb = Some((command(Research(ECB)), Common));
    let two = Conditions::default()
        .refusing(Research(RA1), Reject::Researched(RA1))
        .refusing(Research(RA2), Reject::Researched(RA2));
    assert_eq!(keys(&two), [Some((command(Research(RA3)), Common)), ar, ecb]);
    let one = Conditions::default()
        .refusing(Research(RA1), Reject::Researched(RA1))
        .refusing(Research(RA2), Reject::ResearchUnderWay(RA2))
        .refusing(Research(RA3), Reject::RequiresTech(RA2));
    assert_eq!(keys(&one), [Some((command(Research(RA3)), Disabled)), ar, ecb]);
    let shown = panel(&labs, InterfaceState::DefaultState, &one);
    assert_eq!(why_text(&shown, q), Some(requires_tech_text(RA2)));
    assert_eq!(press(&shown, q), SlotPress::Nothing);
    let last_queued = two.clone().refusing(Research(RA3), Reject::ResearchUnderWay(RA3));
    assert_eq!(keys(&last_queued), [None, ar, ecb]);
    let three = two.refusing(Research(RA3), Reject::Researched(RA3));
    assert_eq!(keys(&three), [None, ar, ecb]);

    let one_offs = Conditions::default()
        .refusing(Research(AR), Reject::ResearchUnderWay(AR))
        .refusing(Research(ECB), Reject::ResearchUnderWay(ECB));
    let ra = Some((command(Research(RA1)), Common));
    assert_eq!(keys(&one_offs), [ra, None, None]);
    let done = Conditions::default()
        .refusing(Research(AR), Reject::Researched(AR))
        .refusing(Research(ECB), Reject::Researched(ECB));
    assert_eq!(keys(&done), [ra, None, None]);
}

/// Player 1, the GDO, on a flat 40 × 30 map: a Deployment Center (1), two Generators (2, 3) and the Labs (4), with
/// player 2's Storage (5) far off; tick 1 run.
fn labs_game() -> TestSim {
    let p2 = PlayerId(2);
    let tile = |x, y| SpawnAt::Tile(TilePos::new(x, y));
    let mut t = ScenarioBuilder::new(&vec![".".repeat(40); 30].join("\n"))
        .faction(P1, Faction::Gdo)
        .faction(p2, Faction::Cults)
        .spawn(ObjectKind::DeploymentCenter, Some(P1), tile(2, 2))
        .spawn(ObjectKind::Generator, Some(P1), tile(8, 2))
        .spawn(ObjectKind::Generator, Some(P1), tile(8, 5))
        .spawn(LABS, Some(P1), tile(12, 2))
        .spawn(ObjectKind::Storage, Some(p2), tile(36, 26))
        .start();
    t.run_until(1);
    t
}

/// The Labs (4) of [`labs_game`], selected, and its panel read from `t`.
fn labs_panel(t: &TestSim) -> Panel {
    let labs = Selection::new([(id(4), LABS)]);
    panel(&labs, InterfaceState::DefaultState, &Conditions::of(t.sim(), P1, &labs))
}

/// In a game, with Level 1 granted and no Supply Tower: Q is Level 2, greyed `Requires a Supply Tower`
/// (`> Level requirements`), pressing nothing.
#[test]
fn level_2_is_greyed_until_a_supply_tower_stands() {
    let mut t = labs_game();
    t.grant_at(2, P1, RA1);
    t.run_until(2);
    let shown = labs_panel(&t);
    let q = slot(0, 0);
    assert_eq!(
        key(&shown, q),
        Some((PanelButton::Command(PanelCommand::Research(RA2)), ButtonLook::Disabled))
    );
    assert_eq!(why_text(&shown, q), Some("Requires a Supply Tower"));
    assert_eq!(press(&shown, q), SlotPress::Nothing, "greyed");
}

/// In a game: Level 1 queued (paid), Q shows Level 2 greyed and X is live, pressing Cancel Upgrade; the cancel gives
/// its Space Crystals back in full and Q offers Level 1 again.
#[test]
fn x_takes_the_queued_level_off_with_its_full_refund() {
    use PanelCommand::{CancelProduction, Research};
    let mut t = labs_game();
    let crystals = |t: &TestSim| t.sim().player(P1).expect("in the game").crystals;
    let bank = crystals(&t);
    let labs = |command| Command::Production {
        objects: vec![id(4)],
        command,
    };
    t.at(2, P1, labs(ProductionCommand::Research(RA1)));
    t.run_until(2);
    assert_eq!(crystals(&t), bank - RA1.def().cost, "paid at queue");
    let shown = labs_panel(&t);
    let (q, x) = (slot(0, 0), CommandSlot::CANCEL_PRODUCTION);
    assert_eq!(
        key(&shown, q),
        Some((PanelButton::Command(Research(RA2)), ButtonLook::Disabled))
    );
    assert_eq!(
        press(&shown, x),
        SlotPress::Produce(CancelProduction, ProductionCommand::CancelProduction)
    );
    t.at(3, P1, labs(ProductionCommand::CancelProduction));
    t.run_until(3);
    assert_eq!(crystals(&t), bank, "refunded in full");
    let shown = labs_panel(&t);
    assert_eq!(
        key(&shown, q),
        Some((PanelButton::Command(Research(RA1)), ButtonLook::Common))
    );
}
