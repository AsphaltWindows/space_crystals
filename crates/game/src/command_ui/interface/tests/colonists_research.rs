//! The Colonists' six research buildings' panels (`core/tech_and_research.md > Research buttons` and `> Shared
//! Rules`, each building's `> Research` in `factions/colonists/structures/`): the keys each one shows, how a line's
//! key follows its research, the queue and X Cancel Upgrade.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Command, DebugCommand, Faction, PlayerId, ProductionCommand, SpawnAt, Tech, TilePos};

use super::*;
use crate::command_ui::feedback::{QUEUE_FULL_TEXT, requires_tech_text, unavailable_text};

const CORE: ObjectKind = ObjectKind::FusionCore;
const P1: PlayerId = PlayerId(1);
const SG1: Tech = Tech::ShieldGeneratorsL1;
const SG2: Tech = Tech::ShieldGeneratorsL2;
const SG3: Tech = Tech::ShieldGeneratorsL3;
const EW1: Tech = Tech::EnergyWeaponsL1;
const PD: Tech = Tech::PlasmaDrills;
const PC: Tech = Tech::PowerCells;
const SS: Tech = Tech::StasisShield;
const X: CommandSlot = CommandSlot::CANCEL_PRODUCTION;

/// What the button in `slot` shows: its command and its look.
fn key(panel: &Panel, slot: CommandSlot) -> Option<(PanelButton, ButtonLook)> {
    panel.get(slot).map(|s| (s.button, s.look))
}

fn why_text(panel: &Panel, slot: CommandSlot) -> Option<&'static str> {
    panel.get(slot).and_then(|s| s.why).map(unavailable_text)
}

fn research(tech: Tech) -> PanelButton {
    PanelButton::Command(PanelCommand::Research(tech))
}

/// Each of the six buildings, selected alone, in DefaultState with nothing queued: its research keys in the order
/// of its ObjectInterfaceState line (Q, W, E, R, then A), each issued at once as its Research, and X Cancel Upgrade;
/// nothing else, and none of another building's technology offered.
#[test]
fn each_research_building_shows_its_keys_and_nothing_else() {
    use ButtonLook::{Common, Disabled};
    use PanelCommand::CancelProduction;
    let layout: [(ObjectKind, &[Tech]); 6] = [
        (CORE, &[SG1, EW1, PD, PC, SS]),
        (
            ObjectKind::ExophysicsEngine,
            &[Tech::AntimatterGeneratorsL1, Tech::FieldCatalysts],
        ),
        (
            ObjectKind::StructuralAnalyzer,
            &[
                Tech::AdaptiveSuitsL1,
                Tech::AdaptivePlatingL1,
                Tech::AdaptiveSpaceframesL1,
                Tech::CompactStorage,
            ],
        ),
        (
            ObjectKind::NavigationSpire,
            &[Tech::ChargeAccelerators, Tech::HangarFabricators],
        ),
        (
            ObjectKind::RelayArray,
            &[Tech::LowLatencyControl, Tech::WidebandSensors],
        ),
        (
            ObjectKind::PsionicAmplifier,
            &[Tech::PsionicResonance, Tech::Preservation],
        ),
    ];
    let slots = [slot(0, 0), slot(0, 1), slot(0, 2), slot(0, 3), slot(1, 0)];
    let conditions = Conditions::default().refusing(CancelProduction, Reject::NothingQueued);
    for (kind, keys) in layout {
        let selected = Selection::new([(id(1), kind)]);
        let shown = panel(&selected, InterfaceState::DefaultState, &conditions);
        let mut expected: Vec<_> = keys
            .iter()
            .zip(slots)
            .map(|(&tech, at)| (at, (research(tech), Common)))
            .collect();
        expected.push((X, (PanelButton::Command(CancelProduction), Disabled)));
        assert_eq!(
            CommandSlot::all()
                .filter_map(|at| Some((at, key(&shown, at)?)))
                .collect::<Vec<_>>(),
            expected,
            "{kind:?}"
        );
        assert_eq!(shown.name(X).as_deref(), Some("Cancel Upgrade"), "{kind:?}");
        for (&tech, at) in keys.iter().zip(slots) {
            assert_eq!(
                press(&shown, at),
                SlotPress::Produce(PanelCommand::Research(tech), ProductionCommand::Research(tech)),
                "{kind:?} {tech:?}"
            );
        }
        for (other, others) in layout {
            if other == kind {
                continue;
            }
            for &tech in others {
                assert!(!offers(kind, PanelCommand::Research(tech)), "{kind:?} offers {tech:?}");
            }
        }
    }
}

