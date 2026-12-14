//! Advanced Mechanics' panel (`factions/gdo/structures/advanced_mechanics.md > Panel`): its two lines' research keys
//! and its two one-offs' as plain data, each line's gone after its Level 3, and read from a game, Level 3 greyed for want of an Industrial Powerplant.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Faction, PlayerId, SpawnAt, Tech, TilePos};

use super::*;
use crate::command_ui::feedback::unavailable_text;

const MECHANICS: ObjectKind = ObjectKind::AdvancedMechanics;
const P1: PlayerId = PlayerId(1);
const VP1: Tech = Tech::VehiclePlatingL1;
const VP2: Tech = Tech::VehiclePlatingL2;
const VP3: Tech = Tech::VehiclePlatingL3;
const RS1: Tech = Tech::ReinforcedStructuresL1;
const RB: Tech = Tech::ReinforcedBarrels;
const AML: Tech = Tech::AdvancedMinelaying;

/// What the button in `slot` shows: its command and its look.
fn key(panel: &Panel, slot: CommandSlot) -> Option<(PanelButton, ButtonLook)> {
    panel.get(slot).map(|s| (s.button, s.look))
}

/// Advanced Mechanics' DefaultState with no research done: Q Vehicle Plating and W Reinforced Structures, each its
/// Level 1, labelled with its line's initials and its level and named after the technology, issued at once as its
/// Research; E Reinforced Barrels and R Advanced Minelaying, its one-offs; X Cancel Upgrade. Nothing else. It offers
/// every level of its two lines, its two one-offs and no other technology.
#[test]
fn advanced_mechanics_keys_research_its_two_lines_and_its_one_offs() {
    use ButtonLook::{Common, Disabled};
    use PanelCommand::{CancelProduction, Research};
    let mechanics = Selection::new([(id(1), MECHANICS)]);
    let conditions = Conditions::default().refusing(CancelProduction, Reject::NothingQueued);
    let shown = panel(&mechanics, InterfaceState::DefaultState, &conditions);
    let command = PanelButton::Command;
    assert_eq!(InterfaceTemplate::of(MECHANICS), Some(InterfaceTemplate::Structure));
    assert_eq!(
        CommandSlot::all()
            .filter_map(|at| Some((at, key(&shown, at)?)))
            .collect::<Vec<_>>(),
        [
            (slot(0, 0), (command(Research(VP1)), Common)),
            (slot(0, 1), (command(Research(RS1)), Common)),
            (slot(0, 2), (command(Research(RB)), Common)),
            (slot(0, 3), (command(Research(AML)), Common)),
            (CommandSlot::CANCEL_PRODUCTION, (command(CancelProduction), Disabled)),
        ]
    );
    let labels: Vec<&str> = shown.slots().filter_map(|(_, s)| Some(s?.label())).collect();
    assert_eq!(labels, ["VP L1", "RS L1", "RB", "AM", "Cancel"]);
    let names: Vec<String> = shown.slots().filter_map(|(slot, _)| shown.name(slot)).collect();
    assert_eq!(
        names,
        [
            "Research Vehicle Plating Level 1",
            "Research Reinforced Structures Level 1",
            "Research Reinforced Barrels",
            "Research Advanced Minelaying",
            "Cancel Upgrade",
        ]
    );
    assert_eq!(
        press(&shown, slot(0, 1)),
        SlotPress::Produce(Research(RS1), ProductionCommand::Research(RS1))
    );
    let research = MECHANICS.def().structure.as_ref().and_then(|s| s.research.as_ref());
    for &tech in research.expect("Advanced Mechanics researches").techs {
        assert!(offers(MECHANICS, Research(tech)), "{tech:?}");
    }
    for tech in [Tech::FieldArmorL1, Tech::ShieldTraining] {
        assert!(!offers(MECHANICS, Research(tech)), "{tech:?}");
    }
}

/// A key shows its line's next level, and nothing once Level 3 is completed; the other line's key stays at its Level 1.
#[test]
fn a_key_is_gone_after_its_lines_level_3() {
    use PanelCommand::Research;
    let mechanics = Selection::new([(id(1), MECHANICS)]);
    let keys = |conditions: &Conditions| {
        let shown = panel(&mechanics, InterfaceState::DefaultState, conditions);
        [slot(0, 0), slot(0, 1)].map(|at| key(&shown, at))
    };
    let rs = Some((PanelButton::Command(Research(RS1)), ButtonLook::Common));
    let two = Conditions::default()
        .refusing(Research(VP1), Reject::Researched(VP1))
        .refusing(Research(VP2), Reject::Researched(VP2));
    let vp3 = Some((PanelButton::Command(Research(VP3)), ButtonLook::Common));
    assert_eq!(keys(&two), [vp3, rs]);
    let three = two.refusing(Research(VP3), Reject::Researched(VP3));
    assert_eq!(keys(&three), [None, rs]);
}

/// In a game, with Vehicle Plating's Levels 1 and 2 granted and a Supply Tower standing: Q is Level 3, greyed
/// `Requires an Industrial Powerplant` while player 1 owns none (`> Level requirements`), pressing nothing.
#[test]
fn level_3_is_greyed_until_an_industrial_powerplant_stands() {
    let p2 = PlayerId(2);
    let tile = |x, y| SpawnAt::Tile(TilePos::new(x, y));
    let mut t: TestSim = ScenarioBuilder::new(&vec![".".repeat(40); 30].join("\n"))
        .faction(P1, Faction::Gdo)
        .faction(p2, Faction::Cults)
        .spawn(ObjectKind::DeploymentCenter, Some(P1), tile(2, 2))
        .spawn(ObjectKind::Generator, Some(P1), tile(8, 2))
        .spawn(ObjectKind::Generator, Some(P1), tile(8, 5))
        .spawn(MECHANICS, Some(P1), tile(12, 2))
        .spawn(ObjectKind::SupplyTower, Some(P1), tile(20, 10))
        .spawn(ObjectKind::Storage, Some(p2), tile(36, 26))
        .start();
    t.grant_at(1, P1, VP1).grant_at(1, P1, VP2);
    t.run_until(1);
    let mechanics = Selection::new([(id(4), MECHANICS)]);
    let conditions = Conditions::of(t.sim(), P1, &mechanics);
    let shown = panel(&mechanics, InterfaceState::DefaultState, &conditions);
    let q = slot(0, 0);
    assert_eq!(
        key(&shown, q),
        Some((PanelButton::Command(PanelCommand::Research(VP3)), ButtonLook::Disabled))
    );
    assert_eq!(
        shown.get(q).and_then(|s| s.why).map(unavailable_text),
        Some("Requires an Industrial Powerplant")
    );
    assert_eq!(press(&shown, q), SlotPress::Nothing, "greyed");
}
