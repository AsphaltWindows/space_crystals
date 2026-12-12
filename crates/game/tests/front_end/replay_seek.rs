//! Seeking in a replay (`core/game_flow.md > Replays > Replay viewer`), headless: a click on the progress bar jumps
//! to the tick at its share of the bar, backward or forward, to the recorded game there; a long jump takes several
//! frames and a new click retargets it; what a jump keeps and what it clears; the end.

use std::time::Duration;

use bevy::prelude::*;
use sc_sim::testing::ScenarioBuilder;
use sc_sim::{
    Command, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, Replay, SpawnAt, Target, Tick, TickInputs,
    TilePos,
};
use space_crystals::combat_effects::CombatEffects;
use space_crystals::front_end::replay_viewer::{
    PROGRESS_BAR, ProgressBarShown, ReplayProgress, ReplayProgressText, ReplayResultBanner, ReplaySpeed,
    ReplayViewerButton, ReplayVision, tick_at,
};
use space_crystals::input::InjectedInput;
use space_crystals::platform::SurfaceSize;
use space_crystals::qa::QaState;
use space_crystals::replay::Playback;
use space_crystals::replay::seek::{KEEP_INTERVAL, SeekBudget};
use space_crystals::sim_driver::{Pace, RecordedInputs, SimControl, SimEventMessage, SimRes};
use space_crystals::viewer_events::ViewerEvents;

use super::replay_viewer::{click, single, tick, updates, viewer, vision};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// The test replay's length: 50 checkpoints' worth, so a tenth of the bar is a checkpoint's tick.
const END: Tick = 3200;

/// A replay of [`END`] ticks on a long map: player 1's Peacekeeper (object 1) walks from the west end at tick 10 to
/// player 2's Guard (object 2) near the east end, and they fight; each player has a second unit far from the fight
/// (objects 3 and 4), so the game goes on.
fn fight() -> Replay {
    let scenario = ScenarioBuilder::new(&format!("{}\n", ".".repeat(60)).repeat(10))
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
        .spawn(
            ObjectKind::Peacekeeper,
            Some(P1),
            SpawnAt::Point(TilePos::new(1, 9).center()),
        )
        .spawn(
            ObjectKind::Guard,
            Some(P2),
            SpawnAt::Point(TilePos::new(58, 9).center()),
        )
        .build();
    let mut replay = Replay::new(scenario);
    let mut sim = replay.start();
    replay.record_checked(None, &sim);
    while sim.tick() < END {
        let commands = if sim.tick() == 10 {
            vec![PlayerCommand {
                player: P1,
                command: Command::Order {
                    units: vec![ObjectId(1)],
                    kind: OrderKind::Move(Target::Point(TilePos::new(35, 5).center())),
                    queue: false,
                },
            }]
        } else {
            Vec::new()
        };
        let inputs = TickInputs { commands };
        sim.step(&inputs);
        replay.record_checked(Some(inputs), &sim);
    }
    assert!(sim.outcome().is_none());
    replay
}

/// The ticks of the event messages written, frame by frame.
#[derive(Resource, Default)]
struct Written(Vec<Tick>);

fn note_written(mut messages: MessageReader<SimEventMessage>, mut written: ResMut<Written>) {
    written.0.extend(messages.read().map(|m| m.tick));
}

/// A viewer of the fight, paused at its start, noting the event messages.
fn paused_viewer() -> App {
    let mut app = viewer(fight());
    app.init_resource::<Written>().add_systems(Update, note_written);
    click(&mut app, ReplayViewerButton::Pause);
    app
}

/// Where a click at `share` of the bar's width is, mid-height.
fn on_bar(app: &App, share: f32) -> Vec2 {
    let size = app.world().resource::<SurfaceSize>().logical();
    let bar = PROGRESS_BAR.rect(size);
    Vec2::new(bar.min.x + share * bar.width(), bar.center().y)
}

/// A press of Select at `share` of the bar, in one frame.
fn press_bar(app: &mut App, share: f32) {
    let at = on_bar(app, share);
    let mut input = app.world_mut().resource_mut::<InjectedInput>();
    input.cursor = Some(at);
    input.over_ui = true;
    input.mouse.press(MouseButton::Left);
    input.mouse.release(MouseButton::Left);
    app.update();
    app.world_mut().resource_mut::<InjectedInput>().over_ui = false;
}

fn seeking(app: &App) -> Option<(Tick, Tick)> {
    let seek = app.world().resource::<Playback>().seeking()?;
    Some((seek.tick(), seek.target))
}

