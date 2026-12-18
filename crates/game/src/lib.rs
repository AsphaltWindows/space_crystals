//! # space_crystals — the Bevy client
//!
//! Draws the deterministic simulation (`sc_sim`), turns input into commands, and hosts the HUD, the map editor and
//! QA mode. Read `docs/architecture/client-architecture-visuals.md > Client architecture` before changing anything here.
//!
//! [`build_app`] assembles one plugin per feature module:
//! - [`front_end`]: the screen the client shows ([`front_end::AppScreen`]), the main menu, and the gate that runs
//!   the world only on a screen that shows it;
//! - [`platform`]: a window, in borderless full screen by default, an offscreen image (QA) or no rendering at all
//!   (tests), and the cursor kept in the window;
//! - [`sim_driver`]: owns the `Sim` and steps it in `FixedUpdate`, [`sc_sim::TICKS_PER_SECOND`] ticks per second;
//! - [`input`]: keys, mouse, wheel and the screen edge become [`input::InputAction`]s, clicks and boxes, through
//!   the bindings of the mode's input context (the game's or the editor's);
//! - [`camera`]: the world camera (28 GU wide, between the UI) and the UI camera;
//! - [`map_render`]: the terrain mesh and the grid overlay;
//! - [`object_render`]: placeholder visuals of sim objects;
//! - [`fog`]: the fog of war: what the local player sees, the fog layer over the terrain, and hiding the rest;
//! - [`viewer_events`]: the one filter of the sim's events: what each player may perceive of each, which every view
//!   of them reads instead of the sim's own stream;
//! - [`path_overlay`]: the units' remaining paths, a development view;
//! - [`combat_effects`]: placeholder combat feedback: tracers, HP bars, death markers;
//! - [`shroud_view`]: the Disciples' Shroud clouds and their releases, over each player's Visible tiles;
//! - [`patches_view`]: the patches on the ground, the Shadebringers' trails of sludge, over each player's
//!   Visible tiles;
//! - [`blight_view`]: the blight patches on the ground, laid by the Hand of Heaven's Blight missiles, over each
//!   player's Visible tiles;
//! - [`selection`]: the players' selections and control groups (client-side UI state), and their markers;
//! - [`command_ui`]: orders from the command panel, right-clicks and targeting; command indicators and cursors;
//! - [`placement`]: the placement ghost of the building being placed, and the build area overlay;
//! - [`door_arrows`]: the arrows at a building's doorways, on the placement ghost and on the selected buildings;
//! - [`hud`]: the game mode's HUD frame, with the InfoPanel, the SelectionPanel and the CommandPanel;
//! - [`editor`]: the map editor (`--editor`), with its own UI, tools and play-test;
//! - [`qa`]: screenshots, exit at a tick, state dump, commands and input at given ticks;
//! - [`replay`]: recording the game, and playing a recording back (`--replay`);
//! - [`ai_players`]: the computer players of `--ai` (`sc_ai`), which give their players' commands each tick;
//! - [`playtest_menu`]: a game's temporary playtest menu (F10, and at the game's end): Resume, Restart, Quit.
//!
//! What the client knows of each object kind (its label, its look, its shots' style and its panel template) is in
//! [`kinds`], one module per kind behind one registry; its feel tunables (the camera's, the input's, and how long
//! feedback shows) are in [`tuning`].
//!
//! Everything except [`hud`], [`selection`], [`command_ui`] and [`editor`] is independent of the mode
//! ([`ClientMode`]), apart from the input layer, which applies the bindings of the mode's input context
//! ([`ClientMode::input_context`]).

pub mod ai_players;
pub mod blight_view;
pub mod camera;
pub mod cli;
pub mod combat_effects;
pub mod command_ui;
pub mod coords;
pub mod data;
pub mod door_arrows;
pub mod editor;
pub mod fog;
pub mod front_end;
pub mod hud;
pub mod input;
pub mod kinds;
pub mod map_render;
pub mod object_render;
pub mod patches_view;
pub mod path_overlay;
pub mod placement;
pub mod platform;
pub mod playtest_menu;
pub mod qa;
pub mod replay;
pub mod selection;
pub mod shapes;
pub mod shroud_view;
pub mod sim_driver;
pub mod sprites;
pub mod tuning;
pub mod viewer_events;

