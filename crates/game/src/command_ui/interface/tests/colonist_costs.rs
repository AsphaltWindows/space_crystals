//! A Colonists cost in several resources on its button (`factions/colonists/economy.md > Warp In > Constructs List`,
//! `factions/colonists/structures/README.md > Upgrade Layout`), as the built-in rules charge it: its Alloys, Essence
//! and Flux as as many Space Crystals (`sc_sim::defs::ColonistsRules::refined_as_crystals`). Greyed while the banks
//! lack what it charges, the reason the gate's, and its hint naming what it charges and every resource they lack.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{DebugCommand, Faction, PlayerId, SpawnAt, Tech, TilePos};

use super::*;
use crate::command_ui::interface::BuildMenu;
use crate::hud::command_panel::hotkey_label;
use crate::hud::info_panel::hint::hint;
use crate::input::Bindings;

const P1: PlayerId = PlayerId(1);

/// Player 1, the Colonists: a Beacon (1) and a Fusion Core (2), Shield Generators Level 1 researched, and its banks at
/// Space Crystals, Alloys, Essence and Flux `banks`; player 2's Storage (3) far off. Tick 2 has run.
fn game(banks: (u32, u32, u32, u32)) -> TestSim {
    let tile = |x, y| SpawnAt::Tile(TilePos::new(x, y));
    let mut t = ScenarioBuilder::new(&vec![".".repeat(40); 30].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(PlayerId(2), Faction::Cults)
        .spawn(ObjectKind::Beacon, Some(P1), tile(4, 4))
        .spawn(ObjectKind::FusionCore, Some(P1), tile(14, 4))
        .spawn(ObjectKind::Storage, Some(PlayerId(2)), tile(36, 26))
        .start();
    let (crystals, alloys, essence, flux) = banks;
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals,
            supplies: 0,
            alloys,
            essence,
            flux,
        },
    );
    let tech = Tech::ShieldGeneratorsL1;
    t.debug_at(1, DebugCommand::CompleteResearch { player: P1, tech });
    t.run_until(2);
    t
}

/// The hint and the slot of `slot` on `selection`'s panel in `state`, read from `t`.
fn shown(t: &TestSim, selection: &Selection, state: InterfaceState, slot: CommandSlot) -> (String, PanelSlot) {
    let hotkeys: Vec<String> = CommandSlot::all()
        .map(|s| hotkey_label(&Bindings::default(), s))
        .collect();
    let panel = panel(selection, state, &Conditions::of(t.sim(), P1, selection));
    let said = hint(&panel, &hotkeys, slot).expect("a button");
    (said, panel.get(slot).expect("a button"))
}

/// (h) The Psionic Amplifier's Warp In charges 225 Space Crystals (100 and its 50 Essence and 75 Flux): with 50 and
/// plenty of every refined resource, greyed for the Space Crystals, which its hint names with the price; with 225,
/// live and naming the price alone.
#[test]
fn a_warp_in_short_names_what_it_charges() {
    let beacon = Selection::new([(id(1), ObjectKind::Beacon)]);
    let advanced = InterfaceState::BuildMenu(BuildMenu::Advanced);
    let d = slot(1, 2);
    let (said, slot) = shown(&game((50, 1_000, 1_000, 1_000)), &beacon, advanced, d);
    assert_eq!(
        slot.button,
        PanelButton::Command(PanelCommand::WarpIn(ObjectKind::PsionicAmplifier))
    );
    assert_eq!(slot.look, ButtonLook::Disabled);
    assert_eq!(slot.why, Some(WhyUnavailable::Refused(Reject::InsufficientCrystals)));
    assert!(said.starts_with("D: "), "{said}");
    assert!(
        said.ends_with(" (225 Space Crystals; not enough Space Crystals)"),
        "{said}"
    );
    let (said, slot) = shown(&game((225, 0, 0, 0)), &beacon, advanced, d);
    assert_eq!((slot.look, slot.why), (ButtonLook::Common, None));
    assert!(said.ends_with(" (225 Space Crystals)"), "{said}");
}

/// (h) Shield Generators Level 2 at the Fusion Core charges 200 Space Crystals (100 and its 100 Essence): with 150,
/// greyed for the Space Crystals, which its hint names.
#[test]
fn a_research_short_names_what_it_charges() {
    let core = Selection::new([(id(2), ObjectKind::FusionCore)]);
    let q = slot(0, 0);
    let (said, slot) = shown(&game((150, 0, 1_000, 0)), &core, InterfaceState::DefaultState, q);
    assert_eq!(
        slot.button,
        PanelButton::Command(PanelCommand::Research(Tech::ShieldGeneratorsL2))
    );
    assert_eq!(slot.look, ButtonLook::Disabled);
    assert_eq!(slot.why, Some(WhyUnavailable::Refused(Reject::InsufficientCrystals)));
    assert!(
        said.ends_with(" (200 Space Crystals; not enough Space Crystals)"),
        "{said}"
    );
}
