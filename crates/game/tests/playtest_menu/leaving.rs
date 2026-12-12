//! Leaving a game is a defeat (`core/game_rules.md > End of Game`; `space_crystals::front_end::launch`): Quit and
//! Restart in a running game give the local player's leave and step it, so the recording ends with the leave and the
//! result, which its playback reproduces; once the game is over, they give none.

use sc_ai::Profile;
use sc_sim::{Command, Outcome, Replay};
use space_crystals::ai_players::AiSlot;
use space_crystals::front_end::AppScreen;
use space_crystals::front_end::launch::quit_to_menu;
use space_crystals::replay::load_replay;

use super::restart::{sim, temp_dir};
use super::*;

/// [`duel`] against player 2's passive computer player, recorded to `record`.
fn against_the_computer(record: &std::path::Path) -> AppConfig {
    let mut config = duel();
    config.ai = vec![AiSlot {
        player: P2,
        profile: Profile::Passive,
    }];
    config.record = Some(record.to_path_buf());
    config
}

/// Whether the last tick of `replay` holds player 1's leave.
fn ends_with_the_leave(replay: &Replay) -> bool {
    (replay.inputs.last()).is_some_and(|t| t.commands.iter().any(|c| c.player == P1 && c.command == Command::Leave))
}

fn leaves(replay: &Replay) -> usize {
    (replay.inputs.iter().flat_map(|t| &t.commands))
        .filter(|c| c.command == Command::Leave)
        .count()
}

/// Quit at tick 30: the recording's last tick, 31, holds player 1's leave, and its game is over in it, the computer
/// the winner; the replay plays back to the same outcome and state, its checkpoints matching.
#[test]
fn quit_records_the_leave_and_the_computers_victory() {
    let dir = temp_dir("leave_quit");
    let path = dir.join("game.json");
    let mut app = headless(against_the_computer(&path));
    run_until(&mut app, 30);
    f10(&mut app);
    click(&mut app, MenuButton::Quit);
    assert_eq!(*app.world().resource::<State<AppScreen>>().get(), AppScreen::MainMenu);
    let replay = load_replay(&path).unwrap();
    assert_eq!(replay.end_tick(), 31, "the leave's tick");
    assert!(ends_with_the_leave(&replay));
    assert_eq!(leaves(&replay), 1);
    let played = replay.run_checked().expect("the checkpoints match");
    let outcome = Outcome {
        tick: 31,
        winners: vec![P2],
    };
    assert_eq!(played.outcome(), Some(&outcome), "Victory for the computer");
    assert_eq!(played.player(P1).unwrap().defeated_at, Some(31));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Restart at tick 30: the first game's recording ends the same way, and the new game starts from 0:00 and runs on.
#[test]
fn restart_records_the_leave_and_starts_the_new_game() {
    let dir = temp_dir("leave_restart");
    let path = dir.join("game.json");
    let mut app = headless(against_the_computer(&path));
    run_until(&mut app, 30);
    f10(&mut app);
    click(&mut app, MenuButton::Restart);
    assert!(tick(&app) <= 1, "from 0:00");
    let replay = load_replay(&path).unwrap();
    assert_eq!(replay.end_tick(), 31);
    assert!(ends_with_the_leave(&replay));
    let played = replay.run_checked().unwrap();
    assert_eq!(played.outcome().map(|o| o.winners.clone()), Some(vec![P2]));
    run_until(&mut app, 40);
    assert_eq!(sim(&app).outcome(), None, "the new game runs on");
    assert!(sim(&app).player(P1).unwrap().defeated_at.is_none());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Quit after the game ended (player 2's Generator removed) adds no leave: the recording ends at the game's end.
#[test]
fn quit_after_the_end_adds_no_leave() {
    let dir = temp_dir("leave_after_end");
    let path = dir.join("game.json");
    let mut app = headless(against_the_computer(&path));
    run_until(&mut app, 5);
    let remove = PlayerCommand {
        player: P1,
        command: Command::Debug(sc_sim::DebugCommand::Remove { id: ObjectId(2) }),
    };
    app.world_mut().resource_mut::<PendingCommands>().0.push(remove);
    updates(&mut app, 3);
    let end = sim(&app).outcome().cloned().expect("the game is over");
    quit_to_menu(app.world_mut());
    let replay = load_replay(&path).unwrap();
    assert_eq!(replay.end_tick(), end.tick);
    assert_eq!(leaves(&replay), 0);
    assert_eq!(replay.run_checked().unwrap().outcome(), Some(&end));
    std::fs::remove_dir_all(&dir).unwrap();
}