/// Frames until the seek under way is done, then one more.
fn settle(app: &mut App) {
    for _ in 0..1000 {
        if seeking(app).is_none() {
            break;
        }
        app.update();
    }
    assert_eq!(seeking(app), None, "the seek ends");
    app.update();
}

/// A click at `share` of the bar, and the seek done.
fn seek(app: &mut App, share: f32) {
    press_bar(app, share);
    settle(app);
}

/// The tick a click at `share` of the bar jumps to.
fn target(app: &App, share: f32) -> Tick {
    let size = app.world().resource::<SurfaceSize>().logical();
    tick_at(PROGRESS_BAR.rect(size), on_bar(app, share).x, END)
}

/// The game shown is the recorded game at its tick: its state hash is the recording's checkpoint there.
fn assert_recorded(app: &App) {
    let world = app.world();
    let (sim, playback) = (world.resource::<SimRes>(), world.resource::<Playback>());
    let checkpoint = playback
        .replay
        .checkpoint_at(sim.tick())
        .expect("a checkpoint at the tick");
    assert_eq!(sim.state_hash(), checkpoint.hash, "tick {}", sim.tick());
    assert_eq!(playback.desync, None);
    let recorded = world.resource::<RecordedInputs>();
    assert_eq!(recorded.ticks, playback.replay.inputs[..sim.tick() as usize]);
}

fn paused(app: &App) -> bool {
    app.world().resource::<SimControl>().paused
}

/// A click's share of the bar times the replay's length, within the replay; the game reached, backward and forward,
/// several times in a row, is the recorded game there. The kept states are those passed.
#[test]
fn a_click_on_the_bar_jumps_to_its_share_of_the_replay() {
    let bar = Rect::new(100.0, 0.0, 300.0, 10.0);
    assert_eq!(tick_at(bar, 150.0, 400), 100);
    assert_eq!(tick_at(bar, 50.0, 400), 0);
    assert_eq!(tick_at(bar, 400.0, 400), 400);

    let mut app = paused_viewer();
    for (share, expected) in [
        (0.5, 1600),
        (0.9, 2880),
        (0.2, 640),
        (0.0, 0),
        (1.0, END),
        (0.7, 2240),
        (0.1, 320),
    ] {
        assert_eq!(target(&app, share), expected);
        seek(&mut app, share);
        assert_eq!(tick(&app), expected, "share {share}");
        assert_recorded(&app);
        assert!(paused(&app), "share {share}: still paused");
    }
    let kept: Vec<Tick> = app.world().resource::<Playback>().kept().ticks().collect();
    let expected: Vec<Tick> = (0..=END).step_by(KEEP_INTERVAL as usize).collect();
    assert_eq!(kept, expected);
}

/// A jump keeps the view, the pace, the pause and the bar's shown state; it clears the effects and the viewer events
/// of the fight before it, and writes no event message for the ticks it steps through.
#[test]
fn a_jump_keeps_the_view_and_clears_what_the_skipped_ticks_built() {
    let mut app = viewer(fight());
    app.init_resource::<Written>().add_systems(Update, note_written);
    click(&mut app, ReplayViewerButton::Vision(ReplayVision::Player(P1)));
    click(&mut app, ReplayViewerButton::Speed(ReplaySpeed::FourTimes));
    seek(&mut app, 0.1);
    let fighting = |app: &App| !app.world().resource::<CombatEffects>().tracers.is_empty();
    for _ in 0..500 {
        if fighting(&app) {
            break;
        }
        app.update();
    }
    assert!(fighting(&app), "the fight shows");
    let from = tick(&app);
    app.world_mut().resource_mut::<Written>().0.clear();
    seek(&mut app, 0.8);
    let to = target(&app, 0.8);
    assert!(tick(&app) >= to && !paused(&app), "it plays on from {to}");
    let written = app.world().resource::<Written>().0.clone();
    assert!(
        written.iter().all(|&t| t <= from + 8 || t > to),
        "no message from {from} to {to}: {written:?}"
    );
    assert_eq!(vision(&app), ReplayVision::Player(P1));
    assert_eq!(*app.world().resource::<Pace>(), Pace::Scaled(4.0));
    assert!(app.world().resource::<ProgressBarShown>().0);

    // The effects and the viewer events right after the jump, paused there.
    click(&mut app, ReplayViewerButton::Pause);
    seek(&mut app, 0.3);
    seek(&mut app, 0.1);
    let effects = app.world().resource::<CombatEffects>();
    assert!(effects.tracers.is_empty() && effects.deaths.is_empty() && effects.flights.is_empty());
    assert!(app.world().resource::<ViewerEvents>().is_empty());
    assert!(paused(&app));

    // A hidden bar takes no click.
    click(&mut app, ReplayViewerButton::ToggleBar);
    press_bar(&mut app, 0.5);
    assert_eq!(seeking(&app), None);
    assert_eq!(tick(&app), target(&app, 0.1));
}

