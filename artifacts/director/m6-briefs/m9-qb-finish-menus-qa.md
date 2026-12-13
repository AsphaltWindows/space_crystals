# Task M9-Qb: finish M9-Q's harness (scripts on the menus, a screenshot step), its tests and 0579's test: build, test, fix, check

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work": its rules on reading, tests, comments, context and handoff apply. Then M9-Q's brief, for its goal, design and rules: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m9-q-menus-qa-and-guide.md` (skip its "Your first command"; **its goal 2, the five scripts, is not yours**: M9-Qc writes them after you). Don't read `ARCHITECTURE.md`, the plans or other briefs. **M9-Q spent its context in 76 calls: keep yours tight.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); **don't read the whole diff**: read what an error, a failing test or the list below points at. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -60`). Start no timers or sleeps of your own. **Compile after each fix; amend after each step that compiles.**

## Your first command
Your worktree starts at origin/master (M9-E1b merged). Bring in M9-Q's work-in-progress (one commit, `5d5e6dd4`, made on a copy of M9-E1b that master now has), seed your build cache from an idle one, and build, in the background:
`git cherry-pick 5d5e6dd4 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ab8e22e5048f3500d/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## What M9-Q wrote (its report; **nothing compiled since its edits; nothing run**)
- **The screenshot step** (`crates/game/src/qa/input_script.rs` ~30-50, ~160-215; `qa.rs` ~40-52, ~225-250): `InputStep.screenshot: Option<PathBuf>`; `ScreenshotRequest.by_step`; applying the step pushes a request at the current tick into `QaState.pending` (the existing settle-and-capture path takes it); the next step waits while any `by_step` request is pending, while `SimControl.seeking`, and for `MENU_SETTLE_FRAMES` = 3 frames after a step on a screen without a world; **steps no longer sorted by tick: file order, the front step blocks** (for a viewer script that jumps back); `exit_when_done` also waits for due input steps.
- **The CLI** (`cli.rs`, usage in `cli/usage.rs`): `--input-script` removed from `picks()`, so alone it opens the main menu; allowed with `--menu`; a game with `--game`; the menus' "tick never comes" refusal skipped with a script; the default exit tick covers the script's last step; `--commands` and `--editor` refusals kept.
- **Docs:** `docs/architecture/qa-mode.md` (the `--menu` row; the `--input-script` row covering menus and the screenshot step; its "imply --game" sentence changed); new `docs/playtest/game-flow.md`, linked from `docs/playtest/README.md`.
- **Tests, unrun:** `an_input_script_drives_the_menus` (`src/cli/tests.rs`); `crates/game/tests/front_end/menu_script.rs` (registered in `tests/front_end.rs`): steps one at a time in order; clicks through Custom Game into a game at 1280x720 pixel positions (the first map row (468,230), Start (899,640)); the step after a screenshot step waits (may panic headless: `drive_screenshots` takes `Res<RenderSurface>`); 0579's in `tests/playtest_menu/leaving.rs`: `a_quitting_player_leaves_their_buildings_neutral`, `a_quitting_syndicate_player_loses_the_units_in_their_network` (needing `sc_sim::Object`, `Category`, `Faction` imports, and its Syndicate scene (a Tunnel at tile (12,10), Guard 2 ordered to Enter) to hold the Guard in the network by tick 80).

## The Director's decision on the CLI (overrides M9-Q's change)
**`--input-script` alone still starts a game, as before** (existing walkthrough commands and docs rely on it): keep it among the flags that start a game; with `--menu`, it drives the menus instead (exempt it from `menu_conflicts`' refusal only). Put the "imply --game" sentence in `qa-mode.md` back, saying `--menu` changes it, and the usage text likewise.

## Goal, in this order
1. **Build the workspace** and fix its errors; the CLI decision above. Amend.
2. **The tests green:** `cargo test -p space_crystals --lib cli::`, then `--test game front_end::menu_script`, then `--test game playtest_menu::leaving` (the test programs' module paths: check with `grep -n 'mod ' crates/game/tests/game.rs` or the like), fixing what fails. **Headless rules:** if pixel clicks don't reach the widgets headless, drive the menus by their actions or keys as the front end's own tests do (`crates/game/tests/front_end/custom_game.rs`' helpers), keeping one test that a script's steps apply one a frame in file order; if a screenshot step can't run headless, test that the next step waits on a pending request without capturing. The file-order rule: check `qa/walkthrough/` and `qa/tuning/` scripts are already in tick order (so nothing changes for them): say so. Amend after each.
3. **The end checks, once each:** `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs` (re-bless with `UPDATE_DOCS=1` if they must change; revert `docs/playtest/placeholders.md`, which must not change).

## Running beside you
- **The Psion's queueing** (sim: `crates/sim/src/orders*`, `sim/cast_on.rs`, `sim/cast_self.rs`, `sim/anchor*`, `command.rs`). Keep out of those.

## Commit
Amend M9-Q's commit as you go; at the end its subject is `M9-Q: QA scripts on the menus: the screenshot step, the game-flow playtest guide, 0579's replay test (0569, 0570, 0574, 0575, 0579)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The five scripts** (M9-Qc), **the screens themselves** (a bug goes in your report with its reproduction), **the sim**.
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`; screenshots never committed.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only M9-Q's commit, which is yours to finish.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: what failed and what you fixed; the CLI as it ends; how a step waits for its frame and its screenshot; the tests (which changed from M9-Q's and why); the checks (each, green or not); anything left. Then **Handoff**, at most 5 lines, for M9-Qc (how to write a menu script: the step fields, pixel positions or keys that work, how to make replays for the list, how a screenshot step is placed).
