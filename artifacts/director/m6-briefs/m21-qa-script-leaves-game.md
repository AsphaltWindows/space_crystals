# Task M21-QA: a QA run that leaves its game goes on and exits

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Seed your build cache from another agent's idle worktree (built at master), then run the menu scripts' tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a62667d25a5aa4f5b/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test game menu_script 2>&1 | grep -E '^error|FAILED|test result' | head -20`

## What went wrong (the Director's reading: check it before you fix it)
- **Runs that never ended**: two runs of `qa/menus/arena.json` never exited (one for 4 hours, one for 52 minutes) once its script clicked Edit after the fight. Edit (`crates/game/src/editor/arena/after.rs`, `edit_fight`) leaves the fight for the setup's screen (`front_end/launch.rs`, `leave_to`), where the sim's clock is back at tick 0. Whatever the script had queued at the fight's ticks then waits for a tick that never comes: a step's screenshot is queued at its step's tick, and both the next step and the exit wait for it (`apply_input_script`'s `waiting`, `exit_when_done`'s `script_over`). The Edit step was taken out of the script to let it end.
- **Shots that miss clicks**: in the same script's `arena_setup.png` and `arena_research.png` not every click shows: the second Rocketman isn't placed and the research isn't on. The Arena setup shows a world (`AppScreen::shows_world`) but its sim doesn't step, so its steps apply one a frame without the settle frames a menu gets, while a tapped click is read only in the frame after its step (`qa/input_script.rs`, module docs), when the next step's input lands.

## The design (cite locations, never quote)
`core/arena.md > After a fight` (Edit back to the setup with everything kept, and Restart), `core/arena.md > Setup`, `core/game_flow.md` (the menus). The QA tool itself isn't in the design: its rules are `docs/architecture/qa-mode.md`'s, and extending them is your job.

## The map
- `crates/game/src/qa.rs`: `QaState` (the pending screenshots, the input steps, `input_tick`, `menu_settle`), `next_stop`, `stop_at_game_end` (what was due after a game's last tick comes down to that tick: a model for a clock that goes back), `drive_screenshots`, `exit_when_done`.
- `crates/game/src/qa/input_script.rs`: `apply_input_script` (one step a frame, `MENU_SETTLE_FRAMES` on screens that show no world, a step's screenshot queued at the sim's tick), `send_pointer_input` (picking), `input_read`.
- `crates/game/src/front_end.rs` (`AppScreen`, `shows_world`); `front_end/launch.rs` (`leave_to`: what becomes of the sim when a game is left).
- `crates/game/src/editor/arena/after.rs` (`edit_fight`; the end menu's and the playtest menu's Edit).
- Tests: `crates/game/tests/front_end/menu_script.rs` (a headless app running a script through the menus, each test a loop of frames: the pattern for yours; `a_script_that_ends_on_the_main_menu_after_a_quit_exits` is a plain Quit that ends), `crates/game/tests/client/qa.rs`, `crates/game/tests/arena/after.rs` (Edit and Restart).
- Scripts: `qa/menus/*.json` and `qa/menus/README.md` (how to run each; `replays.json` needs its replays, made as the README says).
- Docs: `docs/architecture/qa-mode.md` (the `--input-script` row and the notes under the table).

## Your goals, in this order (one commit of your own, `M21-QA: a QA run that leaves its game goes on and exits`, amended after each)
1. **A script that leaves its game goes on and ends**: when a step leaves the game (Edit to the Arena setup from the end-of-fight menu or the playtest menu, Main Menu from the playtest menu, a game's Quit), the steps after it apply on the screen it leads to, each once that screen is up and settled; a step's screenshot is taken whatever the clock does after its step; and the run exits by itself after its last step, code 0. `--screenshot` and `--exit-at-tick` keep their meaning (the first game's ticks). Tests, headless, each a loop with a frame budget so that a hang fails rather than hangs: at least (a) an Arena fight played to its end, Edit as a step with a screenshot, a step on the setup with one, the end; (b) a game's playtest menu, Main Menu as a step with a screenshot, a step on the main menu with one, the end. Run each on master's code before your fix and say how it failed.
2. **Each click read before the next step on a world screen whose sim doesn't step**: on the Arena setup and in the editor, each step's input is read before the next step's lands, as on the menus. A test: two clicks in consecutive steps on the Arena setup both act (two units placed, or a unit and a research level).
3. **The Arena's script**: `qa/menus/arena.json` gets Edit back after the results, with a shot of the setup Edit opens (`arena_edit.png`); the README's table gets it. Build once (`cargo build --workspace`, under the lock), then run every script of `qa/menus/`, one at a time, under the lock and in the background, each with a time limit so that a hang can't hold the lock: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock timeout 600 cargo run -- --menu --no-record --input-script qa/menus/<script>.json 2>&1 | grep -E 'QA:|error|panicked' | tail -20`. Every run must exit by itself, code 0. Look at each shot (Read shows a PNG): the setup shot shows both Rocketmen, the research shot the research on, the Edit shot the setup kept. A shot that doesn't show what its README row says: fix the script's step (its cursor, its tick), never the game.
4. **Docs**: `docs/architecture/qa-mode.md` and the module docs of `qa.rs` and `qa/input_script.rs` say what a script does after a step that leaves its game, and on a world screen whose sim doesn't step; `qa/menus/README.md`.
5. **The checks**, once each at the end: the workspace green (`cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 characters.

Then amend (no `WIP` if green) and report.

## Running beside you
Other agents work on the vehicles' turns (another base) and the vehicles' silhouettes (on master: the sim and its tests), and gates run. Your cargo runs wait for the build lock while theirs run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
Commit as soon as your first test passes, and amend after each goal. If the Director asks you to stop, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.

## Don't
- **Anything beyond the goals**: what the player sees or does in the Arena, the menus or a game (only the QA tool changes); `--commands`, replays, the sim.
- **Waits by the clock**: a step waits for frames or for the screen it needs, never for wall-clock time.
- **Comments**: no question numbers, change-entry numbers, phase or task names or history words ("now", "was", "before", "no longer", "used to"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included); a QA run ends by itself or by its `timeout`. Don't leave cargo runs going when you report.

## Report
At most 12 lines: how each failure happened (what waited for what); the fix for each; the tests (names, and how each failed before the fix); the Arena script's change; each script's run (exit code, the shots looked at, anything a shot doesn't show); the docs; the checks; your commit's hash.
