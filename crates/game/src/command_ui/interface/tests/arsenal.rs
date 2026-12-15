//! The Arsenal's panel (`factions/gdo/structures/arsenal.md > Panel`): its research keys as plain data, each following
//! its line's next level as the gate has it, and read from a game, Level 2 greyed for want of a Supply Tower and priced
//! with its Supplies.

use sc_sim::construction::site::BuildPrice;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{BuildingOrientation, Command, DebugCommand, Faction, PlayerId, SimEvent, SpawnAt, Tech, TilePos};

use super::*;
use crate::command_ui::feedback::unavailable_text;
use crate::hud::command_panel::hotkey_label;
use crate::hud::info_panel::hint::hint;
use crate::input::Bindings;

const ARSENAL: ObjectKind = ObjectKind::Arsenal;
const P1: PlayerId = PlayerId(1);
const MW1: Tech = Tech::MissileWeaponsL1;
const MW2: Tech = Tech::MissileWeaponsL2;
const MW3: Tech = Tech::MissileWeaponsL3;
const BW1: Tech = Tech::BarrelWeaponsL1;
const FA1: Tech = Tech::FieldArmorL1;

/// What the button in `slot` shows: its command and its look.
fn key(panel: &Panel, slot: CommandSlot) -> Option<(PanelButton, ButtonLook)> {
    panel.get(slot).map(|shown| (shown.button, shown.look))
}

/// The Arsenal's DefaultState with no research done: Q, W and E each line's Level 1 (Missile Weapons, Barrel Weapons,
/// Field Armor), labelled with its line's initials and its level and named after the technology, each issued at once
/// as its Research; X Cancel Upgrade, the last research. Nothing else: no rally point. It offers every level of its
/// three lines and no other technology.
#[test]
fn the_arsenals_keys_research_its_three_lines() {
    use ButtonLook::{Common, Disabled};
    use PanelCommand::{CancelProduction, Research};
    let arsenal = Selection::new([(id(1), ARSENAL)]);
    let conditions = Conditions::default().refusing(CancelProduction, Reject::NothingQueued);
    let shown = panel(&arsenal, InterfaceState::DefaultState, &conditions);
    let command = PanelButton::Command;
    let x = CommandSlot::CANCEL_PRODUCTION;
    assert_eq!(InterfaceTemplate::of(ARSENAL), Some(InterfaceTemplate::Structure));
    assert_eq!(
        CommandSlot::all()
            .filter_map(|at| Some((at, key(&shown, at)?)))
            .collect::<Vec<_>>(),
        [
            (slot(0, 0), (command(Research(MW1)), Common)),
            (slot(0, 1), (command(Research(BW1)), Common)),
            (slot(0, 2), (command(Research(FA1)), Common)),
            (x, (command(CancelProduction), Disabled)),
        ]
    );
    let labels: Vec<&str> = shown.slots().filter_map(|(_, s)| Some(s?.label())).collect();
    assert_eq!(labels, ["MW L1", "BW L1", "FA L1", "Cancel"]);
    let names: Vec<String> = shown.slots().filter_map(|(slot, _)| shown.name(slot)).collect();
    assert_eq!(
        names,
        [
            "Research Missile Weapons Level 1",
            "Research Barrel Weapons Level 1",
            "Research Field Armor Level 1",
            "Cancel Upgrade",
        ]
    );
    assert_eq!(
        press(&shown, slot(0, 0)),
        SlotPress::Produce(Research(MW1), ProductionCommand::Research(MW1))
    );
    let research = ARSENAL.def().structure.as_ref().and_then(|s| s.research.as_ref());
    for &tech in research.expect("the Arsenal researches").techs {
        assert!(offers(ARSENAL, Research(tech)), "{tech:?}");
    }
    for tech in [Tech::EnhancedConstitutionL1, Tech::ImprovedMetabolismL1] {
        assert!(!offers(ARSENAL, Research(tech)), "{tech:?}");
    }
}

/// A key shows its line's next level as the gate has it (`core/tech_and_research.md > Research > Shared Rules`): Level
/// 2 once Level 1 is completed, Level 3 greyed (`Requires Missile Weapons Level 2`) while Level 2 is under way, Level 3
/// once Level 2 is completed, and nothing once Level 3 is completed or queued. The other lines' keys stay at their
/// Level 1.
#[test]
fn a_key_shows_its_lines_next_level_after_each_completion() {
    use ButtonLook::{Common, Disabled};
    use PanelCommand::Research;
    let arsenal = Selection::new([(id(1), ARSENAL)]);
    let keys = |conditions: &Conditions| {
        let shown = panel(&arsenal, InterfaceState::DefaultState, conditions);
        [slot(0, 0), slot(0, 1), slot(0, 2)].map(|at| key(&shown, at))
    };
    let command = PanelButton::Command;
    let others = [
        Some((command(Research(BW1)), Common)),
        Some((command(Research(FA1)), Common)),
    ];
    let one = Conditions::default().refusing(Research(MW1), Reject::Researched(MW1));
    assert_eq!(
        keys(&one),
        [Some((command(Research(MW2)), Common)), others[0], others[1]]
    );
    let shown = panel(&arsenal, InterfaceState::DefaultState, &one);
    assert_eq!(shown.get(slot(0, 0)).map(|s| s.label()), Some("MW L2"));
    assert_eq!(
        shown.name(slot(0, 0)).as_deref(),
        Some("Research Missile Weapons Level 2")
    );

    let under_way = (one.clone())
        .refusing(Research(MW2), Reject::ResearchUnderWay(MW2))
        .refusing(Research(MW3), Reject::RequiresTech(MW2));
    assert_eq!(keys(&under_way)[0], Some((command(Research(MW3)), Disabled)));

    let two = one.refusing(Research(MW2), Reject::Researched(MW2));
    assert_eq!(
        keys(&two),
        [Some((command(Research(MW3)), Common)), others[0], others[1]]
    );
    let shown = panel(&arsenal, InterfaceState::DefaultState, &two);
    assert_eq!(shown.get(slot(0, 0)).map(|s| s.label()), Some("MW L3"));
    let three = two.refusing(Research(MW3), Reject::Researched(MW3));
    assert_eq!(keys(&three), [None, others[0], others[1]]);
}