use std::path::PathBuf;

use bevy::prelude::*;
use sc_sim::{PlayerId, Replay, Scenario, SimConfig};

use crate::ai_players::{AiPlayersPlugin, AiSlot};
use crate::blight_view::BlightViewPlugin;
use crate::camera::GameCameraPlugin;
use crate::combat_effects::CombatEffectsPlugin;
use crate::command_ui::CommandUiPlugin;
use crate::data::DataPlugin;
use crate::editor::{EditorConfig, EditorPlugin, EditorStart};
use crate::fog::FogPlugin;
use crate::front_end::launch::{self, Launch};
use crate::front_end::{AppScreen, FrontEndPlugin};
use crate::hud::HudPlugin;
use crate::input::{ActionInputPlugin, InputContext};
use crate::map_render::MapRenderPlugin;
use crate::object_render::ObjectRenderPlugin;
use crate::patches_view::PatchesViewPlugin;
use crate::path_overlay::PathOverlayPlugin;
use crate::placement::PlacementPlugin;
use crate::platform::{DisplayMode, PlatformPlugin};
use crate::playtest_menu::PlaytestMenuPlugin;
use crate::qa::{QaConfig, QaPlugin};
use crate::replay::{PlaybackPlugin, RecordPlugin, RecordingNames};
use crate::selection::SelectionPlugin;
use crate::shroud_view::ShroudViewPlugin;
use crate::sim_driver::SimDriverPlugin;
use crate::sprites::SpritesPlugin;
use crate::tuning::ClientTuning;
use crate::viewer_events::ViewerEventsPlugin;

/// Order of the client's `Update` systems within a frame.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum ClientSystems {
    /// Catch up with the ticks that just ran: interpolation factor, visuals to spawn or despawn, map meshes.
    SyncSim,
    /// Consume this frame's `InputAction`s: camera pan, toggles.
    Actions,
    /// Derive transforms, viewports and visibility from the sim and the view state.
    Present,
    /// QA bookkeeping, after the frame's state is final: screenshots, exit, holding the sim.
    Qa,
}

/// What the client is doing.
#[derive(Resource, Copy, Clone, Debug, PartialEq, Eq)]
pub enum ClientMode {
    /// Playing a scenario.
    Game,
    /// Editing a map (`AppScreen::Editor`) or an Arena setup (`AppScreen::ArenaSetup`): the sim shows the document,
    /// paused at tick 0.
    Editor,
    /// Playing the edited map from the editor, which comes back afterwards.
    PlayTest,
}

impl ClientMode {
    /// A game is running, with the game's HUD and camera: a normal game or an editor play-test.
    pub fn is_game(self) -> bool {
        self != ClientMode::Editor
    }

    /// Whose bindings the input layer applies: the game's in a game and in a play-test, the editor's in the editor.
    pub fn input_context(self) -> InputContext {
        if self.is_game() {
            InputContext::Game
        } else {
            InputContext::Editor
        }
    }
}

