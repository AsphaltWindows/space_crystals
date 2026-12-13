//! The main menu's Map Editor (`core/game_flow.md > Map Editor`): it opens the editor on a new default map, the
//! toolbar's Main Menu returns to the main menu with the editor torn down, each entry starts afresh, a play-test from
//! it comes back to it, and a game or a replay after it runs as usual.

use std::path::PathBuf;

use bevy::prelude::*;
use sc_sim::{MapDef, Replay, Scenario, scenarios};
use space_crystals::camera::{UiCamera, WorldCamera};
use space_crystals::editor::actions::{EditorAction, EditorActions};
use space_crystals::editor::doc::EditorDoc;
use space_crystals::editor::files;
use space_crystals::editor::state::{EditorSelection, EditorStatus};
use space_crystals::editor::tools::Tool;
use space_crystals::editor::ui::texts::NewMapOverlay;
use space_crystals::editor::ui::{ShownIn, UiAction};
use space_crystals::front_end::AppScreen;
use space_crystals::front_end::launch::start_playback;
use space_crystals::front_end::main_menu::{MainMenuButton, MainMenuLayout};
use space_crystals::map_render::Terrain;
use space_crystals::platform::{ConfirmClose, SurfaceSize};
use space_crystals::sim_driver::{LoadedScenario, SimControl, SimRes};
use space_crystals::{ClientMode, PlaybackSource};

use super::custom_game::{click_part, click_row, maps_dir, menu, open_custom_game};
use space_crystals::front_end::custom_game::CustomGameWidget;

fn screen(app: &App) -> AppScreen {
    *app.world().resource::<State<AppScreen>>().get()
}

fn mode(app: &App) -> ClientMode {
    *app.world().resource::<ClientMode>()
}

/// The main menu's Map Editor, clicked.
fn open_editor(app: &mut App) {
    let size = app.world().resource::<SurfaceSize>().logical();
    let at = MainMenuLayout::of(size).button(MainMenuButton::MapEditor).center();
    let mut input = app.world_mut().resource_mut::<space_crystals::input::InjectedInput>();
    input.cursor = Some(at);
    input.mouse.press(MouseButton::Left);
    input.mouse.release(MouseButton::Left);
    app.update();
    app.update();
    assert_eq!(screen(app), AppScreen::Editor);
}

fn act(app: &mut App, actions: impl IntoIterator<Item = EditorAction>) {
    let mut queue = app.world_mut().resource_mut::<EditorActions>();
    for action in actions {
        queue.push(action);
    }
    app.update();
}

fn doc(app: &App) -> &MapDef {
    app.world().resource::<EditorDoc>().map()
}

/// The editor's top-level UI nodes.
fn editor_ui(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&ShownIn>().iter(world).count()
}

/// The toolbar's Main Menu, as a click on it queues it.
fn leave(app: &mut App) {
    let world = app.world_mut();
    let mut buttons = world.query::<&UiAction>();
    assert!(
        buttons.iter(world).any(|b| b.0 == EditorAction::Leave),
        "the toolbar has Main Menu"
    );
    act(app, [EditorAction::Leave]);
    app.update();
}

/// The editor torn down: its resources and UI gone, the window's close the client's own, the game's mode, the sim the
/// empty one of before any game.
fn assert_left(app: &mut App) {
    assert_eq!(screen(app), AppScreen::MainMenu);
    assert_eq!(mode(app), ClientMode::Game);
    assert_eq!(editor_ui(app), 0, "the editor's UI is despawned");
    let world = app.world();
    assert!(!world.contains_resource::<EditorDoc>());
    assert!(!world.contains_resource::<EditorStatus>());
    assert!(!world.contains_resource::<EditorSelection>());
    assert!(!world.contains_resource::<ConfirmClose>());
    assert_eq!(world.resource::<LoadedScenario>().0.map.name, "empty");
    assert!(!world.resource::<SimControl>().paused);
}

