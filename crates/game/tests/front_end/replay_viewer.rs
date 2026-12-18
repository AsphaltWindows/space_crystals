//! The replay viewer's controls (`core/game_flow.md > Replays > Replay viewer`), headless: the vision (full, or a
//! player's own sight), the speeds and the pause, the progress bar and its toggle, and the result at the end.

use std::path::PathBuf;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use sc_sim::testing::ScenarioBuilder;
use sc_sim::{Command, ObjectKind, PlayerCommand, PlayerId, Replay, SpawnAt, Tick, TickInputs, TilePos};
use space_crystals::fog::{FogAssets, FogLayer, FogOfWar, Sight, UNEXPLORED_ALPHA};
use space_crystals::front_end::AppScreen;
use space_crystals::front_end::replay_viewer::{
    CURRENT_BORDER, ProgressBarShown, ReplayProgress, ReplayProgressBar, ReplayProgressText, ReplayResult,
    ReplayResultBanner, ReplayResultText, ReplaySpeed, ReplayViewerButton, ReplayVision,
};
use space_crystals::front_end::widgets::MenuButton;
use space_crystals::input::InjectedInput;
use space_crystals::platform::{DisplayMode, SurfaceSize};
use space_crystals::replay::Playback;
use space_crystals::selection::Selectables;
use space_crystals::sim_driver::{LocalPlayer, Pace, SimControl, SimRes};
use space_crystals::{AppConfig, ClientMode, build_app};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

/// A replay of `len` ticks on a long map: a Peacekeeper of player 1 (object 1) at its west end, a Guard of player 2
/// (object 2) at its east end, far out of each other's sight; `leaves` are the players leaving and when. It ends at
/// `len`, or at the game's end.
fn replay(len: Tick, leaves: &[(Tick, PlayerId)]) -> Replay {
    let scenario = ScenarioBuilder::new(&format!("{}\n", ".".repeat(40)).repeat(10))
        .spawn(
            ObjectKind::Peacekeeper,
            Some(P1),
            SpawnAt::Point(TilePos::new(2, 4).center()),
        )
        .spawn(
            ObjectKind::Guard,
            Some(P2),
            SpawnAt::Point(TilePos::new(37, 5).center()),
        )
        .build();
    let mut replay = Replay::new(scenario);
    let mut sim = replay.start();
    replay.record_checked(None, &sim);
    while sim.tick() < len && sim.outcome().is_none() {
        let commands = leaves
            .iter()
            .filter(|(at, _)| *at == sim.tick())
            .map(|&(_, player)| PlayerCommand {
                player,
                command: Command::Leave,
            })
            .collect();
        let inputs = TickInputs { commands };
        sim.step(&inputs);
        replay.record_checked(Some(inputs), &sim);
    }
    replay.checkpoint(&sim);
    replay
}

/// A headless viewer playing `replay` back from the command line, a fixed step of real time per frame.
pub(super) fn viewer(replay: Replay) -> App {
    let mut config = AppConfig::playback(replay, PathBuf::from("test.json"));
    config.display = DisplayMode::Headless;
    let mut app = build_app(config);
    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
    app.finish();
    app.cleanup();
    app.update();
    app.update();
    assert_eq!(screen(&app), AppScreen::ReplayViewer);
    app
}

fn screen(app: &App) -> AppScreen {
    *app.world().resource::<State<AppScreen>>().get()
}

pub(super) fn tick(app: &App) -> Tick {
    app.world().resource::<SimRes>().tick()
}

pub(super) fn updates(app: &mut App, n: usize) {
    for _ in 0..n {
        app.update();
    }
}

/// A click on `button` over the UI, then a frame for its effect.
pub(super) fn click(app: &mut App, button: ReplayViewerButton) {
    let size = app.world().resource::<SurfaceSize>().logical();
    let mut input = app.world_mut().resource_mut::<InjectedInput>();
    input.cursor = Some(button.widget_box(size).rect(size).center());
    input.over_ui = true;
    input.mouse.press(MouseButton::Left);
    input.mouse.release(MouseButton::Left);
    app.update();
    app.world_mut().resource_mut::<InjectedInput>().over_ui = false;
    app.update();
}

