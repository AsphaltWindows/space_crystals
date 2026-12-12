# Task M9-R2b: finish M9-R2 (the replay list, and watching a replay from it): build, test, fix, check

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work": its rules on reading, tests, comments, context and handoff apply. Then M9-R2's brief, for its goal, design and rules: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m9-r2-replay-list.md`. Don't read `ARCHITECTURE.md`, the plans or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`); **don't read the whole diff**: read what an error or a failing test points at. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -60`). Start no timers or sleeps of your own. **Compile after each fix; amend after each step that compiles.**

## Your first command
Your worktree starts at origin/master. Bring in M9-R2's work-in-progress (one commit, made on master before M8-5a's merge, which touches nothing of yours), seed your build cache from its worktree, and build, in the background:
`git cherry-pick d147046b && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a387fc5484ad272b6/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## What M9-R2 wrote (its report; **the whole commit has never compiled, no test has run**)
- **Main menu:** Load Replay available, entering `ReplayList` (`main_menu.rs`).
- **The list** (`front_end/replay_list.rs`): `replays_dir` (`MenuRecordings`' folder, else `replays/`); `scan_replays`: the `*.json` files, each read with `read_info` only, newest first by `started`, else by the file name's date and time, then by name. Rows (`ReplayChoice::text`), two lines: "date time   map", then "name (faction) result   vs   …"; `widgets::select_list_of_rows` with a per-list row height (`SelectList.row_vh`). No info: "date time\n(no details saved)", pickable; unreadable info: a greyed row with the reason minus the path; none: "No replays saved yet."; Back.
- **The pick:** `load_choice` (`load_replay`, `validate`), then `start_playback` queued; a load error under the list (`ReplayListWidget::Problem`), the list staying.
- **`launch::start_playback(world, PlaybackSource)`** beside `start_game`: `end_game`, a new sim of the replay's scenario, the inputs and pause reset, the local player 1, the camera reset (shared `reset_camera`), `Playback::new(file, replay, pace)`, tick 0 checked (`check_checkpoint`), `LoadedScenario` set, `Modal` off, `ReplayViewer` shown. `PlaybackPlugin` has no fields, is always added, its systems gated on `resource_exists::<Playback>`; `build_app` starts `--replay` through `start_playback` (its `SimDriverPlugin` given the idle scenario); `end_game` removes `Playback` and gives back the pace from before it.
- **Leave** (`front_end/replay_viewer.rs`): a `MenuButton` top right below the top bar (`ReplayViewerButton::widget_box(surface)`, moved on resize), `GlobalZIndex(i32::MAX-1)`, `Pickable`; its click, a non-modal `just_pressed(Select)` inside its rectangle, queues `quit_to_menu`.
- **Docs:** `docs/architecture/front-end.md` ("Load Replay and the replay viewer"), `replays-and-golden-hashes.md`.
- **Tests, unrun:** `crates/game/tests/front_end/replay_list.rs` (the four-file list and Back; an empty folder; pick, play to tick 40, the hash equal to `run_checked`'s, Leave with the tick staying put, another pick, a load error; `--replay`'s Leave); `tests/front_end.rs` has `mod replay_list`; `exit_closes_the_game` no longer expects Load Replay greyed.
- **Its guesses at compile errors:** the test file's imports (`sc_sim::testing`, `TilePos`, `ReplayPlayer`, `ReplayInfo`, `GameResult` exported?), `TickInputs::default()`, `Pace: Copy`, the import order in `launch.rs` (`crate::PlaybackSource`).

## Goal, in this order
1. **Build the workspace** and fix its errors. Amend.
2. **The tests green:** the front end's tests (they are modules of `--test game` or `--test front_end`: grep `mod replay_list`), then the replay tests (`--test replay`: the `--replay` path now starts through `start_playback`), then the client's lib tests; fix each (a wrong scene or expected text: fix the test, checking the text against the design; a wrong rule: fix the code, as the design and M9-R2's brief say). Check that `read_info`'s error for a broken info line gives the reason the test expects. Amend after each.
3. **A click on Leave** selects nothing beneath it (the world's selection and commands ignore a click on the button, as on the HUD's own buttons): a test.
4. **The end checks, once each:** `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs` (if the playtest docs must change, re-bless with `UPDATE_DOCS=1` and revert `docs/playtest/placeholders.md`, which must not change).

## Running beside you
- **M8-5b** (Phase Shift: `crates/sim`; the client's `viewer_events.rs` and its table). Keep out of those.

## Commit
Amend M9-R2's commit as you go; at the end its subject is `M9-R2: the replay list, and watching a replay from it (0570, 0575)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The viewer's other controls** (M9-R3: vision, speed, the bar, its hiding, the end banner) and **seeking** (M9-R4a).
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only M9-R2's commit, which is yours to finish.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: what failed and what you fixed (each test: green, or fixed how); the Leave click; the checks (each, green or not); anything left. Then **Handoff**, at most 5 lines, for M9-R3.