/// The menu's Map Editor opens the editor on the default map, its UI shown, as `--editor` without a file does; Main
/// Menu returns to the main menu with the editor torn down.
#[test]
fn the_map_editor_opens_a_new_default_map_and_main_menu_leaves_it() {
    let mut app = menu(maps_dir("editor_open"));
    assert!(!app.world().contains_resource::<ConfirmClose>());
    open_editor(&mut app);
    assert_eq!(mode(&app), ClientMode::Editor);
    assert_eq!(*doc(&app), files::new_map(files::NEW_MAP_NAME), "the default map");
    let (width, height) = (doc(&app).terrain.width(), doc(&app).terrain.height());
    assert_eq!((width, height), (64, 48));
    assert_eq!(
        app.world().resource::<LoadedScenario>().0.map,
        *doc(&app),
        "the sim shows it"
    );
    assert!(app.world().resource::<SimControl>().paused);
    assert!(app.world().contains_resource::<ConfirmClose>());
    assert!(editor_ui(&mut app) > 0, "the editor's UI is spawned");
    let status = &app.world().resource::<EditorStatus>().message;
    assert!(status.starts_with("New map"), "{status}");

    leave(&mut app);
    assert_left(&mut app);
}

/// A second entry starts afresh: an edit of the first is gone, the UI spawned again.
#[test]
fn each_entry_starts_afresh() {
    let mut app = menu(maps_dir("editor_again"));
    open_editor(&mut app);
    let first_ui = editor_ui(&mut app);
    act(&mut app, [EditorAction::AddPreset]);
    assert_ne!(*doc(&app), files::new_map(files::NEW_MAP_NAME), "a preset added");
    assert!(app.world().resource::<EditorDoc>().is_dirty());
    act(&mut app, [EditorAction::Leave, EditorAction::LeaveDiscard]);
    app.update();
    assert_left(&mut app);

    open_editor(&mut app);
    assert_eq!(*doc(&app), files::new_map(files::NEW_MAP_NAME), "a fresh document");
    assert!(!app.world().resource::<EditorDoc>().is_dirty());
    assert_eq!(editor_ui(&mut app), first_ui, "the UI spawned once again");
    assert_eq!(mode(&app), ClientMode::Editor);
    leave(&mut app);
    assert_left(&mut app);
}

/// A play-test from an editor opened from the menu runs and comes back to the editor; leaving after it tears the
/// editor down as usual.
#[test]
fn a_play_test_from_the_menus_editor_comes_back() {
    let dir = maps_dir("editor_playtest");
    let path = dir.join("a_good.json");
    let mut app = menu(dir);
    open_editor(&mut app);
    act(&mut app, [EditorAction::Open(path)]);
    assert_eq!(doc(&app).name, "Good");
    act(&mut app, [EditorAction::PlayTest]);
    assert_eq!(mode(&app), ClientMode::PlayTest);
    assert_eq!(screen(&app), AppScreen::Editor);
    for _ in 0..3 {
        app.update();
    }
    assert!(app.world().resource::<SimRes>().tick() >= 1, "the play-test runs");
    act(&mut app, [EditorAction::PlayTest]);
    assert_eq!(mode(&app), ClientMode::Editor);
    assert_eq!(doc(&app).name, "Good", "back with the document");
    leave(&mut app);
    assert_left(&mut app);
}

/// After the editor, a Custom Game starts and plays, and a replay plays back, both in the game's mode.
#[test]
fn a_game_and_a_replay_after_the_editor_run_as_usual() {
    let mut app = menu(maps_dir("editor_then_game"));
    open_editor(&mut app);
    leave(&mut app);
    open_custom_game(&mut app);
    click_row(&mut app, 0);
    click_part(&mut app, CustomGameWidget::Start);
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(screen(&app), AppScreen::InGame);
    assert_eq!(mode(&app), ClientMode::Game);
    assert!(app.world().resource::<SimRes>().tick() >= 1, "the game runs");
    space_crystals::front_end::launch::quit_to_menu(app.world_mut());
    app.update();

    open_editor(&mut app);
    leave(&mut app);
    let scenario = Scenario::new(scenarios::dev_skirmish_map());
    let mut replay = Replay::new(scenario);
    let sim = replay.start();
    replay.record_checked(None, &sim);
    replay.checkpoint(&sim);
    let source = PlaybackSource {
        file: PathBuf::from("test.json"),
        replay,
    };
    start_playback(app.world_mut(), source, sc_sim::PlayerId(1));
    app.update();
    app.update();
    assert_eq!(screen(&app), AppScreen::ReplayViewer);
    assert_eq!(mode(&app), ClientMode::Game);
}