/// Everything [`build_app`] needs to know.
#[derive(Clone, Debug)]
pub struct AppConfig {
    /// The scenario to play: the map and the game setup, whose game options say whether debug commands are on
    /// (`docs/architecture/commands-events-replays.md > Commands, events and replays`; on unless `--no-debug`). In the editor: the map to edit,
    /// and the game options its play-tests run with.
    pub scenario: Scenario,
    /// Whose view the client shows. In the editor: the slot play-tests start as (the first slot if the map has no
    /// such slot).
    pub player: PlayerId,
    pub display: DisplayMode,
    /// Physical size of the window or offscreen image.
    pub window_size: UVec2,
    /// Open the window in borderless full screen (`core/camera.md > Window Mode`): a game's default
    /// (`crate::cli`), not with `--windowed` nor in a QA run, whose window keeps its size ([`platform::window`]). Off in
    /// [`AppConfig::new`], so tests never ask for it.
    pub fullscreen: bool,
    pub qa: QaConfig,
    /// Run as many ticks per frame as possible.
    pub fast: bool,
    /// Edit `scenario`'s map in the map editor instead of playing it.
    pub editor: Option<EditorConfig>,
    /// Record the game to this file (`replay::record`). `None` in the editor, in a replay's playback, in QA runs
    /// without `--record`, with `--no-record`, and in tests.
    pub record: Option<PathBuf>,
    /// How the recordings of restarted games ([`playtest_menu`]) are named: beside [`AppConfig::record`],
    /// numbered (`--record`'s, and the default here), or each a new dated one in `replays/` (the default recording's).
    pub recording_names: RecordingNames,
    /// The folder the games started from the main menu are saved in as replays (`front_end::MenuRecordings`): `replays/`,
    /// but none with `--no-record`, in QA runs and in tests.
    pub menu_recordings: Option<PathBuf>,
    /// Play this recorded game back instead of playing `scenario` (`--replay`, `replay::playback`), whose
    /// scenario it then is ([`AppConfig::playback`]).
    pub playback: Option<PlaybackSource>,
    /// The players computers play (`--ai`, [`ai_players`]). Never in the editor nor in a replay's playback, whose
    /// recorded commands are the computers' own.
    pub ai: Vec<AiSlot>,
    /// The game's data directory (`--tuning`, [`data`]): games only, with debug commands on. `None` in
    /// [`AppConfig::new`], so tests and goldens never read one.
    pub tuning: Option<PathBuf>,
    /// The units' sprites folder (`--sprites`, [`sprites`]); `None` for the game's, [`sprites::default_dir`].
    pub sprites: Option<PathBuf>,
    /// The first screen ([`front_end`]): the game in [`AppConfig::new`], the replay in [`AppConfig::playback`], the
    /// editor in [`AppConfig::editor`], the main menu in [`AppConfig::main_menu`].
    pub start: AppScreen,
}

/// A replay to play back, and the file it came from.
#[derive(Clone, Debug)]
pub struct PlaybackSource {
    pub file: PathBuf,
    pub replay: Replay,
}

impl AppConfig {
    /// Player 1's view of `scenario` in a 1280×720 window, without QA, with debug commands on (the client's
    /// default, whatever the scenario's setup says).
    pub fn new(mut scenario: Scenario) -> Self {
        scenario.setup.config = SimConfig::DEBUG;
        Self {
            scenario,
            player: PlayerId(1),
            display: DisplayMode::Window,
            window_size: cli::DEFAULT_WINDOW_SIZE,
            fullscreen: false,
            qa: QaConfig::default(),
            fast: false,
            editor: None,
            record: None,
            recording_names: RecordingNames::Numbered,
            menu_recordings: None,
            playback: None,
            ai: Vec::new(),
            tuning: None,
            sprites: None,
            start: AppScreen::InGame,
        }
    }

    /// The main menu in a 1280×720 window, without QA. Until a game starts, the sim holds an empty map, which no
    /// screen shows ([`front_end`]).
    pub fn main_menu() -> Self {
        Self {
            start: AppScreen::MainMenu,
            ..Self::new(front_end::idle_scenario())
        }
    }

    /// Player 1's view of `replay` played back in a 1280×720 window, without QA. The game runs with the recorded
    /// game's options, as it must to play out the same.
    pub fn playback(replay: Replay, file: PathBuf) -> Self {
        let scenario = replay.scenario.clone();
        Self {
            scenario: scenario.clone(),
            playback: Some(PlaybackSource { file, replay }),
            start: AppScreen::ReplayViewer,
            ..Self::new(scenario)
        }
    }

    /// The map editor on `scenario`'s map in a 1280×720 window, without QA. Play-tests run with debug commands on.
    pub fn editor(scenario: Scenario, editor: EditorConfig) -> Self {
        Self {
            editor: Some(editor),
            start: AppScreen::Editor,
            ..Self::new(scenario)
        }
    }
}

