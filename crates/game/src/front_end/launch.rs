//! Starting a game and leaving it (`core/game_flow.md > In a game`; `docs/architecture/front-end.md > Launch and
//! teardown`), in-process, as many times as the player likes: [`start_game`] starts the game of a [`Launch`] on any
//! screen, and [`quit_to_menu`] tears it down and shows the main menu. A game started from the command line starts
//! through [`start_game`] too (`crate::build_app`), and the playtest menu's Restart calls it with the running game's own
//! launch (`crate::playtest_menu::restart`).
//!
//! **A replay** starts the same way ([`start_playback`], from the replay list or `--replay`): its scenario's new sim,
//! the view of the player it is watched as and the [`Playback`] that feeds it the recorded inputs (`crate::replay::playback`), in place of
//! the launch, the computer players and the recording. It starts in full vision (the fog off); the pace the
//! playback's speed controls change and the fog toggle are given back when it ends.
//!
//! What a game's client state is, and how a start sets it (from every resource a game inserts):
//! - **Here**: the sim, a new one of the launch's scenario, whose setup brings the map, the slots' players and
//!   factions, the seed and the game options (`SimConfig::start_explored`); the scenario loaded; the local player, the
//!   launch's (the debug player switch, F2, may have changed it); the pending and recorded inputs; the pause; the
//!   camera: the local player's start view, the zoom, a middle-button grab under way; the minimap's press; the
//!   computer players, new ones of the launch's slots and profiles ([`AiPlayers::start`]), or an Arena fight's combat
//!   AIs, of its combat slots ([`AiPlayers::fight`]); the recording, the previous
//!   game's written one last time and stopped, and the new game's started (`crate::replay::record`); the playtest
//!   menu, closed, with the input it held; and the launch itself, which the playtest menu's Restart starts again.
//! - **By the new sim's generation** (`SimRes::generation`), as for a play-test, or its game (`SimRes::game`) for the
//!   selections, control groups and interface states (`crate::selection::ControlStates`) and the players' cameras of
//!   the debug switch, which a replay's seek keeps: the visuals of
//!   objects and of remembered records, the viewer events, the combat effects, the Shroud's clouds, the command
//!   indicators and the targeting feedback, the notices, the selected doors' arrows, the fog's and the minimap's
//!   layers, and the minimap's alerts, their pings and the latest that Space jumps to
//!   (`crate::hud::minimap::MinimapAlerts`). The outcome banner and the results screen follow `Sim::outcome`, which
//!   the new sim hasn't.
//! - **By the map** (`crate::map_render::MapView::builds`): the terrain's and the grid's meshes, rebuilt when the sim's
//!   map is another; the minimap's terrain, baked again on a new build; the fog layer's mesh, and its texture when the
//!   map's size changes. The camera's bounds are the map's drawn area every frame.
//! - **Derived every frame**: the HUD's panels, the placement ghost and its areas, the pointer.
//! - **Kept**, the client's own settings rather than the game's: the fog toggle (F3), the path overlay (P), the grid
//!   (G), the pace (`--fast`), the window, the bindings, and QA's queue, whose ticks are the running game's.
//!
//! **Leaving is a defeat** (`core/game_rules.md > End of Game`): Quit and the playtest menu's Restart, in a game that
//! isn't over, first give the local player's `Command::Leave` and step that one tick as the step system does
//! ([`leave_game`]: recorded, its events forwarded), so that the recording ends with the leave and the game's result.
//! None when the gate would refuse it (the game over, the player defeated), nor from a computer player's seat (a
//! game of computer players only, watched); the replay viewer and the editor's play-test have no [`Launch`], and a
//! QA run exits without Quit.
//!
//! **Quit** ([`quit_to_menu`]) tears the game down, and the replay viewer's Leave the playback: its recording written
//! one last time and stopped, the computer players, the launch, the recorder and the playback gone, the sim back to the empty one of before any game
//! (`super::idle_scenario`), and the main menu shown, whose screen hides the world's views until the next game.

use std::path::PathBuf;

use bevy::prelude::*;
use sc_sim::{Command, PlayerCommand, PlayerId, ReplayInfo, ReplayPlayer, Scenario, Sim};

use super::{AppScreen, idle_scenario};
use crate::ai_players::{AiPlayers, AiSlot, CombatSlot};
use crate::camera::{CameraView, CameraZoom, GrabPan, start_view};
use crate::editor::arena::fight::mode_label;
use crate::fog::FogOfWar;
use crate::hud::minimap::MinimapPointer;
use crate::input::Modal;
use crate::playtest_menu::PlaytestMenu;
use crate::replay::playback::check_checkpoint;
use crate::replay::record::record_step;
use crate::replay::{Playback, Recorder, RecordingNames, local_now, saved_path};
use crate::sim_driver::{
    LoadedScenario, LocalPlayer, Pace, PendingCommands, RecordedInputs, SimControl, SimRes, step_now,
};
use crate::{ClientMode, PlaybackSource};

