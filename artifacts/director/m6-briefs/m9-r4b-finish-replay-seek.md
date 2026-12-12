# Task M9-R4b: finish M9-R4a (the replay viewer's progress bar jumps): build, measure, test, fix, check

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work": its rules on reading, tests, comments, context and handoff apply. Then M9-R4a's brief, for its goal, design and rules: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m9-r4a-replay-seek.md` (skip its "Your first command"). Don't read `ARCHITECTURE.md`, the plans or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); **don't read the whole diff**: read what an error or a failing test points at. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -60`). Start no timers or sleeps of your own. **Compile after each fix; amend after each step that compiles.**

## Your first command
Your worktree starts at origin/master. Bring in M9-R4a's work-in-progress (one commit, `dfd52150`), seed your build cache from its worktree, and build, in the background:
`git cherry-pick dfd52150 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a8502d733611e7aef/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## What M9-R4a wrote (its report; **never compiled: its only build ran while it was editing; no test has run; nothing measured**)
- **Kept states and the seek** (`crates/game/src/replay/seek.rs`): `KeptStates`, sim clones every `KEEP_INTERVAL` ticks (512: a guess, to be measured); `check_checkpoint` keeps the states play passes (tick 0 included), `advance_seek` those a seek passes. `Playback::seek_to` starts from the latest at or before the target of a kept state, the shown sim, or the seek under way; nothing if the shown sim is at the target; a new click retargets a running seek. `advance_seek` (Update, before `SyncSim`) steps its own sim with the recording's inputs for up to `SeekBudget` a frame (40 ms by default, at least one tick), verifying each checkpoint through a new `Playback::check` (the first desync kept, logged, a QA failure).
- **At the target:** a new `SimRes::seek` swaps the sim in and changes `generation`, so effects, viewer events, notices and the views start over, with no `SimEventMessage` for the ticks skipped; it doesn't change a new `SimRes::game()`, on which **the selection and the per-player cameras now key instead of `generation()`**, so they stay. `RecordedInputs` becomes the recording's inputs up to the tick reached, `checked` that tick. The view, pace, pause, `ProgressBarShown` and camera are untouched.
- **While a seek runs:** a new `SimControl::seeking` stops the shown sim from stepping (`may_step`); the playback's systems and keys wait (`run_if(not(seeking))`); only Leave and the bar take clicks (`use_buttons`); the bar shows the seek's tick (`Playback::shown_tick`); `reset_inputs` clears `seeking`.
- **The click:** `progress::tick_at`: share × `end_tick`, within `0..=end_tick`; a hidden bar takes no click. **The end:** the banner follows `sim.outcome()` by itself; Pause and the speeds work again once back before the end.
- **Tests, unrun:** `crates/game/tests/front_end/replay_seek.rs` (five), with helpers made `pub(super)` in `replay_viewer.rs`. **Docs:** `docs/architecture/front-end.md`' seeking bullet, but for the measured numbers.
- **Temporary, committed on purpose:** `crates/game/tests/seek_measure.rs` and its `[[test]]` entry in `crates/game/Cargo.toml`.
- **Its weak spots:** a test's expected tick after N frames may be off by one (`use_buttons` and `advance_seek` have no fixed order: order them, or make the test robust); the fight test assumes the Peacekeeper/Guard fight makes tracers.

## Goal, in this order
1. **Build the workspace** and fix its errors (the library first, then the tests). Amend.
2. **Measure:** `cargo test -p space_crystals --test seek_measure -- --nocapture` prints a clone's size and the ticks a millisecond on a 20-minute computer-against-computer game. Set `KEEP_INTERVAL` (a multiple of 64) so that a 60-minute replay's kept states stay under 200 MB; say the numbers in its comment and in the docs' seeking bullet; then delete `seek_measure.rs` and its `[[test]]` entry. Amend.
3. **The tests green:** `cargo test -p space_crystals --test game front_end::` (the seek's and the viewer's), fixing what fails (a wrong scene: fix the test; a wrong rule: fix the code as M9-R4a's brief says). Then **what the keying change may break:** the selection and the cameras now key on `SimRes::game()`: a new game, a restart and a quit to the menu must still start them over (grep the tests of the selection, the camera, `launch`, `game_end`, and run them). Amend after each.
4. **The end checks, once each:** `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs` (if the playtest docs must change, re-bless with `UPDATE_DOCS=1` and revert `docs/playtest/placeholders.md`, which must not change).

## Running beside you
- **M8-6a2** (the Psion's cooldowns on buttons and refusal texts: `crates/game/src/command_ui/`, `hud/command_panel.rs`) and the M8 phases being merged (`crates/sim`). Keep out of those.

## Commit
Amend M9-R4a's commit as you go; at the end its subject is `M9-R4a: the replay viewer's progress bar jumps: a click seeks, backward or forward (0570)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Hotkeys**, **replay management**, **the sim** (no change to `crates/sim`).
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only M9-R4a's commit, which is yours to finish.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: what failed and what you fixed; the measured clone size, ticks a millisecond and the interval chosen; the keying change's effect on other tests; the checks (each, green or not); anything left. Then **Handoff**, at most 5 lines, for M9-Q (what to look at on screen).
