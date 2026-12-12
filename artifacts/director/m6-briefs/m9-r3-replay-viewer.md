# Task M9-R3: the replay viewer's controls: vision, speed, the progress bar, the end (design change 0570)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.** If the context message comes before the tests have run, hand off with everything written and compiling: a finisher runs the tests and checks.

## Your first command
Your worktree starts at origin/master. M9-R2 (the replay list and its viewer's Leave) is being gated: bring in its commit first, seed your build cache, and build, in the background:
`git cherry-pick 53fc287c && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a79a83588e555e661/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design
`core/game_flow.md > Replays > Replay viewer`, every bullet but the last two (Leaving is built; "Later" is later): a replay **starts in full vision**; switch between **Player 1's view**, **Player 2's view** (exactly what that player saw, fog of war included: `core/vision.md`) and **full vision**; speeds **½×, 1×, 2×, 4×** and **pause**; a **progress bar** showing how far into the game the replay is (clicking it to jump is M9-R4a's: here it shows, and a click does nothing yet); a toggle **hides and shows** the bar; the camera moves freely; objects can be selected to see their info, nothing can be commanded; at the **end** it stops on the last moment with the result.

## As built
- **The viewer (M9-R2):** `front_end/replay_viewer.rs`: `ReplayViewerButton` (Leave; add variants), `widget_box(surface)`, `place_buttons` (moves them on resize), `use_buttons` (a non-modal `just_pressed(Select)` inside a button's rectangle); a button needs `Pickable::default()` inserted after its spawn so its clicks don't reach the map. Its tests and helpers: `crates/game/tests/front_end/replay_list.rs` (`replay`, `replays_dir`, `click_at`, `click_leave`).
- **Playback:** `launch::start_playback(world, PlaybackSource, player)` (from the list with player 1, and `--replay` with `config.player`) and `end_game` (removes `Playback`, gives back the `Pace` from before it: `Playback.pace_before`, which the speed controls must keep honest); `replay/playback.rs`' systems (feed, check, keys), gated on `resource_exists::<Playback>`; `Playback::status(tick, paused, pace)` and `end_tick()`.
- **Speed and pause:** `sim_driver::Pace` (`Scaled(f32)`: times the game's speed; `Max`), the sim's pause (grep `SimControl` or `paused` in `sim_driver.rs`).
- **Vision:** `fog::FogOfWar { enabled }` (display only; `applies(mode)`), the `LocalPlayer` resource (whose sight is shown), `fog::LocalSight`. Check where a player's explored ground and remembered buildings are kept (the sim per player, or the client for the local player only): a player's view must show what that player saw, those included, from any point of the replay.
- **The end:** the game's own results screen (`hud/outcome*`) is a player's Victory or Defeat; a replay's end shows the result neutrally (who won, or a draw; a game left early: the leaver's defeat), from the replay's `Outcome`.

## Goal
1. **Vision:** the replay starts in full vision; three choices (Player 1, Player 2, full vision) in the viewer, switching at once at any tick, the fog, the minimap and what can be selected following the choice; a player's view is that player's own sight, its memory included.
2. **Speed:** ½×, 1×, 2×, 4× and pause, the current one shown; leaving gives back the pace from before (as today).
3. **The progress bar:** the share of the replay played (tick against `end_tick`), with the time played and the length (minutes and seconds); a toggle hides and shows it. A click on it does nothing yet (M9-R4a will seek).
4. **The end:** at the last tick the playback stops and a neutral banner gives the result (the players' names and who won; a draw; a game left early as the leaver's defeat); the viewer's controls and Leave keep working.
5. The controls are U1's widgets, placed clear of the HUD and the minimap at 1280×720, moved on resize; `--replay` gets them too. Nothing can be commanded (as today).

## Tests
Beside M9-R2's (`crates/game/tests/front_end/replay_list.rs` or a new module beside it):
- a replay opens in full vision (no fog, enemy objects of both players selectable); Player 1's view fogs what Player 1 didn't see; Player 2's likewise; switching mid-replay;
- each speed sets its pace (ticks per second of real time as `Pace::Scaled`), pause stops the tick, Leave gives the old pace back;
- the bar's share and times at a tick; hiding and showing it;
- at the end, the playback stops on the last tick and the banner names the winner (a quit game: the leaver's defeat; a draw);
- **The docs:** `docs/architecture/front-end.md`' "Load Replay and the replay viewer": the controls.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs` (if the playtest docs must change, re-bless with `UPDATE_DOCS=1` and revert `docs/playtest/placeholders.md`, which must not change). Not the seed sweep or `ai_games`.

## Running beside you
- **The M8 phases** (the Psion: all of `crates/sim`; the client's `viewer_events.rs`, `command_ui/`, `hud/command_panel.rs`, `hud/progress_bar.rs`, `combat_effects/`, `kinds/colonists/`). Keep out of those; you need nothing in `crates/sim`.

## Commit
One commit, `M9-R3: the replay viewer's controls: vision, speed, the progress bar, the end (0570)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Seeking** (a click on the bar jumping: M9-R4a), **hotkeys** for the controls and **replay management** (later, per the design).
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: vision (where each view comes from, the memory); speed and pause; the bar; the end banner; the tests and checks; anything left. Then **Handoff**, at most 5 lines, for M9-R4a (the bar's click, what a seek must rebuild).
