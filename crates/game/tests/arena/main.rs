//! Headless tests of an Arena setup's screen (`AppScreen::ArenaSetup`; `core/arena.md > Setup`): the map editor's
//! terrain tools on the fight's blank ground, each side's objects kept in the editor's document and shown by the sim,
//! the map's own actions refused, leaving the screen, starting the fight, and the fight's end and leaving it under way
//! (`docs/architecture/map-editor.md > Map editor`). They enter the screen through `NextState<AppScreen>`, and drive it
//! through the editor's action layer (`EditorActions`) and the shared input layer's virtual keyboard (`InjectedInput`).

mod after;
mod entry;
mod files;
mod ground;
mod moving;
mod occupants;
mod placement;
mod preview;
mod problems;
mod research;
mod settings;
mod start;
mod totals;
mod tunnels;

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use sc_sim::scenario::arena;
use sc_sim::{ArenaObject, ArenaStart, ObjectKind, Sim, SpawnAt, Tile, TilePos, TilePresetId};
use space_crystals::editor::actions::{EditorAction, EditorActions};
use space_crystals::editor::arena::file::ArenaDir;
use space_crystals::editor::doc::{DocKind, EditorDoc};
use space_crystals::editor::files::{NEW_MAP_NAME, new_map};
use space_crystals::editor::overlay::OverlayMesh;
use space_crystals::editor::state::{EditorSelection, EditorStatus, EditorUi};
use space_crystals::editor::tools::EditorTools;
use space_crystals::front_end::AppScreen;
use space_crystals::input::InjectedInput;
use space_crystals::platform::{ConfirmClose, DisplayMode};
use space_crystals::qa::QaConfig;
use space_crystals::sim_driver::{LoadedScenario, SimControl, SimRes};
use space_crystals::{AppConfig, ClientMode, build_app};

/// A headless app at the main menu, after its first frame, in the QA run `qa` (`space_crystals::qa`; none by
/// default). Its Arena setups are saved and listed in a fresh folder of its own, so no test writes to the
/// repository's `arena/`.
fn main_menu_with(qa: QaConfig) -> App {
    let mut config = AppConfig::main_menu();
    config.display = DisplayMode::Headless;
    config.qa = qa;
    let mut app = build_app(config);
    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
    app.insert_resource(ArenaDir(temp_dir()));
    app.finish();
    app.cleanup();
    app.update();
    app
}

