//! The map editor (`cargo run -- --editor [path.json]`, `docs/architecture/map-editor.md > Map editor`).
//!
//! It edits a map (`sc_sim::MapDef`, the document: [`doc::EditorDoc`]) and draws it with the game's own renderer,
//! camera and object visuals: the sim shows [`sc_sim::Sim::preview`] of the map, paused at tick 0, and is replaced
//! whenever the document changes, so the map mesh and the object visuals catch up through their usual paths.
//!
//! Everything the editor does is an [`actions::EditorAction`]: the shared input layer's actions and pointer
//! ([`input`]), UI buttons and fields ([`ui`]), `--editor-script` files and tests queue them, and
//! [`actions::apply_editor_actions`] applies them. On a symmetric map only the editable part is edited; after every
//! action the locked part is generated again from it (`core/map_editor.md > Symmetry`). New maps come from the
//! creation dialog ([`creation`]); maps may define custom tile presets ([`presets`]). Each slot's Starting Layouts
//! are edited with the Layout tool ([`layouts`]), and the structures the tools place are turned with R and F
//! ([`orientation`]). F5 play-tests the map in game mode with the play-test's game setup ([`playtest`]) and comes
//! back with the document and its undo history intact.
//!
//! Map design is `core/map.md` (tiles, presets, corner heights 0–16, resources on flat ground) and
//! `core/map_editor.md` (map types, symmetry, player slots and their markers).

pub mod actions;
pub mod arena;
pub mod creation;
pub mod doc;
pub mod document;
pub mod files;
pub mod gesture;
pub mod input;
pub mod layouts;
pub mod objects;
pub mod orientation;
pub mod overlay;
pub mod playtest;
pub mod presets;
pub mod state;
pub mod terrain;
pub mod tools;
pub mod ui;
pub mod view;

use std::path::PathBuf;

use bevy::prelude::*;
use sc_sim::{Faction, MapDef, PlayerId, Scenario, Sim, SimConfig, SlotId};

use self::actions::{EditorAction, EditorActions, PendingConfirmation, PlayTestRequest, apply_editor_actions};
use self::creation::NewMapDialog;
use self::doc::EditorDoc;
use self::gesture::Gesture;
use self::layouts::check::{LayoutPreview, update_layout_preview};
use self::playtest::PlayTestSetup;
use self::state::{EditorCursor, EditorFiles, EditorProblems, EditorSelection, EditorStatus, EditorUi, StatusLevel};
use self::tools::EditorTools;
use crate::camera::ViewportInsets;
use crate::front_end::{AppScreen, editing, launch};
use crate::hud::HUD_INSETS;
use crate::platform::ConfirmClose;
use crate::sim_driver::{LoadedScenario, LocalPlayer, SimControl, SimRes};
use crate::{ClientMode, ClientSystems};

/// How the editor starts.
#[derive(Clone, Debug, Default)]
pub struct EditorConfig {
    /// The document's file: Ctrl+S saves there. `None` for a new map, which is saved as `maps/<name>.json`.
    pub path: Option<PathBuf>,
    /// The directory the files panel lists and new maps are saved in (`maps/` at the repository root).
    pub maps_dir: PathBuf,
    /// Actions applied on the first frame (`--editor-script`): QA screenshots of scripted edits.
    pub script: Vec<EditorAction>,
}

/// Order of the editor's `Update` systems, all before [`ClientSystems::SyncSim`]: the frame's input becomes actions,
/// the actions change the document, and the sim catches up with it before the views sync with the sim.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum EditorSystems {
    /// The input layer's actions and the text fields → [`EditorAction`]s.
    Input,
    /// Apply the queued actions; start or end a play-test.
    Apply,
    /// Bring the sim, the validation problems and the viewport insets up to date with the document and the mode.
    Sync,
}

/// What an entry into the editor opens.
#[derive(Clone, Debug)]
pub struct EditorStart {
    pub config: EditorConfig,
    /// The map as it starts, and the game setup whose players, seed and game options its play-tests start with.
    pub scenario: Scenario,
    /// The local player, whose slot play-tests are played from.
    pub player: PlayerId,
}

impl EditorStart {
    /// A new default map (`core/game_flow.md > Map Editor`), as `--editor` without a file opens, whose play-tests run
    /// with `config`'s game options.
    pub fn new_map(config: SimConfig) -> Self {
        let mut scenario = Scenario::new(files::new_map(files::NEW_MAP_NAME));
        scenario.setup.config = config;
        Self {
            config: EditorConfig {
                path: None,
                maps_dir: files::default_maps_dir(),
                script: Vec::new(),
            },
            scenario,
            player: PlayerId(1),
        }
    }
}