/// The objects the local player can select, as the client decides it.
fn selectable(app: &App) -> Vec<u32> {
    let world = app.world();
    let sim = world.resource::<SimRes>();
    let fog = world.resource::<FogOfWar>().applies(*world.resource::<ClientMode>());
    let sight = Sight::new(sim, world.resource::<LocalPlayer>().0, fog);
    Selectables::new(sim, &sight, 1.0).iter().map(|o| o.id.0).collect()
}

/// The fog texture's alpha at tile (`x`, `y`).
fn fog_alpha(app: &App, x: u32, y: u32) -> u8 {
    let world = app.world();
    let image = world
        .resource::<Assets<Image>>()
        .get(&world.resource::<FogAssets>().texture)
        .unwrap();
    image.data.as_ref().unwrap()[((y * image.width() + x) * 4 + 3) as usize]
}

fn fog_layer_drawn(app: &mut App) -> bool {
    let world = app.world_mut();
    let mut query = world.query_filtered::<&Visibility, With<FogLayer>>();
    *query.single(world).unwrap() != Visibility::Hidden
}

pub(super) fn vision(app: &App) -> ReplayVision {
    let world = app.world();
    ReplayVision::shown(*world.resource::<FogOfWar>(), world.resource::<LocalPlayer>().0)
}

/// The buttons bordered as current.
fn current(app: &mut App) -> Vec<ReplayViewerButton> {
    let world = app.world_mut();
    let mut query = world.query::<(&ReplayViewerButton, &BorderColor)>();
    query
        .iter(world)
        .filter(|(_, border)| **border == BorderColor::all(CURRENT_BORDER))
        .map(|(button, _)| *button)
        .collect()
}

pub(super) fn single<C: Component, D: Component + Clone>(app: &mut App) -> D {
    let world = app.world_mut();
    let mut query = world.query_filtered::<&D, With<C>>();
    query.single(world).unwrap().clone()
}

/// A replay opens in full vision: no fog, both players' objects selectable. Player 1's view fogs what player 1
/// doesn't see, the Guard's end of the map, and player 2's the Peacekeeper's; each switch shows at once, mid-replay.
#[test]
fn the_vision_is_full_or_a_players_own() {
    let mut app = viewer(replay(400, &[]));
    assert_eq!(vision(&app), ReplayVision::Full);
    assert!(!fog_layer_drawn(&mut app));
    assert_eq!(selectable(&app), [1, 2]);
    assert!(current(&mut app).contains(&ReplayViewerButton::Vision(ReplayVision::Full)));

    updates(&mut app, 10);
    let before = tick(&app);
    click(&mut app, ReplayViewerButton::Vision(ReplayVision::Player(P1)));
    assert!(tick(&app) > before, "it plays on");
    assert_eq!(vision(&app), ReplayVision::Player(P1));
    assert!(fog_layer_drawn(&mut app));
    assert_eq!(selectable(&app), [1]);
    assert_eq!(fog_alpha(&app, 2, 4), 0, "player 1 sees its Peacekeeper");
    assert_eq!(fog_alpha(&app, 37, 5), (UNEXPLORED_ALPHA * 255.0).round() as u8);
    assert!(current(&mut app).contains(&ReplayViewerButton::Vision(ReplayVision::Player(P1))));

    click(&mut app, ReplayViewerButton::Vision(ReplayVision::Player(P2)));
    assert_eq!(vision(&app), ReplayVision::Player(P2));
    assert_eq!(selectable(&app), [2]);
    assert_eq!(fog_alpha(&app, 37, 5), 0, "player 2 sees its Guard");
    assert_eq!(fog_alpha(&app, 2, 4), (UNEXPLORED_ALPHA * 255.0).round() as u8);

    click(&mut app, ReplayViewerButton::Vision(ReplayVision::Full));
    assert_eq!(vision(&app), ReplayVision::Full);
    assert!(!fog_layer_drawn(&mut app));
    assert_eq!(selectable(&app), [1, 2]);
}