/// Player 1, the GDO, on a flat 40 × 30 map: its Deployment Center on tiles (2, 2) to (5, 5), two Generators from tile
/// (8, 2) southwards, which keep its Power up, and its Arsenal (4) on tiles (12, 2) to (14, 4); then player 2, the
/// Cults, with a Storage far off, which keeps them in the game. Player 1 has 1000 Space Crystals and 10 Supplies, set
/// in tick 1, which has run.
fn field() -> TestSim {
    let p2 = PlayerId(2);
    let tile = |x, y| SpawnAt::Tile(TilePos::new(x, y));
    let mut t = ScenarioBuilder::new(&vec![".".repeat(40); 30].join("\n"))
        .faction(P1, Faction::Gdo)
        .faction(p2, Faction::Cults)
        .spawn(ObjectKind::DeploymentCenter, Some(P1), tile(2, 2))
        .spawn(ObjectKind::Generator, Some(P1), tile(8, 2))
        .spawn(ObjectKind::Generator, Some(P1), tile(8, 5))
        .spawn(ARSENAL, Some(P1), tile(12, 2))
        .spawn(ObjectKind::Storage, Some(p2), tile(36, 26))
        .start();
    let resources = DebugCommand::SetResources {
        player: P1,
        crystals: 1000,
        supplies: 10,
        alloys: 0,
        essence: 0,
        flux: 0,
    };
    t.debug_at(1, resources);
    t.run_until(1);
    t
}

/// The Arsenal's DefaultState panel in `t`.
fn panel_of(t: &TestSim) -> Panel {
    let arsenal = Selection::new([(id(4), ARSENAL)]);
    let conditions = Conditions::of(t.sim(), P1, &arsenal);
    panel(&arsenal, InterfaceState::DefaultState, &conditions)
}

/// What the hint says of Q on `panel`.
fn q_hint(panel: &Panel) -> Option<String> {
    let hotkeys: Vec<String> = CommandSlot::all()
        .map(|s| hotkey_label(&Bindings::default(), s))
        .collect();
    hint(panel, &hotkeys, slot(0, 0))
}

/// In a game: Q's Level 1 costs 100 Space Crystals and no Supplies. Once it completes, Q is Level 2, priced 175 Space
/// Crystals and 4 Supplies (`factions/gdo/structures/arsenal.md > Costs`), greyed `Requires a Supply Tower` while
/// player 1 owns none (`> Level requirements`), saying so when pressed and pressing nothing; with a Supply Tower it is
/// common.
#[test]
fn level_2_is_priced_with_its_supplies_and_greyed_until_a_supply_tower_stands() {
    use PanelCommand::Research;
    let mut t = field();
    let shown = panel_of(&t);
    assert_eq!(
        q_hint(&shown).as_deref(),
        Some("Q: Research Missile Weapons Level 1 (100 Space Crystals)")
    );

    let order = Command::Production {
        objects: vec![id(4)],
        command: ProductionCommand::Research(MW1),
    };
    t.at(2, P1, order);
    let done =
        |t: &TestSim| (t.events().iter()).any(|(_, e)| matches!(*e, SimEvent::ResearchCompleted { tech: MW1, .. }));
    while !done(&t) {
        assert!(t.sim().tick() < 2000, "Missile Weapons Level 1 never completed");
        t.step();
    }
    let shown = panel_of(&t);
    let q = slot(0, 0);
    assert_eq!(
        key(&shown, q),
        Some((PanelButton::Command(Research(MW2)), ButtonLook::Disabled))
    );
    assert_eq!(
        shown.get(q).map(|s| s.price),
        Some(Some(BuildPrice::crystals_and_supplies(175, 4)))
    );
    assert_eq!(
        q_hint(&shown).as_deref(),
        Some("Q: Research Missile Weapons Level 2 (175 Space Crystals + 4 Supplies)")
    );
    assert_eq!(
        shown.get(q).and_then(|s| s.why).map(unavailable_text),
        Some("Requires a Supply Tower")
    );
    assert_eq!(press(&shown, q), SlotPress::Nothing, "greyed");

    let now = t.sim().tick() + 1;
    let tower = DebugCommand::Spawn {
        kind: ObjectKind::SupplyTower,
        owner: Some(P1),
        at: SpawnAt::Tile(TilePos::new(20, 10)),
        orientation: BuildingOrientation::default(),
    };
    t.debug_at(now, tower);
    t.run_until(now);
    let shown = panel_of(&t);
    assert_eq!(
        key(&shown, q),
        Some((PanelButton::Command(Research(MW2)), ButtonLook::Common))
    );
    assert_eq!(
        press(&shown, q),
        SlotPress::Produce(Research(MW2), ProductionCommand::Research(MW2))
    );
}
