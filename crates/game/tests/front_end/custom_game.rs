//! The Custom Game screen (`front_end/custom_game.rs`), clicked from the main menu through the virtual mouse, over a
//! folder of two test maps: one that can be played and one that fails validation.

use std::path::PathBuf;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use sc_sim::{Faction, PlayerId, TilePos, scenarios};
use space_crystals::ai_players::AiPlayers;
use space_crystals::front_end::AppScreen;
use space_crystals::front_end::custom_game::{CustomGameMaps, CustomGameWidget};
use space_crystals::front_end::launch::{Launch, quit_to_menu, start_game};
use space_crystals::front_end::main_menu::{MainMenuButton, MainMenuLayout};
use space_crystals::front_end::widgets::{Dropdown, MenuButton, SelectList, WidgetBox};
use space_crystals::input::InjectedInput;
use space_crystals::platform::{DisplayMode, SurfaceSize};
use space_crystals::sim_driver::SimRes;
use space_crystals::{AppConfig, build_app};

/// A folder with `a_good.json` (two slots) and `b_bad.json` (a start position off its map).
pub(super) fn maps_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("sc_custom_game_{tag}_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut good = scenarios::dev_skirmish_map();
    good.name = "Good".into();
    good.description = "A map that plays.".into();
    std::fs::write(dir.join("a_good.json"), serde_json::to_string(&good).unwrap()).unwrap();
    let mut bad = scenarios::dev_skirmish_map();
    bad.name = "Bad".into();
    bad.slots[1].start = TilePos::new(500, 500);
    std::fs::write(dir.join("b_bad.json"), serde_json::to_string(&bad).unwrap()).unwrap();
    dir
}