/// A game as it is launched: what [`start_game`] starts, and the playtest menu's Restart starts again. A resource
/// while the game runs.
#[derive(Resource, Clone, Debug)]
pub struct Launch {
    /// The map and the game setup: the slots' players and factions, the seed and the game options.
    pub scenario: Scenario,
    /// The local player at launch (the debug player switch, F2, may have changed it since).
    pub player: PlayerId,
    /// The computer players, with their profiles (`--ai`).
    pub ai: Vec<AiSlot>,
    /// An Arena fight's combat AIs, with their modes (`crate::editor::arena::start`). A launch with any has no
    /// computer players of `ai`: the combat AIs play in their place.
    pub combat: Vec<CombatSlot>,
    /// The launch's recording, if the game is recorded: its file, and how the restarts' are named.
    pub recording: Option<(PathBuf, RecordingNames)>,
    /// How many times the game was restarted.
    pub restarts: u32,
}

impl Launch {
    /// Whether it launches an Arena fight (`crate::editor::arena::after`): a launch with combat AIs, which only an
    /// Arena setup's Start gives.
    pub fn is_fight(&self) -> bool {
        !self.combat.is_empty()
    }

    /// The file this start of the game records to, if it is recorded: the launch's own, or a restart's
    /// (`RecordingNames::restart_path`).
    fn recording_path(&self, started: &str) -> Option<PathBuf> {
        let (first, names) = self.recording.as_ref()?;
        Some(match (self.restarts, names) {
            (0, RecordingNames::Saved) => saved_path(first, started),
            (0, _) => first.clone(),
            (restart, names) => names.restart_path(first, restart, self.scenario.name(), started),
        })
    }

    /// What a list of replays shows of this game, which started at `started` ([`local_now`]); the results come when
    /// the game is over (`Recorder`).
    fn info(&self, started: &str) -> ReplayInfo {
        let players = (self.scenario.setup.players.iter().enumerate())
            .map(|(i, player)| ReplayPlayer {
                name: player.name.clone(),
                faction: player.faction,
                computer: (self.ai.iter())
                    .find(|slot| PlayerId::from_index(i) == Some(slot.player))
                    .map(|slot| slot.profile.name().to_string())
                    .or_else(|| {
                        (self.combat.iter())
                            .find(|slot| PlayerId::from_index(i) == Some(slot.player))
                            .map(|slot| format!("Combat AI ({})", mode_label(slot.mode).to_lowercase()))
                    }),
                result: None,
            })
            .collect();
        ReplayInfo {
            started: started.to_string(),
            map: self.scenario.name().to_string(),
            players,
            end_tick: 0,
        }
    }
}

/// Starts the game of `launch` (module docs), ending the running one if there is one, and shows it
/// (`AppScreen::InGame`).
pub fn start_game(world: &mut World, launch: Launch) {
    end_game(world);
    let scenario = launch.scenario.clone();
    world.resource_mut::<SimRes>().replace(Sim::new(&scenario));
    reset_inputs(world);
    world.resource_mut::<LocalPlayer>().0 = launch.player;
    reset_camera(world, &scenario, launch.player);
    let players = match launch.combat.as_slice() {
        [] => AiPlayers::start(&launch.ai, &scenario, world.resource::<SimRes>()),
        combat => AiPlayers::fight(combat),
    };
    world.insert_resource(players);
    let started = local_now();
    if let Some(path) = launch.recording_path(&started) {
        let mut recorder = Recorder::start(path, &scenario, world.resource::<SimRes>());
        recorder.set_info(launch.info(&started));
        world.insert_resource(recorder);
    }
    world.insert_resource(LoadedScenario(scenario));
    world.insert_resource(Modal(false));
    world.insert_resource(ClientMode::Game);
    world.insert_resource(launch);
    show(world, AppScreen::InGame);
}

/// Starts playing `source`'s replay back (module docs), ending the running game or playback if there is one, and
/// shows it (`AppScreen::ReplayViewer`) in full vision, `player` local (the replay list: player 1; `--replay`: the
/// command line's player). The replay's scenario must be valid (`Scenario::validate`).
pub fn start_playback(world: &mut World, source: PlaybackSource, player: PlayerId) {
    end_game(world);
    let PlaybackSource { file, replay } = source;
    let scenario = replay.scenario.clone();
    world.resource_mut::<SimRes>().replace(Sim::new(&scenario));
    reset_inputs(world);
    world.resource_mut::<LocalPlayer>().0 = player;
    reset_camera(world, &scenario, player);
    let pace = *world.resource::<Pace>();
    let fog = world.get_resource::<FogOfWar>().is_none_or(|fog| fog.enabled);
    world.insert_resource(FogOfWar { enabled: false });
    world.insert_resource(Playback::new(file, replay, pace, fog));
    if let Err(error) = world.run_system_cached(check_checkpoint) {
        error!("Starting the playback: {error}");
    }
    world.insert_resource(LoadedScenario(scenario));
    world.insert_resource(Modal(false));
    world.insert_resource(ClientMode::Game);
    show(world, AppScreen::ReplayViewer);
}