/// The platform of `config`'s run: where its frames go, and its window's ([`platform`]). A QA run is reproducible.
pub fn platform_plugin(config: &AppConfig) -> PlatformPlugin {
    PlatformPlugin {
        display: config.display,
        size: config.window_size,
        reproducible: config.qa.is_active(),
        unpaced: config.fast,
        fullscreen: config.fullscreen,
    }
}

/// Builds the client app. Run it with `App::run`, or step it with `App::update` in tests (after `App::finish` and
/// `App::cleanup`, which the runners otherwise call).
pub fn build_app(config: AppConfig) -> App {
    let qa_run = config.qa.is_active();
    let editing = config.editor.is_some();
    let game = config.start == AppScreen::InGame && !editing && config.playback.is_none();
    let mut app = App::new();
    app.add_plugins(platform_plugin(&config))
        .configure_sets(
            Update,
            (
                ClientSystems::SyncSim,
                ClientSystems::Actions,
                ClientSystems::Present,
                ClientSystems::Qa,
            )
                .chain(),
        )
        // The editor sets its own mode while it shows (`editor::enter_editor`).
        .insert_resource(ClientMode::Game)
        .add_plugins(FrontEndPlugin { start: config.start })
        // The client's feel tunables: the built-in ones, which a data directory tunes (`DataPlugin`).
        .init_resource::<ClientTuning>()
        .insert_resource(front_end::custom_game::MenuRecordings(config.menu_recordings.clone()))
        // Mode-independent: everything a view of the map needs.
        .add_plugins((
            SimDriverPlugin {
                // A game's or a replay's sim is its start's, below.
                scenario: if game || config.playback.is_some() {
                    front_end::idle_scenario()
                } else {
                    config.scenario.clone()
                },
                player: config.player,
                fast: config.fast,
                preview: editing,
            },
            ActionInputPlugin { raw_input: !qa_run },
            GameCameraPlugin,
            MapRenderPlugin,
            (
                SpritesPlugin {
                    dir: config.sprites.clone(),
                },
                ObjectRenderPlugin,
            ),
            PathOverlayPlugin {
                visible: config.qa.show_paths,
            },
            CombatEffectsPlugin,
            ShroudViewPlugin,
            (PatchesViewPlugin, BlightViewPlugin),
            FogPlugin {
                enabled: !config.qa.no_fog,
            },
            ViewerEventsPlugin,
            QaPlugin { config: config.qa },
            SelectionPlugin,
            CommandUiPlugin,
            PlacementPlugin,
        ))
        // The game mode; the editor hides the HUD except in its play-tests.
        .add_plugins(HudPlugin);
    // Always there: they run while a game's launch or a replay's start has inserted their state (`front_end::launch`).
    app.add_plugins((PlaytestMenuPlugin, AiPlayersPlugin, RecordPlugin, PlaybackPlugin));
    let playback = config.playback.is_some();
    if let Some(dir) = config.tuning.filter(|_| !playback && !editing) {
        app.add_plugins(DataPlugin { dir });
    }
    // Always there: the main menu's Map Editor opens it on a new default map, `--editor` on the command line's.
    app.add_plugins(EditorPlugin {
        first: config.editor.map(|editor| EditorStart {
            config: editor,
            scenario: config.scenario.clone(),
            player: config.player,
        }),
        config: config.scenario.setup.config,
    });
    if let Some(source) = config.playback {
        // A replay of the command line starts as one of the replay list.
        launch::start_playback(app.world_mut(), source, config.player);
    } else if game {
        // A game of the command line starts as any other.
        launch::start_game(
            app.world_mut(),
            Launch {
                scenario: config.scenario,
                player: config.player,
                ai: config.ai,
                combat: Vec::new(),
                recording: config.record.map(|path| (path, config.recording_names)),
                restarts: 0,
            },
        );
    }
    app
}
