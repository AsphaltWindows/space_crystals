//! The replay list (`front_end/replay_list.rs`), opened from the main menu over a temporary folder of replays, and
//! the replay viewer's Leave (`front_end/replay_viewer.rs`), through the virtual mouse.

use std::path::{Path, PathBuf};

use bevy::picking::Pickable;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use sc_sim::testing::ScenarioBuilder;
use sc_sim::{
    Faction, GameResult, ObjectKind, PlayerId, Replay, ReplayInfo, ReplayPlayer, SpawnAt, TICKS_PER_SECOND, TickInputs,
    TilePos,
};
use space_crystals::front_end::AppScreen;
use space_crystals::front_end::custom_game::MenuRecordings;
use space_crystals::front_end::main_menu::{MainMenuButton, MainMenuLayout};
use space_crystals::front_end::replay_list::{LIST_BOX, ROW_VH, ReplayListWidget};
use space_crystals::front_end::replay_viewer::ReplayViewerButton;
use space_crystals::front_end::widgets::{ListRow, SelectList, WidgetBox};
use space_crystals::input::{ActionState, InjectedInput, MapClick, SelectionBox};
use space_crystals::platform::{DisplayMode, SurfaceSize};
use space_crystals::replay::{Playback, load_replay, save_replay};
use space_crystals::sim_driver::{LoadedScenario, SimRes};
use space_crystals::{AppConfig, build_app};

/// The last tick of the test replays.
const END: u32 = 40;

/// A replay of `units` Peacekeepers of player 1 facing a Guard of player 2, `END` ticks of no commands, with `info`.
fn replay(units: i32, info: Option<ReplayInfo>) -> Replay {
    let mut builder = ScenarioBuilder::new(&"................\n".repeat(10));
    for i in 0..units {
        let at = TilePos::new(2 + i, 4).center();
        builder = builder.spawn(ObjectKind::Peacekeeper, Some(PlayerId(1)), SpawnAt::Point(at));
    }
    let scenario = builder
        .spawn(
            ObjectKind::Guard,
            Some(PlayerId(2)),
            SpawnAt::Point(TilePos::new(13, 5).center()),
        )
        .build();
    let mut replay = Replay::new(scenario);
    let mut sim = replay.start();
    replay.record_checked(None, &sim);
    while sim.tick() < END {
        let inputs = TickInputs::default();
        sim.step(&inputs);
        replay.record_checked(Some(inputs), &sim);
    }
    replay.checkpoint(&sim);
    replay.info = info;
    replay
}

fn player(name: &str, faction: Faction, result: Option<GameResult>) -> ReplayPlayer {
    ReplayPlayer {
        name: name.into(),
        faction,
        computer: None,
        result,
    }
}