/// A fresh folder for one app's Arena setups.
fn temp_dir() -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("sc_arena_test_{}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// The folder `app`'s Arena setups are saved in.
fn arena_dir(app: &App) -> PathBuf {
    app.world().resource::<ArenaDir>().0.clone()
}

/// Shows `screen` and runs the frame that enters it.
fn enter(app: &mut App, screen: AppScreen) {
    app.world_mut().resource_mut::<NextState<AppScreen>>().set(screen);
    app.update();
    assert_eq!(shown(app), screen);
}

/// A headless app on a new Arena setup, entered from the main menu.
fn arena_setup() -> App {
    arena_setup_with(QaConfig::default())
}

/// [`arena_setup`] in the QA run `qa`.
fn arena_setup_with(qa: QaConfig) -> App {
    let mut app = main_menu_with(qa);
    enter(&mut app, AppScreen::ArenaSetup);
    app
}

fn shown(app: &App) -> AppScreen {
    *app.world().resource::<State<AppScreen>>().get()
}

fn mode(app: &App) -> ClientMode {
    *app.world().resource::<ClientMode>()
}

/// Queues `actions` and runs one frame, which applies them.
fn act(app: &mut App, actions: impl IntoIterator<Item = EditorAction>) {
    let mut queue = app.world_mut().resource_mut::<EditorActions>();
    for action in actions {
        queue.push(action);
    }
    app.update();
}

fn editor_doc(app: &App) -> &EditorDoc {
    app.world().resource::<EditorDoc>()
}

/// What each side starts with.
fn sides(app: &App) -> &ArenaStart {
    editor_doc(app).arena().expect("an Arena setup")
}

fn sim(app: &App) -> &Sim {
    app.world().resource::<SimRes>().sim()
}

fn tools(app: &App) -> &EditorTools {
    app.world().resource::<EditorTools>()
}

/// Adds a `kind` at `pos` to side `side` (an index) as one edit, and runs a frame.
fn place(app: &mut App, side: usize, kind: ObjectKind, pos: Vec2) {
    let mut doc = app.world_mut().resource_mut::<EditorDoc>();
    doc.edit_arena(|start| {
        let object = ArenaObject::new(kind, SpawnAt::Point(pos));
        start.sides[side].objects.push(object);
    })
    .expect("an Arena setup");
    app.update();
}

/// The center of tile (`x`, `y`) in sim space units.
fn at(x: i32, y: i32) -> Vec2 {
    TilePos::new(x, y).center()
}

fn tile(app: &App, x: i32, y: i32) -> Tile {
    editor_doc(app).map().terrain.tile(TilePos::new(x, y)).unwrap()
}

/// Taps `key` on the input layer's virtual keyboard while the keys `modifiers` are held, in one frame.
fn tap(app: &mut App, modifiers: &[KeyCode], key: KeyCode) {
    let mut input = app.world_mut().resource_mut::<InjectedInput>();
    for &m in modifiers {
        input.keys.press(m);
    }
    input.tap_key(key);
    app.update();
    let mut input = app.world_mut().resource_mut::<InjectedInput>();
    for &m in modifiers {
        input.keys.release(m);
    }
}

fn overlays(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query_filtered::<(), With<OverlayMesh>>().iter(world).count()
}

/// The editor torn down: its resources and overlay gone, the window's close the client's own, the game's mode, and
/// the sim the empty one of before any game.
#[track_caller]
fn assert_left(app: &mut App) {
    assert_eq!(shown(app), AppScreen::MainMenu);
    assert_eq!(mode(app), ClientMode::Game);
    assert_eq!(overlays(app), 0, "the overlay is despawned");
    let world = app.world();
    assert!(!world.contains_resource::<EditorDoc>());
    assert!(!world.contains_resource::<EditorTools>());
    assert!(!world.contains_resource::<EditorStatus>());
    assert!(!world.contains_resource::<EditorSelection>());
    assert!(!world.contains_resource::<ConfirmClose>());
    assert_eq!(world.resource::<LoadedScenario>().0.map.name, "empty");
    assert!(!world.resource::<SimControl>().paused);
}

/// The screen opens on a new setup: the blank ground, two sides with nothing placed, the sim showing it paused, and
/// the window's close asking the editor first. Leaving it with changes opens the leave dialog, whose Discard returns
/// to the main menu, with the editor torn down, and a map editor opened afterwards starts afresh on a new default map.
#[test]
fn the_setup_opens_on_blank_ground_and_leaving_it_tears_the_editor_down() {
    let mut app = arena_setup();
    assert_eq!(mode(&app), ClientMode::Editor);
    let doc = editor_doc(&app);
    assert_eq!(doc.kind(), DocKind::Arena);
    assert_eq!(*doc.map(), arena::ground());
    assert_eq!(sides(&app).sides.len(), 2);
    assert!(sides(&app).sides.iter().all(|s| s.objects.is_empty()), "nothing placed");
    assert!(!doc.is_dirty() && !doc.can_undo());
    let loaded = &app.world().resource::<LoadedScenario>().0;
    assert_eq!(
        (&loaded.map, loaded.arena.as_ref()),
        (doc.map(), doc.arena()),
        "the sim shows the setup"
    );
    assert_eq!(*sim(&app).map(), doc.map().terrain);
    assert_eq!(sim(&app).objects().count(), 0);
    assert!(app.world().resource::<SimControl>().paused);
    assert!(app.world().contains_resource::<ConfirmClose>());
    assert_eq!(overlays(&mut app), 1, "the overlay is spawned");

    act(
        &mut app,
        [
            EditorAction::SetPreset(TilePresetId::WATER),
            EditorAction::Press(at(5, 5)),
            EditorAction::Release,
        ],
    );
    assert!(editor_doc(&app).is_dirty());
    let revision = editor_doc(&app).revision();
    act(&mut app, [EditorAction::Leave]);
    assert!(app.world().resource::<EditorUi>().leave_asked, "the leave dialog");
    assert_eq!(shown(&app), AppScreen::ArenaSetup);
    act(&mut app, [EditorAction::LeaveDiscard]);
    app.update();
    assert_left(&mut app);

    enter(&mut app, AppScreen::Editor);
    let doc = editor_doc(&app);
    assert_eq!(doc.kind(), DocKind::Map);
    assert_eq!(*doc.map(), new_map(NEW_MAP_NAME), "a new default map");
    assert!(!doc.is_dirty() && !doc.can_undo());
    assert!(doc.revision() > revision, "it follows the setup's revision");
    assert_eq!(app.world().resource::<LoadedScenario>().0.arena, None);
    let fresh = EditorTools::default();
    assert_eq!(
        (tools(&app).tool, tools(&app).preset),
        (fresh.tool, fresh.preset),
        "the tools start afresh"
    );
    assert!(app.world().contains_resource::<ConfirmClose>());
    assert_eq!(overlays(&mut app), 1, "the map editor's overlay only");
    act(&mut app, [EditorAction::Leave]);
    app.update();
    assert_left(&mut app);
}
