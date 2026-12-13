# Task M9-Q: QA on the menus, the playtest guide and the docs for game flow and menus (design changes 0569, 0570, 0574, 0575, 0579)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.** If the context message comes before the tests have run, hand off with everything written and compiling.

## Your first command
Your worktree starts at origin/master. Bring in M9-E1b (the editor's leaving dialog, its gate running) unless master has it by now, seed your build cache from an idle one, and build, in the background:
`(git log --format=%s -40 | grep -q '^M9-E1b:' || git cherry-pick 8a7ea65e) && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a5b5eb8cc2d1caafb/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design
`core/game_flow.md` (the main menu; Custom Game; replays: every game saved, the replay list, the viewer with its speeds, vision and progress bar; the Map Editor from the menu, leaving with unsaved changes asking first; the playtest menu's Quit returning to the main menu). The game's own screens are built (M9-A1 to M9-E1b); this phase is QA and documentation.

## As built
- **QA mode:** `crates/game/src/qa.rs` (`QaState::next_stop`, screenshots by tick) and `crates/game/src/qa/input_script.rs` (`InputStep { tick, cursor, press, tap, release, … }`; one step a frame, the sim waiting at each step's tick; a step that opens a menu). `docs/architecture/qa-mode.md` documents both.
- **The menus refuse it:** `crates/game/src/cli.rs` ~397-406 (`menu_conflicts`: `--menu`, or a launch that picks nothing, refuses `--input-script` among the flags that pick or set up a game: so no scripted shot reaches the Custom Game screen, the replay list or the editor from the menu). `--menu` and `--widgets` (~83-85, ~168).
- **The decision for QA in menus** (the Director's, from the M9 plan): menus have no ticking sim, and QA schedules by tick. An `--input-script` step may carry `"screenshot": "<path>"`, taken after the step applied and the frame settled; menu steps at tick 0 already run one per frame in file order (check that in `input_script.rs`); allow `--input-script` with `--menu` (and with a plain launch that opens the menu), so a script clicks through the menus into a game or a replay and on (its ticks counting once a sim runs).
- **Existing scripts:** `qa/walkthrough/`, `qa/tuning/` (see how a script and its run are laid out; `docs/playtest/README.md`).

## Goal
1. **Scripts on the menus:** `--input-script` accepted with `--menu` and a plain launch; a step's `"screenshot": path` (taken once the step applied and a frame settled: say how you made sure); a script runs through screens (the main menu → Custom Game → a game; the main menu → Replays → the viewer; the main menu → Map Editor → its leaving dialog), the steps on a screen without a sim running one per frame in order. Refuse what can't work, with a clear message (e.g. a script tick before a game starts, if it has no meaning: decide and document).
2. **Scripts for the Director's shots** (`qa/menus/`, each a script plus the command line in `qa/menus/README.md`): (a) the main menu; (b) the Custom Game screen with a dropdown open and then a game started from it; (c) the replay list with a few replays (made by a short scripted game, or the tests' fixtures: say which) and the viewer: its top bar with "Fog off (F3)", the speed buttons, the progress bar, a jump forward, a jump back from the end, the end banner; (d) the editor from the menu, a change, Main Menu: the leaving dialog over the editor; then over the new-map dialog too; (e) the playtest menu's Quit back to the main menu. **Run each once** to see it completes and writes its files (don't judge the pictures: the Director does), and list the files.
3. **0579's verification as a test** (`crates/game/tests/front_end/` or the replay tests): a 1v1 quit by player 1 (as the playtest menu's Quit sends it), its saved replay played back to its last tick: player 1's buildings neutral, its units gone (a Syndicate leaver's network units gone, per 0579), the replay's result naming player 2.
4. **The docs:** `docs/playtest/` a section for the game flow (the main menu, Custom Game, replays, the editor from the menu: what to try, what to look for), linked from `docs/playtest/README.md`; `docs/architecture/qa-mode.md` rows for the screenshot step and the menus; the usage text (`--help`, `cli.rs`) for `--input-script` with `--menu`.

## Tests
- The CLI: `--menu --input-script <file>` accepted; the old refusals that still hold kept (the CLI tests in `crates/game/tests/`, grep `menu_conflicts` or "starts no game");
- a script on the menus: its steps applied one a frame in order on the main menu, a screenshot step writing its file (headless, as the QA tests do), a click into Custom Game and a started game;
- 0579's test (goal 3).

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs` (re-bless with `UPDATE_DOCS=1` if they must change; revert `docs/playtest/placeholders.md`, which must not change).

## Running beside you
- **The Psion's queueing** (sim: `crates/sim/src/orders*`, `sim/cast_on.rs`, `sim/cast_self.rs`, `sim/anchor*`, `command.rs`) and later **the client's Shift forms** (`crates/game/src/command_ui/`). Keep out of those.

## Commit
One commit, `M9-Q: QA scripts on the menus, the game-flow playtest guide, 0579's replay test (0569, 0570, 0574, 0575, 0579)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The screens themselves** (a bug you find goes in your report with its reproduction, unless it is a one-line fix in the QA path), **the sim**, **the editor's tools**.
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`; scripts' screenshots go under your worktree's `target/` or a temporary directory, never committed.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the screenshot step and the menus' scripts (how a step waits for the frame); the five scripts and the files each writes; 0579's test; the docs; the tests and checks; anything left or found. Then **Handoff**, at most 5 lines, for the Director's shots (the exact commands, from a worktree, and what each picture should show).
