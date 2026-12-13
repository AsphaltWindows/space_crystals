//! An `--input-script` on the menus (`qa::input_script`): its steps apply one a frame, in file order, on a screen that
//! runs no sim; a click in them goes through the main menu and the Custom Game screen into a game, whose ticks then
//! count for the steps after it; a step's screenshot is waited for by the next step.

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use space_crystals::front_end::AppScreen;
use space_crystals::front_end::custom_game::CustomGameMaps;
use space_crystals::front_end::main_menu::{MainMenuButton, MainMenuLayout};
use space_crystals::input::InjectedInput;
use space_crystals::platform::{DisplayMode, SurfaceSize};
use space_crystals::qa::input_script::ScriptButton;
use space_crystals::qa::{InputStep, QaConfig, QaState};
use space_crystals::sim_driver::SimRes;
use space_crystals::{AppConfig, build_app};

use super::custom_game::maps_dir;

const SIZE: Vec2 = Vec2::new(1280.0, 720.0);
const LEFT: ScriptButton = ScriptButton::Mouse(MouseButton::Left);

fn step(tick: u32, cursor: Vec2) -> InputStep {
    InputStep {
        tick,
        cursor: Some(cursor),
        press: Vec::new(),
        tap: Vec::new(),
        release: Vec::new(),
        screenshot: None,
    }
}

fn click(tick: u32, at: Vec2) -> InputStep {
    InputStep {
        tap: vec![LEFT],
        ..step(tick, at)
    }
}

/// A headless app at the main menu running `script`, its maps from `dir`.
fn scripted(script: Vec<InputStep>, dir: std::path::PathBuf) -> App {
    let mut config = AppConfig::main_menu();
    config.display = DisplayMode::Headless;
    config.qa = QaConfig {
        input_script: script,
        ..Default::default()
    };
    let mut app = build_app(config);
    app.insert_resource(CustomGameMaps(dir));
    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
    app.finish();
    app.cleanup();
    app.update();
    assert_eq!(app.world().resource::<SurfaceSize>().logical(), SIZE);
    app
}

fn screen(app: &App) -> AppScreen {
    *app.world().resource::<State<AppScreen>>().get()
}

fn cursor(app: &App) -> Option<Vec2> {
    app.world().resource::<InjectedInput>().cursor
}

/// Three steps at tick 0 on the main menu (no sim runs there): the cursor shows each of them, in file order, each for
/// more than one frame, none skipped.
#[test]
fn steps_on_a_menu_apply_one_at_a_time_in_order() {
    let points = [Vec2::new(10.0, 10.0), Vec2::new(20.0, 20.0), Vec2::new(30.0, 30.0)];
    let mut app = scripted(points.iter().map(|&p| step(0, p)).collect(), maps_dir("menu_script_a"));
    let mut seen: Vec<(Vec2, u32)> = Vec::new();
    for _ in 0..40 {
        app.update();
        if let Some(at) = cursor(&app) {
            match seen.last_mut() {
                Some((last, frames)) if *last == at => *frames += 1,
                _ => seen.push((at, 1)),
            }
        }
    }
    assert_eq!(seen.iter().map(|s| s.0).collect::<Vec<_>>(), points);
    assert!(seen.iter().all(|s| s.1 > 1), "a step settles before the next: {seen:?}");
    assert_eq!(app.world().resource::<SimRes>().tick(), 0);
}

/// Main menu, Custom Game, the first map, Start: the script clicks through into a game, and a step at tick 3 of that
/// game then applies once its sim has run to it.
#[test]
fn a_script_clicks_through_custom_game_into_a_game() {
    let dir = maps_dir("menu_script_b");
    let custom = MainMenuLayout::of(SIZE).button(MainMenuButton::CustomGame).center();
    let first_map = Vec2::new(468.0, 230.0);
    let start = Vec2::new(899.0, 640.0);
    let marker = Vec2::new(5.0, 5.0);
    let script = vec![click(0, custom), click(0, first_map), click(0, start), step(3, marker)];
    let mut app = scripted(script, dir.clone());
    let mut on_custom_game = false;
    let mut marked_at = None;
    for _ in 0..400 {
        app.update();
        on_custom_game |= screen(&app) == AppScreen::CustomGame;
        if marked_at.is_none() && cursor(&app) == Some(marker) {
            marked_at = Some(app.world().resource::<SimRes>().tick());
        }
    }
    assert!(on_custom_game, "the first click opened Custom Game");
    assert_eq!(screen(&app), AppScreen::InGame, "Start began a game");
    assert!(
        marked_at.is_some_and(|tick| tick >= 3),
        "the step at tick 3 came with the game's tick 3: {marked_at:?}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A step's screenshot is taken before the next step applies. Headless takes none, so it times out and is reported,
/// and only then does the next step apply.
#[test]
fn a_step_after_a_screenshot_step_waits_for_it() {
    let mut first = step(0, Vec2::new(10.0, 10.0));
    let shot = std::env::temp_dir().join(format!("sc_menu_script_{}.png", std::process::id()));
    first.screenshot = Some(shot.clone());
    let mut app = scripted(vec![first, step(0, Vec2::new(20.0, 20.0))], maps_dir("menu_script_c"));
    for _ in 0..60 {
        app.update();
    }
    assert_eq!(cursor(&app), Some(Vec2::new(10.0, 10.0)), "the second step waits");
    for _ in 0..700 {
        app.update();
    }
    assert_eq!(
        cursor(&app),
        Some(Vec2::new(20.0, 20.0)),
        "and goes once the screenshot is over"
    );
    let failures = &app.world().resource::<QaState>().failures;
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(failures[0].contains("sc_menu_script_"), "{failures:?}");
}

/// A script whose last steps come after a game's Quit ends there: back on the main menu the sim is at tick 0, short
/// of the exit tick from the game's ticks, and the run exits once the last step has applied.
#[test]
fn a_script_that_ends_on_the_main_menu_after_a_quit_exits() {
    let dir = maps_dir("menu_script_d");
    let custom = MainMenuLayout::of(SIZE).button(MainMenuButton::CustomGame).center();
    let quit = Vec2::new(640.0, 352.8);
    let marker = Vec2::new(5.0, 5.0);
    let mut menu = step(4, SIZE / 2.0);
    menu.tap = vec![ScriptButton::Key(KeyCode::F10)];
    let script = vec![
        click(0, custom),
        click(0, Vec2::new(468.0, 230.0)),
        click(0, Vec2::new(899.0, 640.0)),
        menu,
        click(4, quit),
        step(0, marker),
    ];
    let mut config = AppConfig::main_menu();
    config.display = DisplayMode::Headless;
    config.qa = QaConfig {
        input_script: script,
        // As the command line sets them without `--exit-at-tick`.
        exit_at_tick: Some(4),
        exit_after_script: true,
        ..Default::default()
    };
    let mut app = build_app(config);
    app.insert_resource(CustomGameMaps(dir.clone()));
    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
    app.finish();
    app.cleanup();
    let mut played = false;
    let mut exit = None;
    for _ in 0..600 {
        app.update();
        played |= screen(&app) == AppScreen::InGame;
        exit = app.should_exit();
        if exit.is_some() {
            break;
        }
    }
    assert!(played, "the script started a game");
    assert_eq!(screen(&app), AppScreen::MainMenu, "Quit went back to the main menu");
    assert_eq!(cursor(&app), Some(marker), "the last step applied");
    assert_eq!(app.world().resource::<SimRes>().tick(), 0);
    assert_eq!(exit, Some(AppExit::Success), "and the run exits there");
    std::fs::remove_dir_all(&dir).unwrap();
}
