# Task M9-A2b: finish M9-A2 (games started and left at runtime; Quit returns to the main menu): build, test, fix, check

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then M9-A2's brief, for its goal and rules: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m9-a2-launch-teardown.md`. Don't read `ARCHITECTURE.md` or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -60`). Start no timers or sleeps of your own. **Compile after each fix**, not after many.

## Your first command
Your worktree starts at origin/master (M9-A1 and M8-1 merged). Bring in M9-A2's work, one WIP commit made on master before M8-1's merge (it should apply cleanly), seed your build cache from its worktree, and build, in the background:
`git cherry-pick 48af7899 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ae7877bd8aa298fc8/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## What M9-A2 wrote (its report): **never compiled**
- **The launch:** `crates/game/src/front_end/launch.rs`; `Launch` moved there from `playtest_menu.rs`. `start_game(world, Launch)` ends a running game first (closes and removes the recorder, removes `AiPlayers` and `Launch`, closes the playtest menu), then sets a new `Sim` (`SimRes::replace`), `LoadedScenario`, `LocalPlayer`, the pending and recorded inputs, the pause, `CameraView` (inserted), zoom and grab, `MinimapPointer`, `AiPlayers` (always, maybe empty), `Recorder` (if recorded; its path from `Launch::recording_path`), `Modal(false)` and the `Launch`, then enters InGame. `restart.rs` is `restarts += 1; start_game`.
- **Flag-started games:** `build_app` gives `SimDriverPlugin` the idle scenario, then calls `start_game` at build time (only when `start == InGame`, with no editor or playback).
- **Always added:** `PlaytestMenuPlugin`, `AiPlayersPlugin`, `RecordPlugin` (unit structs). `use_menu` runs with `world_shown` and while `Launch` exists; `think`, `record_step` and `save_recording` only while their resource exists; `local_player_is_human` takes `Option<Res<AiPlayers>>`; `show_menu` also on `OnExit(AppScreen::InGame)`.
- **Quit:** `quit_to_menu` ends the game the same way (the replay written by `Recorder::close`), puts back `idle_scenario()`, clears the inputs, enters MainMenu. A QA run records only with `--record`, as before.
- **Another map:** no new code (the map mesh rebuilds when `sim.map()` differs; the minimap terrain is keyed by `MapView::builds`; the fog texture is replaced on a size change; the camera clamps to `drawn_bounds(sim.map())` each frame), checked by the new test.
- **Tests:** `tests/playtest_menu/quit.rs`: `quit_returns_to_the_main_menu`; `another_game_on_another_map_starts_after_quit` (game A on dev_structures, recorded, with a selection; Quit; A's replay written and A's resources gone; game B on dev_skirmish with `--factions syndicate,gdo --ai 2:passive`, compared with a fresh launch of B at tick 20: `shown()`, the camera pushed to 1e6, the map, mesh vertex counts, the AI slots, B's recorder path). `restart.rs`'s test helpers `temp_dir`, `sim`, `own`, `shown` made `pub(super)`. The tests that expected Quit to exit now expect the main menu (`quit_closes_the_game` removed; the restart acceptance test and `game_end/menu.rs` changed).
- **Docs:** `docs/architecture/front-end.md` ("Launch and teardown"), `client-architecture-camera-and-hud.md` (Quit and Restart), `docs/playtest/README.md` (Quit returns to the main menu, the replay saved).
- **Its guesses at compile errors:** `world_shown.and(resource_exists::<Launch>)`, `Mesh::count_vertices`, `Selection::new` in `quit.rs`, unused imports (`Messages` in `playtest_menu/main.rs` is still used by `exits`), `quit.rs` reading `config.record` and `config.recording_names`.

## Goal
1. **Build** and fix the compile errors, one at a time.
2. **Test:** `cargo test -p space_crystals --test game`, then the client's lib tests; fix what fails (a test whose scene is wrong: fix the test; code that is wrong: fix it, as M9-A2's brief says).
3. **Review the diff once** against M9-A2's brief (its Goal 1 to 5 and Tests). Check one risk M9-A2 named: `start_game` inserts `CameraView` at build time, before the Startup system `init_camera_view` overwrites it; make the order sound (one place sets the first view).
4. **The end checks, once each:** `cargo test --workspace --no-fail-fast` to the end; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations` (cite the design, never quote it); `cargo test -p space_crystals --test game playtest_docs`.
5. **Not yours:** how a game started from the menu is recorded (M9-C1 and R1 decide); the Custom Game screen.

## Running beside you
- **M8-2b** (ability cooldowns): `crates/sim/src/{ability_cooldown*, defs*, sim/cast_on*, sim/gate*, economy.rs, object.rs, sim/capabilities.rs, ruleset*}` and the client's `command_ui/interface/conditions/probes.rs`. Keep out of those.

## Commit
Amend M9-A2's commit as you go; at the end its subject is `M9-A2: games started and left at runtime; Quit returns to the main menu (0569)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The replay file's name and contents:** keep them (M9-R1's).
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the compile errors and test failures you fixed; the review (the camera's order); the checks (each, green or not); anything left. Then **Handoff**, at most 8 lines, for M9-C1 (the Custom Game screen) and M9-E1 (the editor from the menu).
