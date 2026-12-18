//! Every game started from the Custom Game screen is saved as a replay, named by its date and time, with its info
//! (`core/game_flow.md > Replays > Saving`; `space_crystals::replay`): left at Quit or Restart, or played to its end.

use std::path::{Path, PathBuf};

use sc_ai::Profile;
use sc_sim::{Command, DebugCommand, Faction, FactionChoice, GameResult, ObjectId, PlayerCommand};
use space_crystals::ai_players::AiSlot;
use space_crystals::front_end::custom_game::{CustomGameMaps, build_launch, scan_maps};
use space_crystals::front_end::launch::{Launch, quit_to_menu, start_game};
use space_crystals::replay::{RecordingNames, load_replay, read_info, saved_path};

use super::restart::{sim, temp_dir};
use super::*;

/// The files of `dir`, by name.
fn files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    files.sort();
    files
}

/// Starts in `app` the game the Custom Game screen builds for the first playable shipped map, Player 1 as GDO against
/// a passive computer as Cults, recording into `dir`.
fn start_custom_game(app: &mut App, dir: &Path) {
    let choice = scan_maps(&CustomGameMaps::default().0)
        .into_iter()
        .find(|c| c.map.is_some())
        .expect("a playable map");
    let factions = [
        FactionChoice::Faction(Faction::Gdo),
        FactionChoice::Faction(Faction::Cults),
    ];
    let launch = build_launch(&choice, factions, Profile::Passive, 7, Some(dir)).unwrap();
    start_game(app.world_mut(), launch);
    app.update();
}

/// Starts [`duel`] in `app` against a passive computer, with debug commands, recording into `dir` as the menus' games do.
fn start_duel(app: &mut App, dir: &Path) {
    let launch = Launch {
        scenario: duel().scenario,
        player: P1,
        ai: vec![AiSlot {
            player: P2,
            profile: Profile::Passive,
        }],
        combat: Vec::new(),
        recording: Some((dir.to_path_buf(), RecordingNames::Saved)),
        restarts: 0,
    };
    start_game(app.world_mut(), launch);
    app.update();
}

/// Whether the file is named `2026-12-12 14-30-05.json`, with a number after the time or not.
fn is_dated(path: &Path) -> bool {
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    let stem = name.strip_suffix(".json").unwrap();
    let stem = stem.split('_').next().unwrap();
    let shape = "dddd-dd-dd dd-dd-dd";
    stem.len() == shape.len()
        && stem.chars().zip(shape.chars()).all(|(c, s)| match s {
            'd' => c.is_ascii_digit(),
            other => c == other,
        })
}

fn remove(player: PlayerId, id: u32) -> PlayerCommand {
    PlayerCommand {
        player,
        command: Command::Debug(DebugCommand::Remove { id: ObjectId(id) }),
    }
}