/// What the next entry into the editor opens: the command line's editor on the first, a new default map otherwise.
#[derive(Resource, Debug)]
struct EditorEntry {
    first: Option<EditorStart>,
    /// The game options of play-tests on a new default map: the command line's.
    config: SimConfig,
    /// The last document's revision, which the next document's follow, so that every cache of what a revision showed
    /// sees a change.
    revision: u64,
}

/// The editor (`AppScreen::Editor`): its state is set up on each entry into the screen ([`enter_editor`]) and removed
/// when it is left ([`close_editing`]); its systems run only on that screen, its play-tests included, and on an Arena
/// setup's ([`arena`]), whose ground they shape (`AppScreen::edits_ground`), those of maps only (play-tests, problems,
/// layouts) left out.
pub struct EditorPlugin {
    /// The editor of the command line (`--editor`), which the client starts on; `None` when it starts elsewhere.
    pub first: Option<EditorStart>,
    /// The game options of play-tests on a new default map.
    pub config: SimConfig,
}

/// The play-test setup that `scenario`'s setup describes, played from `slot` (the first slot if the map has no
/// such slot).
fn play_test_setup(scenario: &Scenario, slot: SlotId) -> PlayTestSetup {
    let map = &scenario.map;
    let mut factions = vec![Faction::Gdo; map.slots.len()];
    for player in &scenario.setup.players {
        if let Some(faction) = player.slot.index().and_then(|i| factions.get_mut(i)) {
            *faction = player.faction;
        }
    }
    PlayTestSetup {
        factions,
        slot: if map.slot(slot).is_some() { slot } else { SlotId(1) },
        seed: scenario.setup.seed,
        config: scenario.setup.config,
    }
}

/// The status line the editor starts with.
fn starting_status(map: &MapDef, path: Option<&std::path::Path>, problems: usize) -> EditorStatus {
    let file = path.map(|p| (files::display_path(p), p.exists()));
    let (level, message) = match (&file, problems) {
        (Some((path, false)), _) => (
            StatusLevel::Info,
            format!("New map: Ctrl+S saves it as {path} (F1: help)"),
        ),
        (Some((path, true)), 0) => (StatusLevel::Info, format!("Editing {path} (F1: help)")),
        (Some((path, true)), n) => (
            StatusLevel::Warning,
            format!("Editing {path}: {n} problem(s), see Problems (F1: help)"),
        ),
        (None, _) => (
            StatusLevel::Info,
            format!("New map {}: Ctrl+S saves it in maps/ (F1: help)", map.name),
        ),
    };
    EditorStatus { message, level }
}

impl Plugin for EditorPlugin {
    fn build(&self, app: &mut App) {
        let on_map = in_state(AppScreen::Editor);
        app.init_resource::<crate::tuning::ClientTuning>()
            .insert_resource(EditorEntry {
                first: self.first.clone(),
                config: self.config,
                revision: 0,
            })
            .add_systems(OnEnter(AppScreen::Editor), enter_editor)
            .add_systems(OnExit(AppScreen::Editor), close_editing)
            .add_systems(OnEnter(AppScreen::ArenaSetup), arena::enter_arena)
            .add_systems(OnExit(AppScreen::ArenaSetup), close_editing)
            .configure_sets(
                Update,
                (EditorSystems::Input, EditorSystems::Apply, EditorSystems::Sync)
                    .chain()
                    .before(ClientSystems::SyncSim)
                    .run_if(editing),
            )
            .add_systems(
                Update,
                (
                    (input::editor_keys, input::editor_pointer, input::close_requests)
                        .chain()
                        .in_set(EditorSystems::Input),
                    (
                        apply_editor_actions,
                        playtest::switch_play_test.run_if(on_map.clone()),
                        arena::start::start_fight.run_if(in_state(AppScreen::ArenaSetup)),
                    )
                        .chain()
                        .in_set(EditorSystems::Apply),
                    (
                        sync_preview,
                        sync_problems,
                        set_insets,
                        update_layout_preview.run_if(on_map),
                        arena::preview::update_arena_preview.run_if(in_state(AppScreen::ArenaSetup)),
                        input::report_placing,
                    )
                        .in_set(EditorSystems::Sync),
                ),
            )
            .add_plugins((overlay::EditorOverlayPlugin, ui::EditorUiPlugin));
    }
}

