//! The setup's screen as it is entered and left (`core/arena.md > Setup`, `> The fight`): the Arena's own toolbar and
//! panels in place of the map editor's, each side's faction, the side played and the combat AI's mode.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use sc_ai::CombatMode;
use sc_sim::{Faction, ObjectKind, PlayerId};
use space_crystals::editor::actions::EditorAction as A;
use space_crystals::editor::arena::fight::{ArenaFight, MODES};
use space_crystals::editor::tools::{ElevationMode, Tool};
use space_crystals::editor::ui::texts::{PanelText, StatusText, arena_help_text, help_text};
use space_crystals::editor::ui::{UiAction, UiState};

use super::{act, arena_setup, assert_left, at, editor_doc, place, sides, sim};

const SIDES: [PlayerId; 2] = [PlayerId(1), PlayerId(2)];

/// The Arena's screen's top-level nodes, by name.
const ARENA_UI: [&str; 6] = [
    "Arena toolbar",
    "Arena ground",
    "Arena sides",
    "Arena status line",
    "Arena help",
    "Arena leave dialog",
];

/// The map editor's screen's top-level nodes, by name.
const MAP_UI: [&str; 5] = [
    "Editor toolbar",
    "Editor palette",
    "Editor properties",
    "Editor status line",
    "Editor help",
];

fn names(app: &mut App) -> Vec<String> {
    let world = app.world_mut();
    world
        .query::<&Name>()
        .iter(world)
        .map(|n| n.as_str().to_owned())
        .collect()
}

/// The actions of every button shown.
fn buttons(app: &mut App) -> Vec<A> {
    let world = app.world_mut();
    world.query::<&UiAction>().iter(world).map(|b| b.0.clone()).collect()
}

/// The actions of the buttons of the node named `name`, in their order.
fn buttons_of(app: &mut App, name: &str) -> Vec<A> {
    let world = app.world_mut();
    let mut nodes = world.query::<(&Name, &Children)>();
    let (_, children) = nodes
        .iter(world)
        .find(|(n, _)| n.as_str() == name)
        .unwrap_or_else(|| panic!("no {name}"));
    children
        .iter()
        .filter_map(|c| world.get::<UiAction>(c))
        .map(|b| b.0.clone())
        .collect()
}

/// Whether `action`'s button is lit.
fn lit(app: &mut App, action: A) -> bool {
    app.world_mut()
        .run_system_once(move |ui: UiState| ui.is_lit(&action))
        .expect("the editor's UI state")
}

pub(super) fn panel_text(app: &mut App, which: PanelText) -> String {
    let world = app.world_mut();
    let mut texts = world.query::<(&PanelText, &Text)>();
    let found = texts.iter(world).find(|(p, _)| **p == which);
    found
        .map(|(_, t)| t.0.clone())
        .unwrap_or_else(|| panic!("no {which:?}"))
}

fn status_info(app: &mut App) -> String {
    let world = app.world_mut();
    let mut texts = world.query::<(&StatusText, &Text)>();
    let found = texts.iter(world).find(|(s, _)| **s == StatusText::Info);
    found.map(|(_, t)| t.0.clone()).expect("the status line's info")
}

fn texts(app: &mut App) -> Vec<String> {
    let world = app.world_mut();
    world.query::<&Text>().iter(world).map(|t| t.0.clone()).collect()
}

fn fight(app: &App) -> ArenaFight {
    *app.world().resource::<ArenaFight>()
}

/// Entered from the main menu, the screen shows the Arena's toolbar, panels, status line and help, and none of the
/// map editor's: the toolbar has the ground's tools, Place, Undo and Redo, then Start and Main Menu; the left panel
/// the ground's sections; the right panel each side's factions and the fight's choices. No button is of a map's own
/// actions but Place, which the next steps open to the setup.
#[test]
fn the_screen_shows_the_arenas_toolbar_and_panels_not_the_maps() {
    let mut app = arena_setup();
    let names = names(&mut app);
    for node in ARENA_UI {
        assert!(names.iter().any(|n| n == node), "the {node} is shown");
    }
    for node in MAP_UI {
        assert!(!names.iter().any(|n| n == node), "no {node}");
    }
    assert_eq!(
        buttons_of(&mut app, "Arena toolbar"),
        [
            A::SetTool(Tool::Select),
            A::SetTool(Tool::Paint),
            A::SetTool(Tool::Elevation),
            A::SetTool(Tool::Fill),
            A::SetTool(Tool::Place),
            A::Save,
            A::Undo,
            A::Redo,
            A::StartFight,
            A::Leave,
        ]
    );
    let buttons = buttons(&mut app);
    let presets = buttons.iter().filter(|a| matches!(a, A::SetPreset(_))).count();
    assert!(presets > 0, "the Terrain section lists the presets");
    for mode in ElevationMode::ALL {
        assert!(
            buttons.contains(&A::SetElevationMode(mode)),
            "the Height section's {mode:?}"
        );
    }
    for side in SIDES {
        for &faction in Faction::ALL {
            let action = A::SetSideFaction(side, faction);
            assert!(buttons.contains(&action), "{action:?}");
        }
        assert!(buttons.contains(&A::SetPlayedSide(side)), "side {} to play", side.0);
        assert_eq!(panel_text(&mut app, PanelText::Side(side)), "0 placed, 0 researched");
    }
    for mode in MODES {
        assert!(buttons.contains(&A::SetCombatMode(mode)), "the AI's {mode:?}");
    }
    let map_only: Vec<_> = buttons.iter().filter(|a| a.map_only()).collect();
    assert!(
        map_only.iter().all(|a| **a == A::SetTool(Tool::Place)),
        "a map's own actions: {map_only:?}"
    );

    let info = status_info(&mut app);
    assert!(info.ends_with("You play side 1 against the AI (attack-move)"), "{info}");
    let texts = texts(&mut app);
    assert!(texts.contains(&arena_help_text()), "the Arena's help");
    assert!(!texts.contains(&help_text()), "not the map editor's");
}