/// The editor's files, pointed at a fresh temporary directory (the menu's editor uses the repository's maps).
fn temp_files(app: &mut App, tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("sc_leave_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    app.world_mut()
        .resource_mut::<space_crystals::editor::state::EditorFiles>()
        .dir = dir.clone();
    dir
}

fn asked(app: &App) -> bool {
    app.world()
        .resource::<space_crystals::editor::state::EditorUi>()
        .leave_asked
}

/// Leave with no unsaved changes goes to the main menu at once, with no dialog.
#[test]
fn leaving_without_changes_asks_nothing() {
    let mut app = menu(maps_dir("leave_clean"));
    open_editor(&mut app);
    act(&mut app, [EditorAction::Leave]);
    app.update();
    assert_left(&mut app);
}

/// With a change, Leave asks; Cancel and Escape keep the editor and the change, a tool's shortcut does nothing
/// meanwhile, and Discard leaves without writing anything.
#[test]
fn leaving_with_changes_asks_cancel_stays_and_discard_leaves() {
    let mut app = menu(maps_dir("leave_ask"));
    open_editor(&mut app);
    let dir = temp_files(&mut app, "ask");
    act(&mut app, [EditorAction::AddPreset]);
    let edited = doc(&app).clone();
    act(&mut app, [EditorAction::Leave]);
    assert!(asked(&app));
    assert_eq!(screen(&app), AppScreen::Editor);

    let tool = app
        .world()
        .resource::<space_crystals::editor::tools::EditorTools>()
        .tool;
    act(
        &mut app,
        [EditorAction::SetTool(space_crystals::editor::tools::Tool::Elevation)],
    );
    act(&mut app, [EditorAction::Save]);
    assert_eq!(
        app.world()
            .resource::<space_crystals::editor::tools::EditorTools>()
            .tool,
        tool
    );
    assert!(asked(&app), "still asking");
    assert!(std::fs::read_dir(&dir).unwrap().next().is_none(), "nothing written");

    act(&mut app, [EditorAction::LeaveCancel]);
    assert!(!asked(&app));
    assert_eq!(screen(&app), AppScreen::Editor);
    assert_eq!(*doc(&app), edited, "the change stays");

    act(&mut app, [EditorAction::Leave]);
    assert!(asked(&app));
    act(&mut app, [EditorAction::Cancel]);
    assert!(!asked(&app), "Escape cancels");
    assert_eq!(screen(&app), AppScreen::Editor);
    assert_eq!(*doc(&app), edited);

    act(&mut app, [EditorAction::Leave]);
    act(&mut app, [EditorAction::LeaveDiscard]);
    app.update();
    assert_left(&mut app);
    assert!(std::fs::read_dir(&dir).unwrap().next().is_none(), "nothing written");
}

/// Save writes the map, as Save does for a map without a file, then leaves; a second entry starts fresh.
#[test]
fn leaving_with_save_writes_the_map_then_leaves() {
    let mut app = menu(maps_dir("leave_save"));
    open_editor(&mut app);
    let dir = temp_files(&mut app, "save");
    act(&mut app, [EditorAction::AddPreset]);
    let edited = doc(&app).clone();
    act(&mut app, [EditorAction::Leave]);
    act(&mut app, [EditorAction::LeaveSave]);
    app.update();
    assert_left(&mut app);
    let written: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
    assert_eq!(written.len(), 1, "{written:?}");
    assert_eq!(files::load(&written[0]).unwrap(), edited);

    open_editor(&mut app);
    assert_eq!(*doc(&app), files::new_map(files::NEW_MAP_NAME), "a fresh document");
    assert!(!asked(&app));
}

/// What the editor draws, by what a renderer reads: the toolbar's and the palette's buttons and their texts, the
/// terrain, the editor's panels and the world and UI cameras. None may be hidden. `probe` stands for any entity of
/// the world that is not the editor's (the terrain has no `Visibility` in a headless app): the editor leaves it shown.
fn assert_drawn(app: &mut App, probe: Entity, context: &str) {
    let world = app.world_mut();
    let hidden = |v: Option<&Visibility>| v == Some(&Visibility::Hidden);
    let mut buttons = world.query::<(&UiAction, Option<&Visibility>, &Children)>();
    let buttons: Vec<_> = buttons
        .iter(world)
        .map(|(a, v, c)| (a.0.clone(), hidden(v), c.to_vec()))
        .collect();
    for tool in Tool::ALL {
        assert!(
            buttons.iter().any(|(a, ..)| *a == EditorAction::SetTool(tool)),
            "{context}: the {tool:?} tool's button"
        );
    }
    let mut texts = world.query::<(&Text, Option<&Visibility>)>();
    for (action, button_hidden, children) in &buttons {
        assert!(!button_hidden, "{context}: {action:?}'s button is hidden");
        for child in children {
            if let Ok((text, visibility)) = texts.get(world, *child) {
                assert!(
                    !hidden(visibility),
                    "{context}: {action:?}'s text {:?} is hidden",
                    text.0
                );
            }
        }
    }
    let mut roots = world.query::<(&ShownIn, &Visibility)>();
    for (shown_in, visibility) in roots.iter(world) {
        if shown_in.0 == ClientMode::Editor {
            assert_ne!(*visibility, Visibility::Hidden, "{context}: an editor panel is hidden");
        }
    }
    let mut terrain = world.query_filtered::<(&Mesh2d, Option<&Visibility>), With<Terrain>>();
    let (_, visibility) = terrain.single(world).expect("the terrain's mesh");
    assert!(!hidden(visibility), "{context}: the terrain is hidden");
    assert_eq!(
        world.get::<Visibility>(probe),
        Some(&Visibility::Inherited),
        "{context}: the world's entities"
    );
    let mut world_camera = world.query_filtered::<&Camera, With<WorldCamera>>();
    assert!(
        world_camera.single(world).expect("the world camera").is_active,
        "{context}"
    );
    let mut ui_camera = world.query_filtered::<&Camera, With<UiCamera>>();
    assert!(ui_camera.single(world).expect("the UI camera").is_active, "{context}");
}

/// The new-map dialog's backdrop is shown.
fn new_map_dialog_shown(app: &mut App) -> bool {
    let world = app.world_mut();
    let mut dialog = world.query_filtered::<&Visibility, With<NewMapOverlay>>();
    *dialog.single(world).expect("the new-map dialog") != Visibility::Hidden
}

/// The editor opened from the main menu draws its toolbar, palette, panels and terrain, on the first entry and on a
/// second; its new-map dialog opens over it and closes back to it, hiding nothing else.
#[test]
fn the_editor_from_the_menu_draws_its_ui_and_terrain_and_its_dialog_hides_nothing() {
    let mut app = menu(maps_dir("editor_drawn"));
    let probe = app.world_mut().spawn((Name::new("Probe"), Visibility::Inherited)).id();
    for entry in ["first entry", "second entry"] {
        open_editor(&mut app);
        app.update();
        assert_drawn(&mut app, probe, entry);

        act(&mut app, [EditorAction::NewMap]);
        app.update();
        assert!(new_map_dialog_shown(&mut app), "{entry}: the dialog opens");
        assert_eq!(screen(&app), AppScreen::Editor);
        assert_drawn(&mut app, probe, &format!("{entry}, the dialog open"));

        act(&mut app, [EditorAction::CancelNewMap]);
        app.update();
        assert!(!new_map_dialog_shown(&mut app), "{entry}: the dialog closes");
        assert_eq!(screen(&app), AppScreen::Editor);
        assert_drawn(&mut app, probe, &format!("{entry}, the dialog closed"));

        leave(&mut app);
        assert_left(&mut app);
        assert_eq!(
            app.world().get::<Visibility>(probe),
            Some(&Visibility::Inherited),
            "{entry}: after it"
        );
    }
}