/// A headless app at the main menu, its map folder `dir`.
pub(super) fn menu(dir: PathBuf) -> App {
    let mut config = AppConfig::main_menu();
    config.display = DisplayMode::Headless;
    let mut app = build_app(config);
    app.insert_resource(CustomGameMaps(dir));
    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn screen(app: &App) -> AppScreen {
    *app.world().resource::<State<AppScreen>>().get()
}

fn click_at(app: &mut App, at: Vec2) {
    let mut input = app.world_mut().resource_mut::<InjectedInput>();
    input.cursor = Some(at);
    input.mouse.press(MouseButton::Left);
    input.mouse.release(MouseButton::Left);
    app.update();
}

fn part(app: &mut App, which: CustomGameWidget) -> (Entity, WidgetBox) {
    let world = app.world_mut();
    let mut q = world.query::<(Entity, &CustomGameWidget, &WidgetBox)>();
    q.iter(world)
        .find(|(_, p, _)| **p == which)
        .map(|(e, _, b)| (e, *b))
        .unwrap_or_else(|| panic!("no {which:?}"))
}

pub(super) fn click_part(app: &mut App, which: CustomGameWidget) {
    let (_, b) = part(app, which);
    let at = b.rect(app.world().resource::<SurfaceSize>().logical()).center();
    click_at(app, at);
}

/// The main menu's Custom Game, clicked.
pub(super) fn open_custom_game(app: &mut App) {
    let size = app.world().resource::<SurfaceSize>().logical();
    let at = MainMenuLayout::of(size).button(MainMenuButton::CustomGame).center();
    click_at(app, at);
    app.update();
    assert_eq!(screen(app), AppScreen::CustomGame);
}

/// Clicks row `i` of the map list.
pub(super) fn click_row(app: &mut App, i: usize) {
    let (_, b) = part(app, CustomGameWidget::MapList);
    let size = app.world().resource::<SurfaceSize>().logical();
    let top = b.rect(size).min;
    let rh = size.y * 0.04;
    click_at(app, top + Vec2::new(10.0, (i as f32 + 0.5) * rh));
}

fn selected_map(app: &mut App) -> Option<usize> {
    let (e, _) = part(app, CustomGameWidget::MapList);
    app.world().get::<SelectList>(e).unwrap().selected
}

fn start_enabled(app: &mut App) -> bool {
    let (e, _) = part(app, CustomGameWidget::Start);
    app.world().get::<MenuButton>(e).unwrap().enabled
}

fn texts(app: &mut App, which: CustomGameWidget) -> String {
    let world = app.world_mut();
    let mut q = world.query::<(&CustomGameWidget, &Text)>();
    q.iter(world)
        .find(|(p, _)| **p == which)
        .map(|(_, t)| t.0.clone())
        .unwrap_or_default()
}

fn set_dropdown(app: &mut App, which: CustomGameWidget, selected: usize) {
    let (e, _) = part(app, which);
    app.world_mut().get_mut::<Dropdown>(e).unwrap().selected = selected;
    app.update();
}

/// Start with Random factions reaches the game with each Random resolved, distinct slots and the chosen profile; Quit
/// returns to the main menu and a second Start from there works.
#[test]
fn start_with_random_factions_plays_and_quit_returns_to_the_menu() {
    let mut app = menu(maps_dir("start"));
    open_custom_game(&mut app);
    // Random for both players, the "passive" profile.
    set_dropdown(&mut app, CustomGameWidget::Player1Faction, 4);
    set_dropdown(&mut app, CustomGameWidget::Player2Faction, 4);
    set_dropdown(&mut app, CustomGameWidget::Profile, 2);
    click_row(&mut app, 0);
    assert!(start_enabled(&mut app));
    click_part(&mut app, CustomGameWidget::Start);
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(screen(&app), AppScreen::InGame);
    assert!(app.world().resource::<SimRes>().tick() >= 1, "the game runs");
    let launch = app.world().resource::<Launch>().clone();
    let players = &launch.scenario.setup.players;
    assert_eq!(players.len(), 2);
    assert_ne!(players[0].slot, players[1].slot, "distinct start positions");
    assert!(
        players.iter().all(|p| Faction::ALL.contains(&p.faction)),
        "each Random resolved"
    );
    assert_eq!(players[0].name, "Player 1");
    assert_eq!(players[1].name, "Player 2 (computer \"passive\")");
    assert_eq!(launch.player, PlayerId(1));
    let ai = app.world().resource::<AiPlayers>().slots();
    assert_eq!(ai.len(), 1);
    assert_eq!(ai[0].player, PlayerId(2));
    assert_eq!(ai[0].profile.name(), "passive");

    // Restart plays the same rolled game.
    start_game(app.world_mut(), launch.clone());
    app.update();
    assert_eq!(app.world().resource::<Launch>().scenario.setup, launch.scenario.setup);

    quit_to_menu(app.world_mut());
    for _ in 0..2 {
        app.update();
    }
    assert_eq!(screen(&app), AppScreen::MainMenu);
    assert!(app.world().get_resource::<Launch>().is_none());
    open_custom_game(&mut app);
    click_row(&mut app, 0);
    click_part(&mut app, CustomGameWidget::Start);
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(screen(&app), AppScreen::InGame, "a second start works");
}

/// A fixed faction stays what was picked.
#[test]
fn a_picked_faction_is_kept() {
    let mut app = menu(maps_dir("faction"));
    open_custom_game(&mut app);
    set_dropdown(&mut app, CustomGameWidget::Player1Faction, 2);
    set_dropdown(&mut app, CustomGameWidget::Player2Faction, 3);
    click_row(&mut app, 0);
    click_part(&mut app, CustomGameWidget::Start);
    for _ in 0..3 {
        app.update();
    }
    let players = &app.world().resource::<Launch>().scenario.setup.players;
    assert_eq!(players[0].faction, Faction::Syndicate);
    assert_eq!(players[1].faction, Faction::Cults);
    assert_eq!(players[1].name, "Player 2 (computer \"standard\")");
}

/// Back returns to the main menu; Start is greyed with no map and does nothing.
#[test]
fn back_returns_and_start_needs_a_map() {
    let mut app = menu(maps_dir("back"));
    open_custom_game(&mut app);
    assert_eq!(selected_map(&mut app), None);
    assert!(!start_enabled(&mut app));
    click_part(&mut app, CustomGameWidget::Start);
    app.update();
    assert_eq!(screen(&app), AppScreen::CustomGame, "Start does nothing without a map");
    click_part(&mut app, CustomGameWidget::Back);
    app.update();
    assert_eq!(screen(&app), AppScreen::MainMenu);
}

/// A map that fails validation is greyed with its reason and can't be picked; the playable one shows its details.
#[test]
fn an_unplayable_map_is_greyed_and_can_not_be_picked() {
    let mut app = menu(maps_dir("bad"));
    open_custom_game(&mut app);
    let (list, _) = part(&mut app, CustomGameWidget::MapList);
    let rows = app.world().get::<SelectList>(list).unwrap().rows.clone();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].unavailable, None);
    let reason = rows[1].unavailable.clone().expect("the bad map is greyed");
    assert!(reason.contains("slot 2"), "{reason}");
    click_row(&mut app, 1);
    assert_eq!(selected_map(&mut app), None);
    assert!(!start_enabled(&mut app));
    click_row(&mut app, 0);
    assert_eq!(selected_map(&mut app), Some(0));
    app.update();
    assert_eq!(texts(&mut app, CustomGameWidget::Details), "Good\n\nA map that plays.");
}

/// The rows show the players' names, Player 2's with the profile its dropdown shows.
#[test]
fn the_rows_show_the_names_with_the_profile() {
    let mut app = menu(maps_dir("names"));
    open_custom_game(&mut app);
    assert_eq!(texts(&mut app, CustomGameWidget::Name(0)), "Player 1");
    assert_eq!(
        texts(&mut app, CustomGameWidget::Name(1)),
        "Player 2 (computer \"standard\")"
    );
    set_dropdown(&mut app, CustomGameWidget::Profile, 1);
    assert_eq!(
        texts(&mut app, CustomGameWidget::Name(1)),
        "Player 2 (computer \"rush\")"
    );
}
