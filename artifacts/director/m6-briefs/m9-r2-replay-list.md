# Task M9-R2: the replay list, and watching a replay from it (design changes 0570, 0575)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.**

## Your first command
Your worktree starts at origin/master (M9-R1b merged: every game saved as a replay, with its info). Seed your build cache, then build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ae5890b85878c0963/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design
`core/game_flow.md`: `> Main Menu` (its Load Replay button), `> Replays > Load Replay` (all: the saved replays newest first; each row its date and time, the map, the two players with their names and factions, the result, a game left early showing the leaver's Defeat; picking one opens it in the replay viewer; Back returns to the main menu) and, in `> Replays > Replay viewer`, only its last bullet: **Leaving** the viewer returns to the main menu.

## As built
- **Screens:** `crate::front_end::AppScreen` (`MainMenu`, `CustomGame`, `ReplayList`, `InGame`, `ReplayViewer`, `Editor`); `front_end/main_menu.rs` (`MainMenuButton`; Load Replay shown unavailable today: the `matches!` near line 55, and the press handler near line 180); `front_end/custom_game.rs` as the model of a screen (spawned on enter, despawned on exit, its tests); U1's widgets in `front_end/widgets.rs` (`MenuButton`, `SelectList`, `ListRow::new`/`ListRow::unavailable`, `WidgetEvent`).
- **Starting and ending:** `front_end/launch.rs`: `start_game(world, launch)` (ends what ran, replaces the sim, resets inputs, camera and views, enters `InGame`) and `end_game`.
- **Playback today** only starts with the app: `AppConfig::playback(replay, file)` (`lib.rs`: `playback: Some(PlaybackSource { file, replay })`, `start: AppScreen::ReplayViewer`) and `PlaybackPlugin` (`replay/playback.rs`: `Playback`, its systems). It has no way out (the playtest menu is only for launched games).
- **Saved replays (M9-R1b):** in `crate::replay`: `REPLAYS_DIR` (`replays/`), file names `YYYY-MM-DD HH-MM-SS[_n].json`; `read_info(&Path) -> Result<Option<ReplayInfo>, String>` reads only the info line (never the inputs, never runs it); `Ok(None)` for a replay saved before the info existed; `load_replay(&Path)` loads it whole. `sc_sim::ReplayInfo`: `started` (local date and time text), `map`, `players[]` (`name`, `faction`, computer `profile`, `result: Option<GameResult>`: Victory, Defeat, Draw; no `Display`), `end_tick`. The folder games are saved to: the `MenuRecordings` resource (from `AppConfig::menu_recordings`; `None` in tests).

## Goal
1. **Load Replay** available on the main menu, entering `AppScreen::ReplayList`.
2. **The list** (`front_end/replay_list.rs`, a screen as Custom Game is): the replays in the folder games are saved to (tests give a temporary folder), each read with `read_info` (never `load_replay` for the list), newest first (by `started`, else by the file name; both sort as text). A row: its date and time, the map, each player's name and faction, each player's result (none shown for a replay with no result). A replay with no info: its date and time from the file name, still pickable. A file whose info can't be read: an unavailable row with its reason. No replays: a line saying so. **Back** returns to the main menu. The row's exact wording and layout are yours (readable at 1280×720; a long list scrolls).
3. **Picking a row** loads it (`load_replay`) and starts its playback at once (`start_playback`, beside `start_game`: doing at runtime what `AppConfig::playback` and `PlaybackPlugin` do at startup, ending what ran before), entering `AppScreen::ReplayViewer` with today's view of a replay. A replay that fails to load: the error on the list, which stays.
4. **Leave:** a Leave button in the viewer (U1's `MenuButton`, in a corner clear of the HUD) ends the playback (no sim stepping after) and returns to the main menu; a replay opened with `--replay` gets it too. The viewer's other controls (vision, speed, the progress bar, its hiding, the end-of-replay banner) are M9-R3's.
5. `--replay`, `--game`, the QA flags and recording keep what they do.

## Tests
Beside the front end's tests (`crates/game/tests/front_end*` or where Custom Game's are):
- the list from a temporary folder of four files (two with info, one without, one unreadable): their order, each row's text, the unreadable one unavailable;
- picking a row plays that replay: its map in the sim, its ticks advancing, the state hash at a tick equal to `Replay::run_checked`'s;
- Leave returns to the main menu, the playback ended (the tick doesn't advance), and another replay can then be picked; Back returns to the main menu;
- `--replay`'s Leave reaches the main menu;
- **The docs:** where the front end's screens are described (grep `docs/architecture` for "Custom Game"): the list, the pick, Leave.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs` (if the playtest docs must change, re-bless with `UPDATE_DOCS=1` and revert `docs/playtest/placeholders.md`, which must not change). Not the seed sweep or `ai_games`.

## Running beside you
- **The M8 phases** (the Psion's mechanics: all of `crates/sim`; the client's `viewer_events.rs`, `command_ui/`, `hud/`, `combat_effects/`, `kinds/colonists/`). Keep out of those; you need nothing in `crates/sim`.

## Commit
One commit, `M9-R2: the replay list, and watching a replay from it (0570, 0575)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The viewer's controls** (M9-R3) and **seeking** (M9-R4a). Replay management (deleting, renaming): later, per the design.
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the list (its source folder, order, rows, the no-info and unreadable cases); `start_playback` and what it resets; Leave; the tests and checks; anything left. Then **Handoff**, at most 5 lines, for M9-R3 (where the viewer's UI goes, how playback is started and ended, what Leave does).