/// Inserts a fresh `R`, replacing the one there may be.
fn reset<R: Resource + FromWorld>(world: &mut World) {
    let fresh = R::from_world(world);
    world.insert_resource(fresh);
}

fn remove<R: Resource>(world: &mut World) {
    world.remove_resource::<R>();
}

/// How an editor resource starts on entering a screen that edits ground, and goes on leaving it.
type Lifecycle = (fn(&mut World), fn(&mut World));

fn lifecycle<R: Resource + FromWorld>() -> Lifecycle {
    (reset::<R>, remove::<R>)
}

/// The editor's resources besides its document, each fresh on entering a screen that edits ground ([`open_editing`])
/// and removed on leaving it ([`close_editing`]). Those of maps only stay at their defaults in an Arena setup, and
/// those of an Arena setup only in a map, where the systems that take them run too.
fn editor_resources() -> [Lifecycle; 18] {
    [
        lifecycle::<EditorTools>(),
        lifecycle::<EditorStatus>(),
        lifecycle::<PlayTestSetup>(),
        lifecycle::<arena::fight::ArenaFight>(),
        lifecycle::<arena::start::FightRequest>(),
        lifecycle::<EditorFiles>(),
        lifecycle::<EditorProblems>(),
        lifecycle::<EditorActions>(),
        lifecycle::<NewMapDialog>(),
        lifecycle::<EditorSelection>(),
        lifecycle::<EditorCursor>(),
        lifecycle::<EditorUi>(),
        lifecycle::<Gesture>(),
        lifecycle::<PlayTestRequest>(),
        lifecycle::<PendingConfirmation>(),
        lifecycle::<playtest::PlayTestState>(),
        lifecycle::<LayoutPreview>(),
        lifecycle::<arena::preview::ArenaPreview>(),
    ]
}

/// Sets a screen that edits ground (`AppScreen::edits_ground`) up on `doc`: every other editor resource fresh
/// ([`editor_resources`]), the editor's insets, `ClientMode::Editor`, the sim showing `scenario` paused at tick 0, and
/// the camera at `player`'s start view. The overlay spawns after it.
fn open_editing(world: &mut World, doc: EditorDoc, scenario: Scenario, player: PlayerId) {
    world.insert_resource(doc);
    for (open, _) in editor_resources() {
        open(world);
    }
    world.insert_resource(ui::EDITOR_INSETS);
    world.insert_resource(ClientMode::Editor);
    world.resource_mut::<SimRes>().replace(Sim::preview(&scenario).0);
    launch::reset_inputs(world);
    world.resource_mut::<SimControl>().paused = true;
    world.resource_mut::<LocalPlayer>().0 = player;
    launch::reset_camera(world, &scenario, player);
    world.insert_resource(LoadedScenario(scenario));
}

/// On entering the editor's screen, sets the editor up on the [`EditorEntry`]'s map ([`open_editing`]), then what a
/// map has: the tools at the local player's slot, the starting status, the play-test setup and its problems, the
/// files panel's listing, the command line's script, and the window's close asking the editor first
/// ([`ConfirmClose`]). The UI and the overlay spawn after it.
pub(crate) fn enter_editor(world: &mut World) {
    let mut entry = world.resource_mut::<EditorEntry>();
    let (config, revision) = (entry.config, entry.revision);
    let start = entry.first.take().unwrap_or_else(|| EditorStart::new_map(config));
    let EditorStart {
        config: editor,
        scenario,
        player,
    } = start;
    let map = &scenario.map;
    let playtest = play_test_setup(&scenario, SlotId(player.0));
    let problems = playtest.problems(map);
    let status = starting_status(map, editor.path.as_deref(), problems.len());
    status.log();
    let tools = EditorTools {
        slot: map.source_slot(playtest.slot),
        ..default()
    };
    let doc = EditorDoc::following(revision, map.clone(), editor.path);
    open_editing(world, doc, scenario, player);
    world.insert_resource(tools);
    world.insert_resource(status);
    world.insert_resource(playtest);
    world.insert_resource(EditorFiles::new(editor.maps_dir));
    world.insert_resource(EditorProblems(problems));
    world.insert_resource(EditorActions(editor.script.into_iter().collect()));
    // The editor confirms closing the window when there are unsaved changes.
    world.insert_resource(ConfirmClose);
}