/// Tears the running game or playback down and shows the main menu (module docs), after the local player's leave.
pub fn quit_to_menu(world: &mut World) {
    leave_to(world, AppScreen::MainMenu);
    info!("The game was left for the main menu");
}

/// Tears the running game or playback down as Quit does ([`quit_to_menu`]), after the local player's leave, and shows
/// `screen`: the main menu, or an Arena fight's setup for its Edit (`crate::editor::arena::after::edit_fight`).
pub(crate) fn leave_to(world: &mut World, screen: AppScreen) {
    leave_game(world);
    end_game(world);
    idle_sim(world);
    show(world, screen);
}

/// The sim back to the empty one of before any game (`super::idle_scenario`), with no inputs pending and no pause.
pub(crate) fn idle_sim(world: &mut World) {
    let scenario = idle_scenario();
    world.resource_mut::<SimRes>().replace(Sim::new(&scenario));
    reset_inputs(world);
    world.insert_resource(LoadedScenario(scenario));
}

/// The local player leaves the running game (module docs): their `Command::Leave` stepped in one tick, recorded, if a
/// launched game runs, the gate accepts it and they don't sit in a computer player's seat.
pub(crate) fn leave_game(world: &mut World) {
    let Some(launch) = world.get_resource::<Launch>() else {
        return;
    };
    let player = world.resource::<LocalPlayer>().0;
    let computer = launch.ai.iter().any(|slot| slot.player == player);
    if computer || launch.combat.iter().any(|slot| slot.player == player) {
        return;
    }
    let leave = PlayerCommand {
        player,
        command: Command::Leave,
    };
    if world.resource::<SimRes>().validate(&leave).is_err() {
        return;
    }
    world.resource_mut::<PendingCommands>().0.push(leave);
    let stepped = world.run_system_cached(step_now);
    let recorded = match world.contains_resource::<Recorder>() {
        true => world.run_system_cached(record_step),
        false => Ok(()),
    };
    if let Err(error) = stepped.and(recorded) {
        error!("Leaving the game: {error}");
    }
    info!("{player:?} left the game at tick {}", world.resource::<SimRes>().tick());
}

/// Ends the running game's own state, if a game runs: its recording written one last time, with a checkpoint of its
/// last tick, and stopped; its recorder, computer players and launch removed; the playtest menu closed. Ends a
/// playback too: removed, the client's pace and fog of war given back.
fn end_game(world: &mut World) {
    if let Some(mut recorder) = world.remove_resource::<Recorder>() {
        recorder.close(world.resource::<SimRes>());
    }
    world.remove_resource::<AiPlayers>();
    world.remove_resource::<Launch>();
    if let Some(playback) = world.remove_resource::<Playback>() {
        world.insert_resource(playback.pace_before);
        world.insert_resource(FogOfWar {
            enabled: playback.fog_before,
        });
    }
    world.insert_resource(PlaytestMenu::Closed);
}

/// The camera at `player`'s start view of `scenario`, at the default zoom, with no grab or minimap press under way.
pub(crate) fn reset_camera(world: &mut World, scenario: &Scenario, player: PlayerId) {
    let center = start_view(scenario, player, world.resource::<SimRes>().map());
    world.insert_resource(CameraView { center });
    world.resource_mut::<CameraZoom>().0 = 1.0;
    world.resource_mut::<GrabPan>().grabbed = None;
    world.insert_resource(MinimapPointer::default());
}

/// No pending or recorded inputs, no pause, and no replay's seek.
pub(crate) fn reset_inputs(world: &mut World) {
    world.resource_mut::<PendingCommands>().0.clear();
    world.resource_mut::<RecordedInputs>().ticks.clear();
    let mut control = world.resource_mut::<SimControl>();
    control.paused = false;
    control.step_once = false;
    control.seeking = false;
}

/// Goes to `screen`, unless the client shows it already (a game started from the command line starts on its screen).
fn show(world: &mut World, screen: AppScreen) {
    if world
        .get_resource::<State<AppScreen>>()
        .is_some_and(|shown| *shown.get() == screen)
    {
        return;
    }
    if let Some(mut next) = world.get_resource_mut::<NextState<AppScreen>>() {
        next.set(screen);
    }
}