/// Quit at tick 30: one file named by the date and time, its info holding the map, both players with their names
/// and factions, the leaver's Defeat, the computer's Victory, and the leave's tick.
#[test]
fn a_game_left_is_saved_with_its_info() {
    let dir = temp_dir("saved_quit");
    let mut app = headless(duel());
    start_custom_game(&mut app, &dir);
    run_until(&mut app, 30);
    quit_to_menu(app.world_mut());
    let saved = files(&dir);
    assert_eq!(saved.len(), 1);
    assert!(is_dated(&saved[0]), "{saved:?}");
    let info = read_info(&saved[0]).unwrap().expect("info");
    let replay = load_replay(&saved[0]).unwrap();
    assert_eq!(replay.info.as_ref(), Some(&info));
    let config = &replay.scenario.setup.config;
    assert!(
        config.start_explored && config.start_jitter,
        "a Custom Game starts with the map explored and the start jitter"
    );
    assert_eq!(info.end_tick, replay.end_tick());
    assert_eq!(info.end_tick, 31, "the leave's tick");
    assert_eq!(info.map, replay.scenario.name());
    let [one, two] = &info.players[..] else {
        panic!("two players")
    };
    assert_eq!(
        (one.name.as_str(), one.faction, one.computer.as_deref()),
        ("Player 1", Faction::Gdo, None)
    );
    assert_eq!(two.name, format!("Player 2 (computer \"{}\")", Profile::Passive.name()));
    assert_eq!(
        (two.faction, two.computer.as_deref()),
        (Faction::Cults, Some(Profile::Passive.name()))
    );
    assert_eq!(
        (one.result, two.result),
        (Some(GameResult::Defeat), Some(GameResult::Victory))
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Restart: the first game's replay is saved, left, and the new game records into a file of its own.
#[test]
fn a_restarted_game_records_into_its_own_file() {
    let dir = temp_dir("saved_restart");
    let mut app = headless(duel());
    start_custom_game(&mut app, &dir);
    run_until(&mut app, 30);
    f10(&mut app);
    click(&mut app, MenuButton::Restart);
    assert!(sim(&app).config().start_jitter, "a restart keeps the launch's options");
    run_until(&mut app, 10);
    quit_to_menu(app.world_mut());
    let saved = files(&dir);
    assert_eq!(saved.len(), 2, "{saved:?}");
    let mut ends: Vec<_> = saved.iter().map(|p| read_info(p).unwrap().unwrap().end_tick).collect();
    ends.sort();
    assert!(
        ends[0] < 30 && ends[1] >= 31,
        "{ends:?}: the new game is shorter than the first"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A game played to its end: the result comes from its outcome, whose tick the replay ends at; a draw is a draw for
/// both.
#[test]
fn a_game_played_to_its_end_has_its_result() {
    for (name, removed, results) in [
        ("victory", vec![2], [GameResult::Victory, GameResult::Defeat]),
        ("draw", vec![1, 2], [GameResult::Draw, GameResult::Draw]),
    ] {
        let dir = temp_dir(&format!("saved_end_{name}"));
        let mut app = headless(duel());
        start_duel(&mut app, &dir);
        run_until(&mut app, 5);
        for id in removed {
            app.world_mut().resource_mut::<PendingCommands>().0.push(remove(P1, id));
        }
        updates(&mut app, 3);
        let end = sim(&app).outcome().cloned().expect("the game is over");
        quit_to_menu(app.world_mut());
        let saved = files(&dir);
        assert_eq!(saved.len(), 1);
        let info = read_info(&saved[0]).unwrap().unwrap();
        assert_eq!(info.end_tick, end.tick);
        let shown: Vec<_> = info.players.iter().map(|p| p.result).collect();
        assert_eq!(shown, results.map(Some), "{name}");
        assert_eq!(info.players[1].computer.as_deref(), Some(Profile::Passive.name()));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

/// Two games started in the same second: the second is named with `_2`.
#[test]
fn a_collision_is_numbered() {
    let dir = temp_dir("saved_collision");
    std::fs::create_dir_all(&dir).unwrap();
    let started = "2026-12-12 14:30:05";
    let first = saved_path(&dir, started);
    assert_eq!(first, dir.join("2026-12-12 14-30-05.json"));
    std::fs::write(&first, "").unwrap();
    let second = saved_path(&dir, started);
    assert_eq!(second, dir.join("2026-12-12 14-30-05_2.json"));
    std::fs::write(&second, "").unwrap();
    assert_eq!(saved_path(&dir, started), dir.join("2026-12-12 14-30-05_3.json"));
    std::fs::remove_dir_all(&dir).unwrap();

    // Two games started back to back, in the same second or not: both saved, in files of their own.
    let mut app = headless(duel());
    start_duel(&mut app, &dir);
    start_duel(&mut app, &dir);
    quit_to_menu(app.world_mut());
    let saved = files(&dir);
    assert_eq!(saved.len(), 2, "{saved:?}");
    assert!(saved.iter().all(|p| is_dated(p)));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A replay saved before the info existed loads and plays; its info is none.
#[test]
fn a_replay_without_info_loads() {
    let dir = temp_dir("saved_no_info");
    let mut app = headless(duel());
    start_duel(&mut app, &dir);
    run_until(&mut app, 10);
    quit_to_menu(app.world_mut());
    let path = files(&dir).remove(0);
    let mut replay = load_replay(&path).unwrap();
    let with_info = replay.run_checked().expect("the checkpoints match");
    replay.info = None;
    space_crystals::replay::save_replay(&path, &replay).unwrap();
    assert_eq!(read_info(&path).unwrap(), None);
    let loaded = load_replay(&path).unwrap();
    assert_eq!(loaded.info, None);
    assert_eq!(loaded.run_checked().unwrap().state_hash(), with_info.state_hash());
    std::fs::remove_dir_all(&dir).unwrap();
}