/// With no time to spare, a seek steps a tick a frame: the game shown stands still meanwhile, the bar shows how far
/// the seek has got, and only the bar and Leave act; a new click retargets it, forward or backward.
#[test]
fn a_long_jump_takes_frames_and_a_new_click_retargets_it() {
    let mut app = paused_viewer();
    app.insert_resource(SeekBudget(Duration::ZERO));
    let start = tick(&app);
    press_bar(&mut app, 0.5);
    updates(&mut app, 10);
    let (at, to) = seeking(&app).expect("a seek under way");
    assert!((start + 10..=start + 11).contains(&at) && to == 1600, "{at} -> {to}");
    assert_eq!(tick(&app), start, "the game shown stands still");
    assert_eq!(
        single::<ReplayProgressText, Text>(&mut app).0,
        ReplayProgress::at(at, END).text()
    );
    click(&mut app, ReplayViewerButton::Speed(ReplaySpeed::FourTimes));
    assert_eq!(*app.world().resource::<Pace>(), Pace::Scaled(1.0));
    assert!(paused(&app));

    // Forward: the seek goes on toward the new target.
    press_bar(&mut app, 0.04);
    let (at, to) = seeking(&app).unwrap();
    assert!(at > start + 11 && to == 128, "{at} -> {to}");
    settle(&mut app);
    assert_eq!(tick(&app), 128);
    assert_recorded(&app);

    // Backward: from the kept state at tick 0.
    press_bar(&mut app, 0.5);
    updates(&mut app, 30);
    press_bar(&mut app, 0.02);
    let (at, to) = seeking(&app).unwrap();
    assert!(at <= 1 && to == 64, "{at} -> {to}");
    settle(&mut app);
    assert_eq!(tick(&app), 64);
    assert_recorded(&app);

    // A click on where the game is ends a seek under way.
    press_bar(&mut app, 0.5);
    updates(&mut app, 3);
    press_bar(&mut app, 0.02);
    assert_eq!(seeking(&app), None);
    assert_eq!(tick(&app), 64);
}

/// At the end, a jump back hides the result and the playback plays again; a jump to the end shows it.
#[test]
fn a_jump_back_from_the_end_plays_again() {
    let mut app = viewer(fight());
    seek(&mut app, 1.0);
    let banner = |app: &mut App| single::<ReplayResultBanner, Visibility>(app);
    assert_eq!(tick(&app), END);
    assert!(paused(&app), "the playback pauses at the end");
    assert_eq!(banner(&mut app), Visibility::Inherited);

    seek(&mut app, 0.5);
    assert_eq!(tick(&app), 1600);
    assert_eq!(banner(&mut app), Visibility::Hidden);
    assert!(paused(&app), "still paused");
    click(&mut app, ReplayViewerButton::Pause);
    assert!(!paused(&app), "Pause works again");
    assert!(tick(&app) > 1600);
    click(&mut app, ReplayViewerButton::Pause);
    click(&mut app, ReplayViewerButton::Speed(ReplaySpeed::Twice));
    assert!(!paused(&app), "so does a speed");

    seek(&mut app, 1.0);
    assert_eq!(banner(&mut app), Visibility::Inherited);
    assert_recorded(&app);
}

/// A corrupted checkpoint is reported when a jump passes it, once: the first desync stays.
#[test]
fn a_jump_reports_a_desync_it_passes() {
    let mut replay = fight();
    let at = replay.checkpoints.iter_mut().find(|c| c.tick == 1024).unwrap();
    at.hash ^= 1;
    let mut app = viewer(replay);
    click(&mut app, ReplayViewerButton::Pause);
    seek(&mut app, 0.5);
    let desync = |app: &App| app.world().resource::<Playback>().desync.map(|d| d.tick);
    assert_eq!(desync(&app), Some(1024));
    seek(&mut app, 0.1);
    seek(&mut app, 0.6);
    assert_eq!(desync(&app), Some(1024));
    let failures = &app.world().resource::<QaState>().failures;
    assert_eq!(failures.len(), 1, "{failures:?}");
}
