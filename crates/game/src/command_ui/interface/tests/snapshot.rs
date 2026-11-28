//! Every kind's panel, pinned in a text file beside this one (`panels.snapshot.txt`): a lone complete object of the
//! kind, player 1's (a kind without a faction unowned), in a bare game, its DefaultState grid slot by slot (the
//! command, its label and name, its look and why it is greyed, and what a press gives), then the grid of each menu
//! that one of its commands opens, one level deep. `SC_BLESS=1` rewrites the file, as for the goldens.

use std::fmt::Write as _;

use bevy::math::Vec2;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Faction, PlayerId, Scenario, Sim, SpawnAt, TilePos};

use super::*;
use crate::command_ui::resolution::{MapTarget, UnitCapabilities, object_right_click};

const P1: PlayerId = PlayerId(1);
const KEYS: [&str; 12] = ["Q", "W", "E", "R", "A", "S", "D", "F", "Z", "X", "C", "V"];
const BLESS: &str = "re-bless if the change is intended: SC_BLESS=1 cargo test --workspace --lib -- snapshot::";

/// The interface state that `command` opens, if it opens a menu.
fn menu(command: PanelCommand) -> Option<InterfaceState> {
    match command {
        PanelCommand::BuildMenu(menu) => Some(InterfaceState::BuildMenu(menu)),
        PanelCommand::EjectMenu => Some(InterfaceState::EjectMenu),
        PanelCommand::ExpandMenu => Some(InterfaceState::ExpandMenu),
        PanelCommand::KindMenu(kind) => Some(InterfaceState::KindMenu(kind)),
        PanelCommand::AugmentMenu(unit) => Some(InterfaceState::AugmentMenu(unit)),
        _ => None,
    }
}

/// Writes `shown`'s grid, one line per filled slot, and returns the menus its commands open.
fn grid(out: &mut String, shown: &Panel) -> Vec<InterfaceState> {
    let mut menus = Vec::new();
    for (index, (slot, filled)) in shown.slots().enumerate() {
        let Some(filled) = filled else { continue };
        let button = match filled.button {
            PanelButton::Command(command) => {
                menus.extend(menu(command));
                format!("{command:?}")
            }
            PanelButton::Back => "Back".into(),
        };
        let name = shown.name(slot).unwrap_or_default();
        let why = filled.why.map(|why| format!(" why={why:?}")).unwrap_or_default();
        let count = filled.count.map(|count| format!(" count={count}")).unwrap_or_default();
        let _ = writeln!(
            out,
            "  {} {button} [{}] \"{name}\" {:?}{why}{count} -> {:?}",
            KEYS[index],
            filled.label(),
            filled.look,
            press(shown, slot)
        );
    }
    menus
}

/// A bare game of a lone `kind`, player 1's (unowned without a faction), at a point or a tile, whichever it takes;
/// an Extraction Plate on the Space Crystals patch it goes onto. Or the problems of the last try.
fn lone(kind: ObjectKind) -> Result<Scenario, String> {
    let faction = kind.def().faction;
    let tile = SpawnAt::Tile(TilePos::new(8, 8));
    let mut problems = String::new();
    for at in [SpawnAt::Point(Vec2::new(500.0, 500.0)), tile] {
        let mut builder =
            ScenarioBuilder::new(&vec![".".repeat(32); 32].join("\n")).faction(P1, faction.unwrap_or(Faction::Gdo));
        if kind == ObjectKind::ExtractionPlate {
            builder = builder.spawn(ObjectKind::CrystalPatch, None, tile);
        }
        let scenario = builder.spawn(kind, faction.map(|_| P1), at).build();
        match Sim::try_new(&scenario) {
            Ok(_) => return Ok(scenario),
            Err(found) => problems = found.iter().map(ToString::to_string).collect::<Vec<_>>().join("; "),
        }
    }
    Err(problems)
}

fn snapshot() -> String {
    let mut out = String::new();
    for &kind in ObjectKind::ALL {
        let _ = writeln!(out, "== {kind:?}");
        let scenario = match lone(kind) {
            Ok(scenario) => scenario,
            Err(problems) => {
                let _ = writeln!(out, "  (not alone in a bare game: {problems})\n");
                continue;
            }
        };
        let mut t = TestSim::new(scenario);
        t.run_until(1);
        let Some(object) = t.sim().objects().find(|object| object.kind == kind) else {
            let _ = writeln!(out, "  (not in the game)\n");
            continue;
        };
        let selection = Selection::new([(object.id, kind)]);
        let conditions = Conditions::of(t.sim(), P1, &selection);
        let _ = writeln!(out, "DefaultState");
        let menus = grid(&mut out, &panel(&selection, InterfaceState::DefaultState, &conditions));
        let _ = writeln!(out, "  offers {:?}", commands(kind));
        let modes = Modes::of(t.sim(), &selection);
        let ground = MapTarget::ground(Vec2::new(100.0, 100.0));
        let right_click = object_right_click(UnitCapabilities::of(object.id, kind, &modes), &ground);
        let _ = writeln!(out, "  right-click {right_click:?}");
        for state in menus {
            let _ = writeln!(out, "{state:?}");
            grid(&mut out, &panel(&selection, state, &conditions));
        }
        out.push('\n');
    }
    out
}

/// Compares every kind's panel with the blessed file, or rewrites the file when `SC_BLESS=1`.
#[test]
fn every_kinds_panel_matches_the_snapshot() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/command_ui/interface/tests/panels.snapshot.txt");
    let now = snapshot();
    if std::env::var("SC_BLESS").is_ok_and(|v| v == "1") {
        std::fs::write(&path, &now).unwrap();
        return;
    }
    let blessed = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}; {BLESS}", path.display()));
    if let Some((line, (was, is))) = blessed.lines().zip(now.lines()).enumerate().find(|(_, (a, b))| a != b) {
        panic!(
            "the panels differ at line {}:\n  blessed: {was}\n  now:     {is}\n{BLESS}",
            line + 1
        );
    }
    assert_eq!(
        blessed.lines().count(),
        now.lines().count(),
        "the panels' length differs; {BLESS}"
    );
}
