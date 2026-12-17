//! Quit returns to the main menu (`core/game_flow.md`; `core/game_rules.md > Playtest menu (temporary)`): the game's
//! replay written, the game torn down; and another game, on another map, starts from there as a fresh launch of it
//! does, nothing of the first one left (`space_crystals::front_end::launch`).

use sc_ai::Profile;
use space_crystals::ai_players::{AiPlayers, AiSlot};
use space_crystals::camera::CameraView;
use space_crystals::cli;
use space_crystals::fog::FogAssets;
use space_crystals::front_end::AppScreen;
use space_crystals::front_end::launch::{Launch, start_game};
use space_crystals::map_render::MapRenderAssets;
use space_crystals::replay::{Recorder, load_replay};
use space_crystals::selection::{ControlStates, Selection};

use super::restart::{shown, sim, temp_dir};
use super::*;

fn config(flags: &[&str]) -> AppConfig {
    let flags: Vec<String> = flags.iter().map(|f| f.to_string()).collect();
    cli::into_config(cli::parse(&flags).unwrap()).unwrap()
}

fn screen(app: &App) -> AppScreen {
    *app.world().resource::<State<AppScreen>>().get()
}

/// The launch of `config`'s game, as the command line launches it.
fn launch_of(config: &AppConfig) -> Launch {
    Launch {
        scenario: config.scenario.clone(),
        player: config.player,
        ai: config.ai.clone(),
        combat: Vec::new(),
        recording: config.record.clone().map(|path| (path, config.recording_names)),
        restarts: 0,
    }
}

/// F10, and the menu's Quit.
fn quit(app: &mut App) {
    f10(app);
    click(app, MenuButton::Quit);
}

/// Quit: the main menu shows and the app goes on; the menu is closed, the sim stands still on an empty map.
#[test]
fn quit_returns_to_the_main_menu() {
    let mut app = headless(duel());
    run_until(&mut app, 3);
    quit(&mut app);
    assert_eq!(exits(&app), [], "the app goes on");
    assert_eq!(screen(&app), AppScreen::MainMenu);
    assert_eq!(menu(&app), PlaytestMenu::Closed);
    assert!(!menu_shown(&mut app));
    assert!(!app.world().contains_resource::<Launch>(), "no game");
    updates(&mut app, 10);
    assert_eq!(tick(&app), 0, "no sim steps");
    assert!(sim(&app).objects().next().is_none(), "nothing of the game");
}

/// The brief's acceptance: game A, on the 30 × 12 structures map, recorded, with a selection; Quit to the main menu,
/// which gives the local player's leave and writes A's replay, ending with it; game B, on the 64 × 48 skirmish map, the
/// Syndicate against the GDO's computer player, started from there. B at tick 20 shows exactly what a fresh launch of B
/// shows at tick 20 (the sim, the local player, the camera clamped to B's map, no selection, the objects drawn, the
/// fog's and the minimap's images); the terrain's and the fog's meshes are B's map's; B's computer player is the only
/// one, and B records to its own file.
#[test]
fn another_game_on_another_map_starts_after_quit() {
    let dir = temp_dir("quit");
    let (first, second) = (dir.join("a.json"), dir.join("b.json"));
    let a = config(&["--scenario", "dev_structures", "--record", &first.display().to_string()]);
    let mut app = headless(a);
    run_until(&mut app, 30);
    let unit = sim(&app)
        .objects()
        .find(|o| o.owner == Some(P1))
        .map(|o| (o.id, o.kind))
        .unwrap();
    app.world_mut().resource_mut::<ControlStates>().of_mut(P1).selection = Selection::new([unit]);
    let at_quit = tick(&app);

    quit(&mut app);
    assert_eq!(screen(&app), AppScreen::MainMenu);
    for gone in [
        app.world().contains_resource::<Recorder>(),
        app.world().contains_resource::<AiPlayers>(),
        app.world().contains_resource::<Launch>(),
    ] {
        assert!(!gone, "the game's own resources go");
    }
    let replay = load_replay(&first).unwrap();
    let leave = at_quit + 1;
    assert_eq!(
        replay.end_tick(),
        leave,
        "A's replay, written at Quit, ends with the local player's leave"
    );
    let last = replay.inputs.last().unwrap();
    assert!(
        last.commands
            .iter()
            .any(|c| c.player == P1 && c.command == Command::Leave)
    );
    let played = replay.run_checked().expect("the checkpoints match");
    assert_eq!(
        played.player(P1).unwrap().defeated_at,
        Some(leave),
        "the leaver defeated"
    );
    updates(&mut app, 5);
    assert_eq!(
        screen(&app),
        AppScreen::MainMenu,
        "Quit's click opens nothing on the main menu beneath it"
    );

    let flags = ["--factions", "syndicate,gdo", "--ai", "2:passive"];
    let b = config(&[&flags[..], &["--record", &second.display().to_string()]].concat());
    start_game(app.world_mut(), launch_of(&b));
    app.update();
    assert_eq!(screen(&app), AppScreen::InGame);
    let mut fresh = headless(config(&[&flags[..], &["--no-record"]].concat()));
    for app in [&mut app, &mut fresh] {
        run_until(app, 20);
        app.world_mut().resource_mut::<CameraView>().center = Vec2::splat(1.0e6);
    }
    assert_eq!(shown(&mut app), shown(&mut fresh), "a fresh launch of B");
    assert_eq!(sim(&app).map(), sim(&fresh).map(), "B's map");
    assert_eq!((sim(&app).map().width(), sim(&app).map().height()), (64, 48));
    let meshes = |app: &App| {
        let assets = app.world().resource::<Assets<Mesh>>();
        let count = |handle: &Handle<Mesh>| assets.get(handle).map(|m| m.count_vertices());
        let world = app.world();
        (
            count(&world.resource::<MapRenderAssets>().terrain_mesh),
            count(&world.resource::<FogAssets>().mesh),
        )
    };
    assert_eq!(meshes(&app), meshes(&fresh), "the terrain and the fog of B's map");
    let slots = app.world().resource::<AiPlayers>().slots();
    let passive = AiSlot {
        player: P2,
        profile: Profile::Passive,
    };
    assert_eq!(slots, [passive], "B's computer player only");
    assert_eq!(app.world().resource::<Recorder>().path, second, "B's own recording");
    assert_eq!(
        load_replay(&first).unwrap().end_tick(),
        leave,
        "A's replay stays as it was"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
