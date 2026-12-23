//! The front end (`core/game_flow.md`), headless: an app started at the main menu shows its five options, runs no
//! sim, holds the input, and its Custom Game, Arena and Load Replay open their screens and its Exit closes the game at
//! once (`core/game_flow.md > Main Menu`; the Arena's: `core/arena.md`).

mod custom_game;
mod map_editor;
pub(crate) mod menu_script;
mod replay_list;
mod replay_seek;
mod replay_viewer;
mod widgets;

use bevy::ecs::message::Messages;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use space_crystals::front_end::AppScreen;
use space_crystals::front_end::main_menu::{MainMenuButton, MainMenuLayout, MainMenuRoot};
use space_crystals::hud::HudRoot;
use space_crystals::input::{InjectedInput, Modal};
use space_crystals::platform::{DisplayMode, SurfaceSize};
use space_crystals::sim_driver::SimRes;
use space_crystals::{AppConfig, build_app};

/// A headless app at the main menu, after its first update.
fn main_menu() -> App {
    let mut config = AppConfig::main_menu();
    config.display = DisplayMode::Headless;
    let mut app = build_app(config);
    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn exits(app: &App) -> Vec<AppExit> {
    let messages = app.world().resource::<Messages<AppExit>>();
    messages.iter_current_update_messages().cloned().collect()
}

/// Clicks `button` at its middle, for a frame.
fn click(app: &mut App, button: MainMenuButton) {
    let size = app.world().resource::<SurfaceSize>().logical();
    let at = MainMenuLayout::of(size).button(button).center();
    let mut input = app.world_mut().resource_mut::<InjectedInput>();
    input.cursor = Some(at);
    input.mouse.press(MouseButton::Left);
    input.mouse.release(MouseButton::Left);
    app.update();
}

fn buttons(app: &mut App) -> Vec<MainMenuButton> {
    let world = app.world_mut();
    let mut query = world.query::<&MainMenuButton>();
    query.iter(world).copied().collect()
}

/// The main menu shows its five options, the Arena second, and nothing of the world: the sim stands at tick 0 over many
/// frames, the HUD is hidden, and the menu holds the input. Its nodes go when the screen is left.
#[test]
fn the_main_menu_shows_its_options_and_runs_no_sim() {
    let mut app = main_menu();
    assert_eq!(*app.world().resource::<State<AppScreen>>().get(), AppScreen::MainMenu);
    assert_eq!(buttons(&mut app), MainMenuButton::ALL);
    assert_eq!(MainMenuButton::ALL.len(), 5);
    assert_eq!(MainMenuButton::ALL[1], MainMenuButton::Arena);
    for _ in 0..30 {
        app.update();
    }
    assert_eq!(app.world().resource::<SimRes>().tick(), 0, "the sim doesn't step");
    assert_eq!(*app.world().resource::<Modal>(), Modal(true));
    let world = app.world_mut();
    let mut hud = world.query_filtered::<&Visibility, With<HudRoot>>();
    assert!(hud.iter(world).all(|v| *v == Visibility::Hidden), "the HUD is hidden");

    app.world_mut()
        .resource_mut::<NextState<AppScreen>>()
        .set(AppScreen::InGame);
    app.update();
    let world = app.world_mut();
    let mut roots = world.query_filtered::<(), With<MainMenuRoot>>();
    assert_eq!(roots.iter(world).count(), 0, "the menu's nodes went with it");
    assert_eq!(*app.world().resource::<Modal>(), Modal(false));
}

/// Arena opens an Arena setup's screen.
#[test]
fn arena_opens_the_setup_screen() {
    let mut app = main_menu();
    app.update();
    click(&mut app, MainMenuButton::Arena);
    app.update();
    assert_eq!(*app.world().resource::<State<AppScreen>>().get(), AppScreen::ArenaSetup);
}

/// Exit closes the game at once.
#[test]
fn exit_closes_the_game() {
    let mut app = main_menu();
    app.update();
    click(&mut app, MainMenuButton::Exit);
    assert_eq!(exits(&app), [AppExit::Success]);
}

/// A game started as today (`AppConfig::new`) is on the game's screen, and its sim steps.
#[test]
fn a_game_starts_in_game() {
    let mut config = AppConfig::new(space_crystals::front_end::idle_scenario());
    config.display = DisplayMode::Headless;
    let mut app = build_app(config);
    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
    app.finish();
    app.cleanup();
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(*app.world().resource::<State<AppScreen>>().get(), AppScreen::InGame);
    assert!(app.world().resource::<SimRes>().tick() >= 2);
}
