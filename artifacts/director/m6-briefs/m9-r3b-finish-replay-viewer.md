# Task M9-R3b: finish M9-R3 (the replay viewer's controls): build, test, fix, check

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work": its rules on reading, tests, comments, context and handoff apply. Then M9-R3's brief, for its goal, design and rules: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m9-r3-replay-viewer.md` (skip its "Your first command"). Don't read `ARCHITECTURE.md`, the plans or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`); **don't read the whole diff**: read what an error or a failing test points at. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -60`). Start no timers or sleeps of your own. **Compile after each fix; amend after each step that compiles.**

## Your first command
Your worktree starts at origin/master, which has M9-R2 merged. Bring in M9-R3's work-in-progress (one commit, `d3cc98fe`, made on a cherry-pick of M9-R2, which master now has), seed your build cache from its worktree, and build, in the background:
`git cherry-pick d3cc98fe && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a479df7533964d0a4/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## What M9-R3 wrote (its report; **it doesn't build: 19 errors (E0432, E0599) in the client's test program `game`; the library's state unknown; no test has run**)
- **Vision:** buttons top left: full vision (the fog off) and each player (the fog on, that player as `LocalPlayer`: the fog, the minimap and what can be selected follow). A player's sight and memory come from the sim (`Sim::vision`, `PlayerVision::remembered`) at any tick; the view shown is derived (`ReplayVision::shown`), so F2 and F3 move it too. `start_playback` starts in full vision and keeps the old fog setting in `Playback.fog_before`, which `end_game` gives back.
- **Speed:** Pause, 0.5x, 1x, 2x, 4x, left of Leave: Pause toggles `SimControl::paused` (not once the playback is over); a speed sets `Pace` from `SPEEDS[0..4]` and resumes a paused playback; the current one has a `CURRENT_BORDER`.
- **The bar** (`replay_viewer/progress.rs`): centred above the HUD bar, filling by tick over `end_tick`, "played / length" (`game_time`); a ToggleBar button flips `ProgressBarShown` and its label (Hide bar / Show bar); a click on the bar does nothing yet.
- **The end banner** (`replay_viewer/result.rs`): `ReplayResult::of(sim, replay)` from `sim.outcome()`: "<name> wins", "Draw", or "The recording ends before the game did", then a line per player (name, faction, result; a player with a `Command::Leave` in the recording marked as having left). The HUD's own outcome banner and results screen are hidden during a playback (`hud/outcome.rs`, `hud/results.rs`).
- **Tests, unrun:** `crates/game/tests/front_end/replay_viewer.rs` (five: vision; speeds and pause; the bar and its toggle; a game left early; a draw and a recording cut short); `replay_list.rs`' Leave test no longer assumes Leave is the viewer's only button; `docs/architecture/front-end.md`' section rewritten.
- **Its guesses at the errors:** the test file's import paths (`sc_sim::{SpawnAt, TilePos, Tick}`, `space_crystals::fog::{Sight, FogAssets}`, `UNEXPLORED_ALPHA`), `Justify::Center` in `result.rs`, `BorderColor` comparisons and `set_if_neq`, `Sim::player`/`players` field access.

## Goal, in this order
1. **Build the workspace** and fix its errors (the library first, then the tests). Amend.
2. **The new tests green** (`front_end::replay_viewer`: a module of `--test game`, as `front_end::replay_list` is): check the speed counts (they assume `FixedTimesteps(1)` gives `factor` ticks per frame) and the expected fog alphas against what the code does and the design says. Then **the existing tests that may assume the old ways**: a `--replay` starting with the fog on, the HUD's outcome banner in a playback, the old `Playback::new` signature: the replay programs and the front end's and HUD's tests. Fix each (a wrong scene: fix the test; a wrong rule: fix the code, as the design and M9-R3's brief say). Amend after each.
3. **The end checks, once each:** `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs` (if the playtest docs must change, re-bless with `UPDATE_DOCS=1` and revert `docs/playtest/placeholders.md`, which must not change).

## Running beside you
- **M8-6a** (the Psion's buttons: `crates/sim/src/defs/colonists/units/psion.rs`, the client's `command_ui/`, `hud/command_panel.rs`, `hud/progress_bar.rs`, `kinds/colonists/`) and the M8 phases being merged (`crates/sim`, `combat_effects/`, `viewer_events.rs`). Keep out of those.

## Commit
Amend M9-R3's commit as you go; at the end its subject is `M9-R3: the replay viewer's controls: vision, speed, the progress bar, the end (0570)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Seeking** (M9-R4a), hotkeys for the controls, replay management.
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only M9-R3's commit, which is yours to finish.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: what failed and what you fixed (each test: green, or fixed how); the existing tests that changed and why; the checks (each, green or not); anything left. Then **Handoff**, at most 5 lines, for M9-R4a (the bar's click, what a seek must rebuild).
