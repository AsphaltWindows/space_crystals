# Task M9-R1b: every game saved as a replay, named by its date and time, with its info (design changes 0570, 0575)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then the M9 plan, `/home/iv/dev/space_crystals/artifacts/director/m9-plan.md`: the adoption note (item 3: the name and the time crate) and M9-R1. Don't read `ARCHITECTURE.md` whole (grep it) or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.**

## Your first command
Your worktree starts at origin/master (M9-R1a merged: leaving is a defeat). Seed your build cache, then build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ae562b6bab684b69f/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design
`core/game_flow.md > Replays > Saving` (every game saved, always: at its end, and when left early, the replay ending where it was left; named by the date and time, e.g. `2026-12-12 14-30-05`) and `> Load Replay` (what the list will show of each: its date and time, the map, the two players with their names and factions, the result; a game left early shows the leaver's Defeat), with `> Custom Game > Players` (the names: "Player 1", "Player 2 (computer "rush")").

## As built
- **The recording:** `crates/sim/src/replay.rs` (`sc_sim::Replay`, the file format); the client's recorder (`crates/game/src/replay.rs`, `replay/record.rs`, `Recorder::close`); `Launch.recording: Option<(PathBuf, RecordingNames)>` (`front_end/launch.rs`); a game started from the Custom Game screen records nothing today (`custom_game::build_launch` sets `recording: None`; `AppConfig::main_menu` has no record path).
- **Leaving (M9-R1a):** `front_end::launch::leave_game`, at the start of `quit_to_menu` and `restart`, gives the local player's `Command::Leave`, steps that tick (`sim_driver::step_now`) and records it (`record_step`), before the recording closes; nothing when there is no `Launch`, the game is over, or the local player sits in a computer's seat. So a left game's recording ends at the leave's tick, its last inputs holding `PlayerCommand { player, command: Command::Leave }`; its result from a playback: `replay.run_checked()?.outcome()` (`Outcome { tick, winners }`; `player(id).defeated_at`). A game that ended before Quit records no leave and ends at `outcome.tick`. Its tests: `crates/game/tests/playtest_menu/{leaving,quit}.rs`.
- **The names:** `Launch.scenario.setup.players[i].name` holds "Player 1" and "Player 2 (computer "<profile>")"; the profile also in `Launch.ai` (`AiSlot`).

## Goal
1. **The info** (`ReplayInfo` on `sc_sim::Replay`, optional with `serde(default)`, so every replay saved before loads as it did): the local date and time the game started (text), the map's name, each player's name, faction (the rolled one) and computer profile if any, the end tick and the result (each player's Victory, Defeat or Draw, from the `Outcome`; none for a game with no outcome, as a QA run stopped at its tick). Written by the recorder when it closes. Cheap to read for the list (M9-R2): reading a replay's info must not run it.
2. **The name:** the file named by the local date and time the game started (`2026-12-12 14-30-05`), `_2`, `_3` on a collision, in the folder replays are saved in today. The local time from a crate already in `Cargo.lock` if one fits (`chrono`, `time`, `jiff`), else add `jiff`; the sim never reads a clock (the client writes the text).
3. **Every game from the menu recorded:** `build_launch` gives the recording its path and names; the recording closes at the game's end (Victory, Defeat or Draw), at Quit and at Restart (the restarted game records into a new file of its own).
4. The dev flags keep what they do (`--record`, `--no-record`); a game started with `--game` records as today.

## Tests
- A game from the Custom Game screen, quit: a replay file named by its date and time, whose info holds the map, the two players' names and factions, "Player 1" Defeat and "Player 2 (computer "…")" Victory, the end tick at the leave;
- Restart: the first game's replay saved, the new game recording into its own file;
- a game played to its end: the result from its `Outcome`; a draw;
- two games started in the same second: the second named with `_2`;
- a replay saved before this change (no info) loads and plays; one with info replays to the same hashes;
- **The docs:** `docs/architecture/replays-and-golden-hashes.md` (or where the recording is described): the info and the name.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs` (if the playtest docs must change, re-bless with `UPDATE_DOCS=1` and revert `docs/playtest/placeholders.md`, which must not change). Not the seed sweep or `ai_games`.

## Running beside you
- **The M8 phases** (the Psion's mechanics: `crates/sim` outside `replay.rs`; the client's `command_ui/`, `hud/`, `combat_effects/`, `kinds/colonists/`). Keep out of those; in `crates/sim` your only file is `replay.rs`.

## Commit
One commit, `M9-R1b: every game saved as a replay, named by its date and time, with its info (0570, 0575)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The replay list and the viewer** (M9-R2, R3).
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit, and never a cherry-picked one.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the info and where it's written; the name and the time crate; which games record; the tests and checks; anything left. Then **Handoff**, at most 5 lines, for M9-R2 (how to list the replays and read their info cheaply).