/// Player 1, the Colonists, on a flat 40 × 30 map: the Fusion Core (1), with player 2's Storage (2) far off; the
/// bank set to `crystals`, tick 1 run.
fn core_game(crystals: u32) -> TestSim {
    let p2 = PlayerId(2);
    let tile = |x, y| SpawnAt::Tile(TilePos::new(x, y));
    let mut t = ScenarioBuilder::new(&vec![".".repeat(40); 30].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(p2, Faction::Cults)
        .spawn(CORE, Some(P1), tile(12, 2))
        .spawn(ObjectKind::Storage, Some(p2), tile(36, 26))
        .start();
    t.at(
        1,
        P1,
        Command::Debug(DebugCommand::SetResources {
            player: P1,
            crystals,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        }),
    );
    t.run_until(1);
    t
}

/// The Fusion Core (1) of [`core_game`], selected, and its panel read from `t`.
fn core_panel(t: &TestSim) -> Panel {
    let core = Selection::new([(id(1), CORE)]);
    panel(&core, InterfaceState::DefaultState, &Conditions::of(t.sim(), P1, &core))
}

fn core_command(command: ProductionCommand) -> Command {
    Command::Production {
        objects: vec![id(1)],
        command,
    }
}

fn crystals(t: &TestSim) -> u32 {
    t.sim().player(P1).expect("in the game").crystals
}

/// In a game: Q on the Fusion Core is Shield Generators Level 1; with Level 1 queued it is Level 2, greyed (pressing
/// nothing) for want of Level 1, and ready once Level 1 completes; with Level 3 queued the key is gone. A one-off
/// (Plasma Drills) is gone once queued (`core/tech_and_research.md > Research > Research buttons`).
#[test]
fn a_lines_key_follows_its_research() {
    let (q, e) = (slot(0, 0), slot(0, 2));
    let mut t = core_game(100_000);
    let shown = core_panel(&t);
    assert_eq!(key(&shown, q), Some((research(SG1), ButtonLook::Common)));
    assert_eq!(key(&shown, e), Some((research(PD), ButtonLook::Common)));

    t.at(2, P1, core_command(ProductionCommand::Research(SG1)));
    t.at(2, P1, core_command(ProductionCommand::Research(PD)));
    t.run_until(2);
    let shown = core_panel(&t);
    assert_eq!(key(&shown, q), Some((research(SG2), ButtonLook::Disabled)));
    assert_eq!(why_text(&shown, q), Some(requires_tech_text(SG1)));
    assert_eq!(press(&shown, q), SlotPress::Nothing, "greyed");
    assert_eq!(key(&shown, e), None, "a one-off under way is gone");

    let mut t = core_game(100_000);
    t.grant_at(2, P1, SG1);
    t.run_until(2);
    assert_eq!(key(&core_panel(&t), q), Some((research(SG2), ButtonLook::Common)));
    t.grant_at(3, P1, SG2);
    t.at(3, P1, core_command(ProductionCommand::Research(SG3)));
    t.run_until(3);
    assert_eq!(key(&core_panel(&t), q), None, "Level 3 queued");
}

/// Five research queued at the Fusion Core fill its queue, and each of its five keys is then under way or gated by its
/// line (the panel offers no sixth technology to queue, so the queue's refusal is read from plain data): the lines'
/// next levels are greyed `Requires ...`; with the queue full a key is greyed `Queue is full`, pressing nothing.
#[test]
fn the_queue_holds_five_and_refuses_a_sixth() {
    let (q, w) = (slot(0, 0), slot(0, 1));
    let mut t = core_game(100_000);
    for tech in [SG1, EW1, PD, PC, SS] {
        t.at(2, P1, core_command(ProductionCommand::Research(tech)));
    }
    t.run_until(2);
    let shown = core_panel(&t);
    for (at, tech) in [(q, SG1), (w, EW1)] {
        assert_eq!(shown.get(at).map(|s| s.look), Some(ButtonLook::Disabled));
        assert_eq!(press(&shown, at), SlotPress::Nothing);
        assert_eq!(why_text(&shown, at), Some(requires_tech_text(tech)));
    }
    let core = Selection::new([(id(1), CORE)]);
    let full = Conditions::default().refusing(PanelCommand::Research(SG1), Reject::QueueFull);
    let shown = panel(&core, InterfaceState::DefaultState, &full);
    assert_eq!(key(&shown, q), Some((research(SG1), ButtonLook::Disabled)));
    assert_eq!(why_text(&shown, q), Some(QUEUE_FULL_TEXT));
    assert_eq!(press(&shown, q), SlotPress::Nothing);
}

/// In a game: with Shield Generators Level 1 and Plasma Drills queued (paid, Plasma Drills' Essence as Space
/// Crystals: `sc_sim::defs::ColonistsRules::refined_as_crystals`), X is live, pressing Cancel Upgrade; each cancel
/// takes the last one off and gives its Space Crystals back in full, and the key shows that research again.
#[test]
fn x_takes_the_last_queued_research_off_with_its_full_refund() {
    use PanelCommand::CancelProduction;
    let charged = |tech| sc_sim::economy::price::tech_price(tech).crystals;
    let (q, e) = (slot(0, 0), slot(0, 2));
    let mut t = core_game(100_000);
    let bank = crystals(&t);
    t.at(2, P1, core_command(ProductionCommand::Research(SG1)));
    t.at(2, P1, core_command(ProductionCommand::Research(PD)));
    t.run_until(2);
    assert_eq!(crystals(&t), bank - charged(SG1) - charged(PD), "paid at queue");
    let shown = core_panel(&t);
    assert_eq!(
        press(&shown, X),
        SlotPress::Produce(CancelProduction, ProductionCommand::CancelProduction)
    );
    t.at(3, P1, core_command(ProductionCommand::CancelProduction));
    t.run_until(3);
    assert_eq!(crystals(&t), bank - charged(SG1), "the last one refunded in full");
    let shown = core_panel(&t);
    assert_eq!(key(&shown, e), Some((research(PD), ButtonLook::Common)));
    assert_eq!(key(&shown, q), Some((research(SG2), ButtonLook::Disabled)));
    t.at(4, P1, core_command(ProductionCommand::CancelProduction));
    t.run_until(4);
    assert_eq!(crystals(&t), bank, "refunded in full");
    assert_eq!(key(&core_panel(&t), q), Some((research(SG1), ButtonLook::Common)));
}
