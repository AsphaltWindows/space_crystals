# Task M9-R4a: the replay viewer's progress bar jumps: a click seeks, backward or forward (design change 0570)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.** If the context message comes before the tests have run, hand off with everything written and compiling.

## Your first command
Your worktree starts at origin/master (M9-R3, the viewer's controls, merged). Seed your build cache from an idle one built on that code, then build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-adf3cdba4396f5fa6/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design
`core/game_flow.md > Replays > Replay viewer`: the progress bar shows how far into the game the replay is; **clicking on it jumps to that moment**, backward (rewind) or forward (fast-forward); at the end of the replay it stops on the last moment with the result, and the player can still jump back with the progress bar.

## As built (M9-R2, M9-R3)
- **The bar:** `crates/game/src/front_end/replay_viewer/progress.rs`: `PROGRESS_BAR` (its `WidgetBox`; `PROGRESS_BAR.rect(surface)`), `ReplayProgressBar`, `PlayedPart`, `ReplayProgress::at(tick, end_tick)` (the share and the text), `ProgressBarShown`. The viewer's clicks: `use_buttons` in `front_end/replay_viewer.rs` (a non-modal `just_pressed(Select)` inside a button's rectangle); a widget needs `Pickable::default()` inserted after its spawn so its clicks don't reach the map. The tests and helpers: `crates/game/tests/front_end/replay_viewer.rs`, `replay_list.rs` (`replay`, `click_at`, `click_leave`).
- **The playback:** `crates/game/src/replay/playback.rs`: `Playback { replay, desync, checked, pace_before, fog_before }`; `feed_recorded_inputs` feeds `replay.inputs[sim.tick()]` (so the feed follows whatever tick the sim is at) and pauses at the end; `check_checkpoint` verifies the sim against the recording's checkpoint of its tick (`Replay::verify`; checkpoints are state hashes every `CHECKPOINT_INTERVAL` = 64 ticks, not saved states), once per tick (`checked`).
- **The sim:** `Sim` is `Clone` (and `Serialize`): a clone at a tick is a state to come back to. `Sim::step(&TickInputs)`; `Sim::events()` (the last step's events).
- **The driver:** `crates/game/src/sim_driver.rs`: `advance` steps the sim, pushes the inputs into `RecordedInputs` and writes each event as a `SimEventMessage { tick, event }`; `SimControl { paused, step_once }`; `Pace` (`Scaled`, `Max`). The client's state built from events: the combat effects (`combat_effects/`), the viewer events (`viewer_events.rs`), and whatever else reads `SimEventMessage` (grep it).
- **Kept by the viewer:** `ReplayVision` (whose view is shown), `Pace`, `SimControl::paused`, `ProgressBarShown`, `Playback.{pace_before, fog_before}`. The end banner (`replay_viewer/result.rs`) and the bar follow the sim (`sim.outcome()`, its tick) by themselves. A player's vision and memory are the sim's (`Sim::vision`, `PlayerVision::remembered`), so they follow a restored sim.

## Goal
1. **A click on the bar seeks** to the tick at the click's share of the bar (`share × end_tick`, clamped to `0..=end_tick`), at any time, also after the end, also while paused. Backward: back to a kept state of the game at or before the target, then forward. Forward: the game stepped with the recorded inputs up to the target. The game reached is the recorded game at that tick: every checkpoint passed on the way is verified (a desync is reported as during play, and the first one kept).
2. **No long freeze:** keep clones of the game at intervals as it plays and as a seek passes (bounded memory: measure a clone's size on a long test replay and choose the interval so that a 60-minute replay's states stay under about 200 MB); step a long seek over several frames within a time budget a frame (the window keeps drawing, the bar moving toward the target; only Leave and a new click on the bar act meanwhile: a new click retargets the seek). Say in your report the interval and the cost you measured (ticks a millisecond, in the test build).
3. **What a seek keeps and clears:** keeps the view (`ReplayVision`), the pace, paused or not (a playback paused at the end stays paused after a jump back, and a speed button plays it, as R3 built), the bar's shown state, the camera; clears what was built from events of the ticks skipped (effects in flight, viewer events, notices), the selection of objects that don't exist at the target, and writes no `SimEventMessage` for the ticks stepped through. `Playback.checked` (and the feed) follow the tick reached; what `RecordedInputs` holds during a playback must stay consistent (check who reads it during a playback; a playback is never saved as a new replay).
4. **The end:** a jump back from the end hides the end banner (it follows `sim.outcome()`), and Pause works again; a jump to the end shows it.
5. `--replay` playbacks get it too. Hotkeys: none (later, per the design).

## Tests
Beside `crates/game/tests/front_end/replay_viewer.rs` (or a new module beside it), with a recorded game long enough to cross several kept states:
- a click at a share of the bar seeks to that tick (`share × end_tick`); forward and backward; to 0 and to the end;
- the game reached equals the recorded game at that tick: its state hash equals the recording's checkpoint there, after a backward and after a forward seek, and after several seeks in a row;
- a seek kept the view, the pace, paused or not, and the bar's shown state; effects and notices from before the seek are gone; no event message was written for the ticks stepped through;
- a long seek takes several frames, the window updating, and a new click mid-seek retargets it;
- at the end, a jump back hides the banner and the playback can be played again; a corrupted replay's desync is still reported when a seek passes its checkpoint;
- **The docs:** `docs/architecture/front-end.md`' "Load Replay and the replay viewer": seeking (the kept states, the frame budget, what a seek keeps and clears).

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs` (if the playtest docs must change, re-bless with `UPDATE_DOCS=1` and revert `docs/playtest/placeholders.md`, which must not change). Not the seed sweep or `ai_games`.

## Running beside you
- **The M8 phases** (the Psion's buttons: `crates/game/src/command_ui/`, `hud/command_panel.rs`, `crates/game/tests/commands/`; the surfacing transport: `crates/sim/src/vision/`, `combat*`, `disable.rs`, `underground.rs`). Keep out of those; you need nothing in `crates/sim`.

## Commit
One commit, `M9-R4a: the replay viewer's progress bar jumps: a click seeks, backward or forward (0570)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Hotkeys** for the controls, **replay management** (later, per the design), **the sim** (no change to `crates/sim`).
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: how a seek works (kept states, their interval and memory, the frame budget, the cost measured); what it keeps and clears; the end; the tests and checks; anything left. Then **Handoff**, at most 5 lines, for M9-Q (what to look at on screen: a long jump, a jump back from the end).
