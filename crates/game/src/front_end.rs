//! The front end: which screen the client shows (`core/game_flow.md`), as one Bevy state, [`AppScreen`], and the
//! menu screens (`docs/architecture/front-end.md > Front end`).
//!
//! The world (the sim, its views, the HUD, the editor's map) runs only on a screen that shows it
//! ([`AppScreen::shows_world`]): [`world_shown`] gates the sim's step and the client's world system sets, and the
//! world camera is off elsewhere. The sim's resources exist on every screen, so that no system that reads them ever
//! finds them missing: before any game they hold an empty scenario. A menu screen spawns its UI when it is entered
//! and despawns it when it is left (`DespawnOnExit`), and holds the input ([`Modal`]) while it shows.

pub mod custom_game;
pub mod gallery;
pub mod launch;
pub mod main_menu;
pub mod replay_list;
pub mod replay_viewer;
pub mod widgets;

use bevy::prelude::*;
use sc_sim::{Scenario, scenarios};

use crate::ClientSystems;
use crate::camera::WorldCamera;
use crate::input::Modal;
use crate::sim_driver::StepSim;

/// The screen the client shows (`core/game_flow.md`). The command line picks the first (`crate::cli`).
#[derive(States, Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum AppScreen {
    /// `core/game_flow.md > Main Menu`.
    MainMenu,
    /// One of each widget, for QA (`--widgets`); not in the design.
    Widgets,
    /// `core/game_flow.md > Custom Game`.
    CustomGame,
    /// `core/game_flow.md > Replays`: the list of the recorded games.
    ReplayList,
    /// A game is running.
    #[default]
    InGame,
    /// A recorded game plays back (`crate::replay::playback`).
    ReplayViewer,
    /// The map editor (`crate::editor`), its play-tests included.
    Editor,
    /// `core/arena.md > Setup`: a fight's setup, its ground shaped with the map editor's tools
    /// (`crate::editor::arena`).
    ArenaSetup,
}

impl AppScreen {
    /// Whether the screen shows a world, and so runs the sim and its views: a game, a replay, the editor or an Arena
    /// setup.
    pub fn shows_world(self) -> bool {
        matches!(
            self,
            AppScreen::InGame | AppScreen::ReplayViewer | AppScreen::Editor | AppScreen::ArenaSetup
        )
    }

    /// Whether the screen edits ground with the map editor's tools: the editor, or an Arena setup
    /// (`core/arena.md > Setup`, Tools).
    pub fn edits_ground(self) -> bool {
        matches!(self, AppScreen::Editor | AppScreen::ArenaSetup)
    }
}

/// What the sim holds before any game: an empty map, which no menu shows.
pub fn idle_scenario() -> Scenario {
    scenarios::empty(32, 24)
}

/// The run condition of everything that belongs to the world: whether the screen shows one. Also true in an app that
/// has no screens, as some tests build.
pub fn world_shown(screen: Option<Res<State<AppScreen>>>) -> bool {
    screen.is_none_or(|screen| screen.shows_world())
}

/// The run condition of the map editor's tools: whether the screen edits ground ([`AppScreen::edits_ground`]).
pub fn editing(screen: Option<Res<State<AppScreen>>>) -> bool {
    screen.is_some_and(|screen| screen.edits_ground())
}

/// The screens, starting at `start`, the gate of the world's systems, and the menu screens.
pub struct FrontEndPlugin {
    pub start: AppScreen,
}

impl Plugin for FrontEndPlugin {
    fn build(&self, app: &mut App) {
        app.insert_state(self.start)
            .configure_sets(FixedUpdate, StepSim.run_if(world_shown))
            // Not `ClientSystems::Qa`: a QA run's screenshots and exit work on a menu too, at tick 0.
            .configure_sets(
                Update,
                (ClientSystems::SyncSim, ClientSystems::Actions, ClientSystems::Present).run_if(world_shown),
            )
            .add_systems(Update, show_world.run_if(state_changed::<AppScreen>))
            .add_plugins((
                widgets::WidgetsPlugin,
                main_menu::MainMenuPlugin,
                custom_game::CustomGamePlugin,
                replay_list::ReplayListPlugin,
                replay_viewer::ReplayViewerPlugin,
                gallery::GalleryPlugin,
            ));
    }
}

/// On a change of screen: the world camera draws only on a screen that shows the world, and a menu screen holds the
/// input. A world screen lets the input go; the playtest menu takes it again while it is open.
fn show_world(
    screen: Res<State<AppScreen>>,
    mut cameras: Query<&mut Camera, With<WorldCamera>>,
    mut modal: ResMut<Modal>,
) {
    let world = screen.shows_world();
    for mut camera in &mut cameras {
        if camera.is_active != world {
            camera.is_active = world;
        }
    }
    modal.set_if_neq(Modal(!world));
}