/// At 1280×720 the buttons are inside the surface and none overlaps another (a click on one must not reach a
/// neighbour).
#[test]
fn the_buttons_do_not_overlap() {
    let size = Vec2::new(1280.0, 720.0);
    let buttons: Vec<ReplayViewerButton> = [
        ReplayViewerButton::Leave,
        ReplayViewerButton::Pause,
        ReplayViewerButton::ToggleBar,
    ]
    .into_iter()
    .chain([ReplayVision::Full, ReplayVision::Player(P1), ReplayVision::Player(P2)].map(ReplayViewerButton::Vision))
    .chain(ReplaySpeed::ALL.map(ReplayViewerButton::Speed))
    .collect();
    let surface = Rect::from_corners(Vec2::ZERO, size);
    for (i, a) in buttons.iter().enumerate() {
        let ra = a.widget_box(size).rect(size);
        assert_eq!(surface.union(ra), surface, "{a:?} is inside the surface");
        for b in &buttons[i + 1..] {
            assert!(
                ra.intersect(b.widget_box(size).rect(size)).is_empty(),
                "{a:?} overlaps {b:?}"
            );
        }
    }
}

/// Each speed sets its pace: at a fixed step of real time per frame, `factor` ticks a frame. Pause stops the tick and
/// a speed resumes it; Leave gives the pace and the fog from before the playback back.
#[test]
fn the_speeds_and_the_pause() {
    let mut app = viewer(replay(400, &[]));
    assert!(current(&mut app).contains(&ReplayViewerButton::Speed(ReplaySpeed::Once)));
    for (speed, factor) in ReplaySpeed::ALL.into_iter().zip([0.5, 1.0, 2.0, 4.0]) {
        click(&mut app, ReplayViewerButton::Speed(speed));
        assert_eq!(*app.world().resource::<Pace>(), Pace::Scaled(factor));
        assert!(current(&mut app).contains(&ReplayViewerButton::Speed(speed)));
        let before = tick(&app);
        updates(&mut app, 8);
        let ticks = tick(&app) - before;
        let expected = (8.0 * factor) as u32;
        assert!(ticks.abs_diff(expected) <= 1, "{speed:?}: {ticks} ticks in 8 frames");
    }

    click(&mut app, ReplayViewerButton::Pause);
    assert!(app.world().resource::<SimControl>().paused);
    assert_eq!(
        current(&mut app),
        [
            ReplayViewerButton::Pause,
            ReplayViewerButton::Vision(ReplayVision::Full)
        ]
    );
    let paused_at = tick(&app);
    updates(&mut app, 8);
    assert_eq!(tick(&app), paused_at);
    click(&mut app, ReplayViewerButton::Speed(ReplaySpeed::Twice));
    assert!(!app.world().resource::<SimControl>().paused);
    assert!(tick(&app) > paused_at);

    click(&mut app, ReplayViewerButton::Leave);
    app.update();
    assert_eq!(screen(&app), AppScreen::MainMenu);
    assert_eq!(*app.world().resource::<Pace>(), Pace::Scaled(1.0));
    assert!(app.world().resource::<FogOfWar>().enabled);
}