/// Changing a side's faction is one undo step, which clears what the side has placed, and the sim follows; Undo
/// brings the faction and the objects back. The other side keeps its own.
#[test]
fn a_sides_faction_change_clears_its_objects_and_undo_brings_them_back() {
    let mut app = arena_setup();
    place(&mut app, 0, ObjectKind::Rocketman, at(10, 32));
    place(&mut app, 1, ObjectKind::Peacekeeper, at(50, 32));
    let before = sides(&app).clone();
    let two = PlayerId(2);
    assert_eq!(panel_text(&mut app, PanelText::Side(two)), "1 placed, 0 researched");
    assert!(lit(&mut app, A::SetSideFaction(two, Faction::Gdo)));

    act(&mut app, [A::SetSideFaction(two, Faction::Syndicate)]);
    let after = &sides(&app).sides;
    assert_eq!(after[1].faction, Faction::Syndicate);
    assert!(after[1].objects.is_empty(), "side 2's objects are cleared");
    assert_eq!(after[0], before.sides[0], "side 1 keeps its own");
    assert_eq!(sim(&app).objects().count(), 1, "the sim shows side 1's object only");
    assert_eq!(panel_text(&mut app, PanelText::Side(two)), "0 placed, 0 researched");
    assert!(lit(&mut app, A::SetSideFaction(two, Faction::Syndicate)));
    assert!(!lit(&mut app, A::SetSideFaction(two, Faction::Gdo)));
    assert!(
        lit(&mut app, A::SetSideFaction(PlayerId(1), Faction::Gdo)),
        "side 1's stays lit"
    );

    act(&mut app, [A::Undo]);
    assert_eq!(*sides(&app), before, "Undo brings the faction and the objects back");
    assert_eq!(sim(&app).objects().count(), 2);
    assert_eq!(panel_text(&mut app, PanelText::Side(two)), "1 placed, 0 researched");
    assert!(lit(&mut app, A::SetSideFaction(two, Faction::Gdo)));
    assert!(!lit(&mut app, A::SetSideFaction(two, Faction::Syndicate)));
}

/// The side played and the combat AI's mode are side 1 and attack-move until chosen; each choice lights its button
/// and shows in the status line. Neither is an edit of the setup, which undo would take back, but both are unsaved
/// changes of it: its file holds them.
#[test]
fn the_side_played_and_the_ais_mode_are_chosen_and_lit() {
    let mut app = arena_setup();
    let first = ArenaFight {
        played: PlayerId(1),
        mode: CombatMode::AttackMove,
    };
    assert_eq!(fight(&app), first);
    assert!(lit(&mut app, A::SetPlayedSide(PlayerId(1))));
    assert!(!lit(&mut app, A::SetPlayedSide(PlayerId(2))));
    assert!(lit(&mut app, A::SetCombatMode(CombatMode::AttackMove)));
    assert!(!lit(&mut app, A::SetCombatMode(CombatMode::Hold)));

    act(
        &mut app,
        [A::SetPlayedSide(PlayerId(2)), A::SetCombatMode(CombatMode::Hold)],
    );
    let chosen = ArenaFight {
        played: PlayerId(2),
        mode: CombatMode::Hold,
    };
    assert_eq!(fight(&app), chosen);
    assert!(!lit(&mut app, A::SetPlayedSide(PlayerId(1))));
    assert!(lit(&mut app, A::SetPlayedSide(PlayerId(2))));
    assert!(!lit(&mut app, A::SetCombatMode(CombatMode::AttackMove)));
    assert!(lit(&mut app, A::SetCombatMode(CombatMode::Hold)));
    let info = status_info(&mut app);
    assert!(
        info.ends_with("You play side 2 against the AI (hold position)"),
        "{info}"
    );
    let doc = editor_doc(&app);
    assert!(
        doc.is_dirty() && !doc.can_undo(),
        "the choices are unsaved changes, not edits"
    );
}

/// Main Menu leaves the screen: the editor is torn down, and the Arena's toolbar, panels, status line and help are
/// despawned.
#[test]
fn leaving_despawns_the_arenas_panels() {
    let mut app = arena_setup();
    act(&mut app, [A::Leave]);
    app.update();
    assert_left(&mut app);
    let names = names(&mut app);
    for node in ARENA_UI {
        assert!(!names.iter().any(|n| n == node), "the {node} is despawned");
    }
    assert!(buttons(&mut app).is_empty(), "no editor button is left");
}