/// On leaving a screen that edits ground (for the main menu), tears the editor down: its resources removed (the
/// document's revision kept for the next one to follow), the window's close the client's own again,
/// `ClientMode::Game`, the game's viewport insets, and the sim back to the empty one of before any game. Its UI and
/// overlay are despawned (`DespawnOnExit`). A running play-test ends with it. Leaving an Arena setup for its fight
/// runs after the fight has started (`arena::start`): the fight's sim, which a [`launch::Launch`] runs, stays.
fn close_editing(world: &mut World) {
    if let Some(doc) = world.remove_resource::<EditorDoc>() {
        world.resource_mut::<EditorEntry>().revision = doc.revision();
    }
    for (_, close) in editor_resources() {
        close(world);
    }
    world.remove_resource::<ConfirmClose>();
    world.insert_resource(ClientMode::Game);
    world.insert_resource(HUD_INSETS);
    if !world.contains_resource::<launch::Launch>() {
        launch::idle_sim(world);
    }
}

/// What the editor's preview was last brought up to date with: the document's revision, and the faction whose
/// layouts it shows instead of the GDO's ([`layouts::previewed_faction`]).
type PreviewKey = (u64, Option<Faction>);

/// In the editor, the sim shows the document: whenever the document changes, a fresh [`Sim::preview`] of its map
/// replaces the sim (which rebuilds the map mesh and the object visuals). Its players are those of the map's default
/// setup, or, while the Layout tool edits a faction's layouts, all of that faction ([`layouts::preview_scenario`]).
/// An Arena setup shows its fight ([`Scenario::arena`]): its ground, and each side's objects with its player.
/// A play-test replaces the sim; when it ends, the preview is checked again.
fn sync_preview(
    mode: Res<ClientMode>,
    doc: Res<EditorDoc>,
    tools: Res<EditorTools>,
    mut synced: Local<Option<PreviewKey>>,
    mut sim: ResMut<SimRes>,
    mut loaded: ResMut<LoadedScenario>,
) {
    if *mode != ClientMode::Editor {
        *synced = None;
        return;
    }
    let faction = layouts::previewed_faction(&tools);
    let key = (doc.revision(), faction);
    if *synced == Some(key) {
        return;
    }
    let before = synced.replace(key);
    let map = doc.map();
    // The setup counts only while a faction is or was previewed: until the first edit, the editor shows the setup
    // it was started with.
    let faction_shown = faction.is_some() || before.is_some_and(|(_, f)| f.is_some());
    let scenario = match doc.arena() {
        Some(start) => Scenario::arena(map.clone(), start.clone()),
        None => layouts::preview_scenario(map, faction),
    };
    let arena_changed = loaded.0.arena.as_ref() != doc.arena();
    if loaded.0.map != *map || arena_changed || (faction_shown && loaded.0.setup != scenario.setup) {
        sim.replace(Sim::preview(&scenario).0);
        loaded.0 = scenario;
    }
}

/// The Problems list follows the document and the play-test's setup: whenever either changes in the editor, and when
/// a play-test ends, the problems are listed again ([`PlayTestSetup::problems`]: what keeps a play-test from
/// starting, the layouts of different slots in each other's way included). An Arena setup's are its fight's
/// (`Scenario::validate`): what keeps Start from starting it (`core/arena.md > Setup`).
fn sync_problems(
    mode: Res<ClientMode>,
    doc: Res<EditorDoc>,
    setup: Res<PlayTestSetup>,
    mut listed: Local<Option<u64>>,
    mut problems: ResMut<EditorProblems>,
) {
    if *mode != ClientMode::Editor {
        *listed = None;
        return;
    }
    if *listed == Some(doc.revision()) && !setup.is_changed() {
        return;
    }
    *listed = Some(doc.revision());
    let found = match arena::start::fight_scenario(&doc) {
        Some(fight) => fight.validate(),
        None => setup.problems(doc.map()),
    };
    if problems.0 != found {
        problems.0 = found;
    }
}

/// The editor's panels frame the world view; a play-test has the game's HUD.
fn set_insets(mode: Res<ClientMode>, mut insets: ResMut<ViewportInsets>) {
    let wanted = match *mode {
        ClientMode::Editor => ui::EDITOR_INSETS,
        _ => HUD_INSETS,
    };
    insets.set_if_neq(wanted);
}