/// A fresh folder of test `test`'s own with four replay files: two with info (one of them with results), one saved
/// before the info existed, one whose info can't be read. Returns it and the replays, newest first.
fn replays_dir(test: &str) -> (PathBuf, Vec<Replay>) {
    let dir = std::env::temp_dir().join(format!("sc_replay_list_{test}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let ended = ReplayInfo {
        started: "2026-12-10 09:00:00".into(),
        map: "Alpha".into(),
        players: vec![
            player("Player 1", Faction::Gdo, Some(GameResult::Defeat)),
            player(
                "Player 2 (computer \"passive\")",
                Faction::Cults,
                Some(GameResult::Victory),
            ),
        ],
        end_tick: END,
    };
    let unfinished = ReplayInfo {
        started: "2026-12-11 10:00:00".into(),
        map: "Beta".into(),
        players: vec![
            player("Player 1", Faction::Syndicate, None),
            player("Player 2", Faction::Colonists, None),
        ],
        end_tick: END,
    };
    let (a, b, c) = (replay(1, Some(ended)), replay(2, Some(unfinished)), replay(3, None));
    save_replay(&dir.join("2026-12-10 09-00-00.json"), &a).unwrap();
    save_replay(&dir.join("2026-12-11 10-00-00.json"), &b).unwrap();
    save_replay(&dir.join("2026-12-12 08-00-00.json"), &c).unwrap();
    std::fs::write(dir.join("2026-12-09 07-00-00.json"), "{\n  \"info\": {broken,\n}\n").unwrap();
    std::fs::write(dir.join("notes.txt"), "not a replay").unwrap();
    (dir, vec![c, b, a])
}

/// A headless app at the main menu, its games saved to `dir`.
fn menu(dir: &Path) -> App {
    let mut config = AppConfig::main_menu();
    config.display = DisplayMode::Headless;
    headless(config, Some(dir))
}

fn headless(config: AppConfig, dir: Option<&Path>) -> App {
    let mut app = build_app(config);
    app.insert_resource(MenuRecordings(dir.map(Path::to_path_buf)));
    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn screen(app: &App) -> AppScreen {
    *app.world().resource::<State<AppScreen>>().get()
}

fn tick(app: &App) -> u32 {
    app.world().resource::<SimRes>().tick()
}

fn surface(app: &App) -> Vec2 {
    app.world().resource::<SurfaceSize>().logical()
}

/// A click at `at` over the UI, then a frame for its effect.
fn click_at(app: &mut App, at: Vec2) {
    let mut input = app.world_mut().resource_mut::<InjectedInput>();
    input.cursor = Some(at);
    input.over_ui = true;
    input.mouse.press(MouseButton::Left);
    input.mouse.release(MouseButton::Left);
    app.update();
    app.world_mut().resource_mut::<InjectedInput>().over_ui = false;
    app.update();
}

fn open_list(app: &mut App) {
    let at = MainMenuLayout::of(surface(app))
        .button(MainMenuButton::LoadReplay)
        .center();
    click_at(app, at);
    assert_eq!(screen(app), AppScreen::ReplayList);
}

fn part(app: &mut App, which: ReplayListWidget) -> Option<Entity> {
    let world = app.world_mut();
    let mut q = world.query::<(Entity, &ReplayListWidget)>();
    q.iter(world).find(|(_, p)| **p == which).map(|(e, _)| e)
}

fn rows(app: &mut App) -> Vec<ListRow> {
    let list = part(app, ReplayListWidget::List).expect("a list");
    app.world().get::<SelectList>(list).unwrap().rows.clone()
}

fn text(app: &mut App, which: ReplayListWidget) -> String {
    let entity = part(app, which).unwrap_or_else(|| panic!("no {which:?}"));
    app.world().get::<Text>(entity).unwrap().0.clone()
}

fn click_row(app: &mut App, i: usize) {
    let size = surface(app);
    let top = LIST_BOX.rect(size).min;
    click_at(app, top + Vec2::new(10.0, (i as f32 + 0.5) * ROW_VH * size.y / 100.0));
}

fn click_leave(app: &mut App) {
    let size = surface(app);
    click_at(app, ReplayViewerButton::Leave.widget_box(size).rect(size).center());
    app.update();
}

/// The list shows the folder's replays newest first, each with its date and time, map, players and results; the one
/// without info by its file name's date and time, the unreadable one greyed with its reason. Back returns.
#[test]
fn the_list_shows_the_saved_replays_newest_first() {
    let (dir, _) = replays_dir("rows");
    let mut app = menu(&dir);
    open_list(&mut app);
    let rows = rows(&mut app);
    let texts: Vec<&str> = rows.iter().map(|r| r.text.as_str()).collect();
    assert_eq!(
        texts,
        [
            "2026-12-12 08:00:00\n(no details saved)",
            "2026-12-11 10:00:00   Beta\nPlayer 1 (Syndicate)   vs   Player 2 (Colonists)",
            "2026-12-10 09:00:00   Alpha\nPlayer 1 (GDO) Defeat   vs   Player 2 (computer \"passive\") (Cults) Victory",
            "2026-12-09 07:00:00",
        ]
    );
    assert!(rows[..3].iter().all(|r| r.unavailable.is_none()));
    let reason = rows[3].unavailable.as_deref().expect("the unreadable one is greyed");
    assert!(reason.starts_with("the replay's info can't be read"), "{reason}");

    // A click on the greyed row does nothing.
    click_row(&mut app, 3);
    assert_eq!(screen(&app), AppScreen::ReplayList);

    let back = part(&mut app, ReplayListWidget::Back).unwrap();
    let at = app.world().get::<WidgetBox>(back).unwrap().rect(surface(&app));
    click_at(&mut app, at.center());
    assert_eq!(screen(&app), AppScreen::MainMenu);
    let _ = std::fs::remove_dir_all(dir);
}

/// A replay recorded at another simulation rate than this version plays (`core/scale.md > SimulationFrame`) is
/// greyed with its details and the reason, naming both rates, and a click doesn't open it.
#[test]
fn a_replay_of_another_rate_is_greyed_with_the_reason() {
    let dir = std::env::temp_dir().join(format!("sc_replay_list_rate_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let info = ReplayInfo {
        started: "2026-12-13 11:00:00".into(),
        map: "Gamma".into(),
        players: vec![
            player("Player 1", Faction::Gdo, None),
            player("Player 2", Faction::Cults, None),
        ],
        end_tick: END,
    };
    let mut other = replay(1, Some(info));
    other.ticks_per_second = TICKS_PER_SECOND * 2;
    let path = dir.join("2026-12-13 11-00-00.json");
    save_replay(&path, &other).unwrap();
    let error = load_replay(&path).expect_err("refused");
    assert!(
        error.ends_with(&format!("this version plays {TICKS_PER_SECOND}")),
        "{error}"
    );

    let mut app = menu(&dir);
    open_list(&mut app);
    let rows = rows(&mut app);
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].text,
        "2026-12-13 11:00:00   Gamma\nPlayer 1 (GDO)   vs   Player 2 (Cults)"
    );
    assert_eq!(
        rows[0].unavailable.as_deref(),
        Some(
            format!(
                "Can't be played: recorded at {} frames a second; this version plays {TICKS_PER_SECOND}",
                TICKS_PER_SECOND * 2
            )
            .as_str()
        )
    );
    click_row(&mut app, 0);
    assert_eq!(screen(&app), AppScreen::ReplayList);
    let _ = std::fs::remove_dir_all(dir);
}

/// An empty folder: a line says so.
#[test]
fn no_replays_says_so() {
    let dir = std::env::temp_dir().join(format!("sc_replay_list_empty_{}", std::process::id()));
    let mut app = menu(&dir);
    open_list(&mut app);
    assert!(part(&mut app, ReplayListWidget::List).is_none());
    assert_eq!(text(&mut app, ReplayListWidget::Empty), "No replays saved yet.");
}

/// Picking a row plays that replay back to its end, as the sim plays it; Leave returns to the main menu with the
/// playback ended, and another replay can be picked from there. A replay that fails to load shows why.
#[test]
fn picking_a_row_plays_it_and_leave_returns_to_the_menu() {
    let (dir, replays) = replays_dir("pick");
    let mut app = menu(&dir);
    open_list(&mut app);
    click_row(&mut app, 1);
    assert_eq!(screen(&app), AppScreen::ReplayViewer);
    assert_eq!(app.world().resource::<LoadedScenario>().0, replays[1].scenario);
    let first = tick(&app);
    app.update();
    assert!(tick(&app) > first, "the ticks advance");
    while tick(&app) < END {
        app.update();
    }
    let expected = replays[1].run_checked().unwrap().state_hash();
    assert_eq!(app.world().resource::<SimRes>().state_hash(), expected);
    assert_eq!(app.world().resource::<Playback>().desync, None);

    click_leave(&mut app);
    assert_eq!(screen(&app), AppScreen::MainMenu);
    assert!(app.world().get_resource::<Playback>().is_none());
    let left = tick(&app);
    for _ in 0..5 {
        app.update();
    }
    assert_eq!(tick(&app), left, "the playback ended");

    open_list(&mut app);
    click_row(&mut app, 2);
    assert_eq!(screen(&app), AppScreen::ReplayViewer, "another replay can be picked");
    assert_eq!(app.world().resource::<LoadedScenario>().0, replays[2].scenario);
    click_leave(&mut app);
    assert_eq!(screen(&app), AppScreen::MainMenu);

    // A replay that can't be loaded: the error under the list, which stays.
    open_list(&mut app);
    std::fs::write(dir.join("2026-12-11 10-00-00.json"), "{\n  \"scenario\": 1\n}\n").unwrap();
    click_row(&mut app, 1);
    assert_eq!(screen(&app), AppScreen::ReplayList);
    let problem = text(&mut app, ReplayListWidget::Problem);
    assert!(problem.contains("is not a replay file"), "{problem}");
    let _ = std::fs::remove_dir_all(dir);
}

/// A replay opened from the command line (`--replay`) has Leave too, which reaches the main menu.
#[test]
fn a_command_line_replay_leaves_to_the_main_menu() {
    let mut config = AppConfig::playback(replay(1, None), PathBuf::from("test.json"));
    config.display = DisplayMode::Headless;
    let mut app = headless(config, None);
    app.update();
    assert_eq!(screen(&app), AppScreen::ReplayViewer);
    assert!(tick(&app) > 0, "it plays");
    click_leave(&mut app);
    assert_eq!(screen(&app), AppScreen::MainMenu);
    assert!(app.world().get_resource::<Playback>().is_none());
    assert_eq!(tick(&app), 0);
}

/// A click on Leave reaches only the button, not the map beneath it: the button covers the world view and takes the
/// mouse's UI picking, so the pointer is over the UI there (headless, the injected `over_ui` stands in for the
/// picking) and the world gets no click or box from it, as with the HUD's own buttons.
#[test]
fn a_click_on_leave_selects_nothing_beneath_it() {
    let mut config = AppConfig::playback(replay(1, None), PathBuf::from("test.json"));
    config.display = DisplayMode::Headless;
    let mut app = headless(config, None);
    let size = surface(&app);
    let at = ReplayViewerButton::Leave.widget_box(size).rect(size).center();
    app.world_mut().resource_mut::<InjectedInput>().cursor = Some(at);
    app.update();
    let pointer = app.world().resource::<ActionState>().pointer();
    assert!(pointer.view.is_some(), "the button lies over the world view");

    let world = app.world_mut();
    let pickable = *world
        .query::<(&Pickable, &ReplayViewerButton)>()
        .iter(world)
        .find(|(_, b)| **b == ReplayViewerButton::Leave)
        .expect("a Leave button")
        .0;
    assert!(pickable.should_block_lower && pickable.is_hoverable, "{pickable:?}");

    click_at(&mut app, at);
    assert_eq!(screen(&app), AppScreen::MainMenu);
    assert!(app.world().resource::<Messages<MapClick>>().is_empty(), "no map click");
    assert!(app.world().resource::<Messages<SelectionBox>>().is_empty(), "no box");
}
