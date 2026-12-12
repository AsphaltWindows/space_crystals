# Task M9-A2: start and leave games at runtime; Quit returns to the main menu (design change 0569)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then the M9 plan, `/home/iv/dev/space_crystals/artifacts/director/m9-plan.md`: the adoption note, section 2 ("Tearing a game down and starting another", "Command line") and your phase in 3. Then `docs/architecture/front-end.md` (M9-A1's). Don't read `ARCHITECTURE.md` whole (grep it) or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next. Start no timers or sleeps of your own.

## Your first command
Seed your build cache from M9-A1's, then build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a98065dd9fe00b5d3/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design
`core/game_flow.md`: the rule at its top (everything returns to the main menu) and "In a game"; `core/game_rules.md > Playtest menu` (Quit returns to the main menu; the game is saved as a replay; Restart unchanged). The change entry `artifacts/designer/changes/0569-game-flow-and-menus.md`.

## Where things stand (M9-A1, merged)
- `AppScreen` (`crates/game/src/front_end.rs`); the one gate `front_end::world_shown` on the sim's step, the client's world sets, the playtest menu and the HUD; `show_world` turns the world camera and `Modal` on and off with the screen. `SimRes` holds `front_end::idle_scenario()` before any game.
- `--menu` opens the main menu (`front_end/main_menu.rs`), whose Custom Game, Map Editor and Load Replay are greyed. A launch with no flag still starts a game.
- The playtest menu's Restart (`playtest_menu/restart.rs`) restarts a game in process (a new `Sim`, `SimRes::replace` bumping the generation, the views rebuilt by generation; the camera, the AI players and the recorder restarted). Its Quit writes `AppExit`.
- Some plugins are added only for a game launched by flags (the playtest menu, the AI players, the recorder, playback, the editor, the data plugin).

## Goal
1. **One launch:** `front_end/launch.rs` with `start_game(Launch)`, generalised from Restart: everything Restart resets, for any `Launch` (map, players and factions, computer players and their profiles, seed), entering `AppScreen::InGame`. Restart calls it with its own `Launch`. Flag-started games go through it too.
2. **The plugins a game needs are always added** (the playtest menu, the AI players, the recorder), their per-game state held in resources the launch inserts and the teardown removes, so a game started at runtime has all of them. A QA run still records nothing, as today.
3. **Quit returns to the main menu:** the recorder closed first (the replay saved as Restart saves it today), the game torn down (the AI players stopped, the world's entities and views gone or hidden, the menu shown), `AppScreen::MainMenu`. A game started from the command line returns to the menu too; a QA run still exits at its tick.
4. **Another map in the next game:** everything sized by the map follows it: the map's mesh, the fog's layer, the minimap's terrain, the camera's bounds (the spike didn't check the minimap and the camera bounds: yours to find).
5. **The launch without flags stays a game** (M9-C1 makes it the menu). Custom Game stays greyed.

## Tests
- A client test: start game A on one map, Quit to the main menu, start game B on another map with other factions and a computer player, step both; B's map, players and views are B's, nothing of A's is left (the AI players, the selection, the recorder's file), and A's replay file was written.
- Restart still passes its tests; the existing client tests pass unchanged.
- **The docs:** `docs/architecture/front-end.md` (the launch, the teardown, what each resets); `core/game_rules.md`'s Quit is the player's guide's too: `grep -rn 'Quit' docs/playtest` and fix lines that say Quit closes the game.

## Checks
- **While you work:** `cargo test -p space_crystals --test game` and the client's lib tests.
- **At the end, once each:** `cargo test --workspace --no-fail-fast` to the end; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep, `ai_games`, the perf A/Bs. No golden may move.

## Running beside you
- **M8-1** (the Psion): `crates/sim/src/defs*`, `crates/game/src/kinds/`, `crates/game/src/command_ui/interface/templates/`, `crates/sim/tests/`, the controls doc, the panel snapshot. Keep out of those.

## Commits
- **One commit:** `M9-A2: games started and left at runtime; Quit returns to the main menu (0569)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Amend after each part that compiles. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The replay file's name and contents:** keep them (M9-R1 changes them).
- **The design:** add nothing it doesn't name.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the launch and what it resets; the always-added plugins; Quit; another map; the tests and checks; anything left. Then **Handoff**, at most 8 lines, for M9-C1 (the Custom Game screen, which builds a `Launch` and calls `start_game`) and M9-E1 (the editor from the menu).