/// The bar shows the share played and the game time against the length; its toggle hides and shows it.
#[test]
fn the_progress_bar_and_its_toggle() {
    let at = ReplayProgress::at(320, 800);
    assert_eq!(at.share, 0.4);
    assert_eq!(at.text(), "0:10 / 0:25");
    assert_eq!(ReplayProgress::at(1000, 800).share, 1.0);

    let mut app = viewer(replay(400, &[]));
    click(&mut app, ReplayViewerButton::Pause);
    let shown = ReplayProgress::at(tick(&app), 400).text();
    assert_eq!(single::<ReplayProgressText, Text>(&mut app).0, shown);
    assert_eq!(single::<ReplayProgressBar, Visibility>(&mut app), Visibility::Inherited);

    click(&mut app, ReplayViewerButton::ToggleBar);
    assert!(!app.world().resource::<ProgressBarShown>().0);
    assert_eq!(single::<ReplayProgressBar, Visibility>(&mut app), Visibility::Hidden);
    let label = {
        let world = app.world_mut();
        let mut query = world.query::<(&ReplayViewerButton, &MenuButton)>();
        let (_, button) = query
            .iter(world)
            .find(|(b, _)| **b == ReplayViewerButton::ToggleBar)
            .unwrap();
        button.label.clone()
    };
    assert_eq!(label, "Show bar");

    click(&mut app, ReplayViewerButton::ToggleBar);
    assert_eq!(single::<ReplayProgressBar, Visibility>(&mut app), Visibility::Inherited);
}

/// Plays `replay` to its end, at four times the game's speed.
fn play_to_end(replay: Replay) -> App {
    let end = replay.end_tick();
    let mut app = viewer(replay);
    click(&mut app, ReplayViewerButton::Speed(ReplaySpeed::FourTimes));
    for _ in 0..200 {
        if tick(&app) >= end {
            break;
        }
        app.update();
    }
    updates(&mut app, 3);
    assert_eq!(tick(&app), end, "it stops on the last tick");
    assert!(app.world().resource::<SimControl>().paused);
    assert_eq!(
        single::<ReplayResultBanner, Visibility>(&mut app),
        Visibility::Inherited
    );
    app
}

fn banner(app: &mut App) -> (String, String) {
    let world = app.world_mut();
    let mut query = world.query::<(&ReplayResultText, &Text)>();
    let mut title = String::new();
    let mut lines = String::new();
    for (part, text) in query.iter(world) {
        match part {
            ReplayResultText::Title => title.clone_from(&text.0),
            ReplayResultText::Lines => lines.clone_from(&text.0),
        }
    }
    (title, lines)
}

fn name(app: &App, player: PlayerId) -> String {
    app.world().resource::<SimRes>().player(player).unwrap().name.clone()
}

/// A game left early ends with the leaver's defeat: the playback stops on its last tick, the banner names the
/// winner, and the controls and Leave still work.
#[test]
fn the_end_names_the_winner_of_a_game_left_early() {
    let mut app = play_to_end(replay(400, &[(30, P1)]));
    assert!(tick(&app) < 400);
    let (title, lines) = banner(&mut app);
    assert_eq!(title, format!("{} wins", name(&app, P2)));
    assert!(lines.contains("Defeat, left the game"), "{lines}");
    assert!(lines.contains("Victory"), "{lines}");
    {
        let world = app.world();
        let playback = world.resource::<Playback>();
        let result = ReplayResult::of(world.resource::<SimRes>(), &playback.replay);
        assert_eq!(result.lines.join("\n"), lines);
    }

    click(&mut app, ReplayViewerButton::Vision(ReplayVision::Player(P2)));
    assert_eq!(vision(&app), ReplayVision::Player(P2));
    click(&mut app, ReplayViewerButton::Speed(ReplaySpeed::Half));
    assert_eq!(*app.world().resource::<Pace>(), Pace::Scaled(0.5));
    click(&mut app, ReplayViewerButton::Leave);
    app.update();
    assert_eq!(screen(&app), AppScreen::MainMenu);
}

/// Both players leaving in one tick is a draw; a recording that ends before the game did says so.
#[test]
fn the_end_of_a_draw_and_of_a_recording_cut_short() {
    let mut app = play_to_end(replay(400, &[(20, P1), (20, P2)]));
    let (title, lines) = banner(&mut app);
    assert_eq!(title, "Draw");
    assert_eq!(lines.matches("Draw, left the game").count(), 2, "{lines}");

    let mut app = play_to_end(replay(60, &[]));
    let (title, lines) = banner(&mut app);
    assert_eq!(title, "The recording ends before the game did");
    assert_eq!(lines.matches("Still playing").count(), 2, "{lines}");
}
