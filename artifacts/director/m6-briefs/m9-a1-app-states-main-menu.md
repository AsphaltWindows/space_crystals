# Task M9-A1: app states and the main menu (design change 0569; the first M9 phase)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then the M9 plan, `/home/iv/dev/space_crystals/artifacts/director/m9-plan.md`: the Director's adoption note, sections 1, 2 ("States", "Tearing a game down", "Command line") and your phase in 3. Don't read `ARCHITECTURE.md` whole (grep it) or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next. Start no timers or sleeps of your own.

## Your first command
Seed your build cache from the last agent's, then build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3e36bf10774f3c69/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design
`core/game_flow.md` (61 lines): the sections "Main Menu" and the rule at its top, **everything returns to the main menu**. The change entry `artifacts/designer/changes/0569-game-flow-and-menus.md`.

## Where things stand
The client (`crates/game`, Bevy 0.20) builds one fixed mode at startup: `main.rs` → `cli::into_config` → `lib.rs::build_app(AppConfig)` adds the plugins of a game, the editor (`--editor`) or a replay (`--replay`), some only conditionally. No Bevy `States` are used yet (`bevy_state` is in the app). The playtest menu (`playtest_menu.rs`, `playtest_menu/restart.rs`) restarts a game in process; its Quit exits the app.

## Goal
1. **`AppScreen`**, one Bevy `States` enum in a new `crates/game/src/front_end.rs`: `MainMenu, CustomGame, ReplayList, InGame, ReplayViewer, Editor` (the plan's section 2). The command line picks the first screen: `--editor` → Editor, `--replay` → ReplayViewer, any other start → InGame, as today. `AppConfig` gains the start screen; `AppConfig::new` (the tests') keeps InGame, so the client tests don't change.
2. **The world runs only on a world screen** (InGame, ReplayViewer, Editor): gate the sim's stepping (`StepSim`), the client's system sets and the playtest menu with one run condition. A `SimRes` exists at all times (an empty scenario before any game), so the systems that read it never panic; nothing of a world is drawn while a menu shows.
3. **The main menu screen** (`front_end/main_menu.rs`): the four options of `game_flow.md > Main Menu`, in the HUD's style, and nothing the design doesn't name. **Exit** closes the game at once. Custom Game, Map Editor and Load Replay are shown greyed until the phases that build them (M9-C1, E1, R2). Its UI is spawned on entering the screen and despawned on leaving (`DespawnOnExit`).
4. **The launch:** until M9-C1 makes Custom Game reach a game, a launch with no flag still starts a game as today; a new flag, `--menu`, opens the main menu (in the usage text). M9-C1 makes the main menu the launch without flags (the adoption note's item 2).
5. **QA:** the main menu can be shot by the client's QA harness (`crates/game/src/qa*`), which schedules by sim tick, while a menu has no sim ticking. Make the smallest change that lets a QA run open the menu, take one screenshot and exit (the plan's section 6, item 4, suggests one way).

**Not checked by the spike, yours to find:** whether the headless and test platform setups (`platform.rs`) have `StatesPlugin`; how input contexts (`Modal`) treat a screen with no world.

## Tests
- A client test: an app started at MainMenu shows the four options, the sim doesn't step there, and Exit sends `AppExit`.
- The existing client tests pass unchanged; `cargo run -- --menu` opens the menu (try it headless through the QA harness, not a window).
- **The docs:** a short `docs/architecture/front-end.md` (the screens, how one is entered and left, the run condition), linked where the client's architecture docs list their parts; the usage text.

## Checks
- **While you work:** `cargo test -p space_crystals --test game` and the client's lib tests.
- **At the end, once each:** `cargo test --workspace --no-fail-fast` to the end; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep, `ai_games`, the perf A/Bs. No golden may move.

## Running beside you
- **M8-1** (the Psion: its def, the Bio Portal's E, its client kind): `crates/sim/src/defs*`, `crates/game/src/kinds/`, `crates/game/src/command_ui/interface/templates/`, `crates/sim/tests/`, the controls doc and the panel snapshot. Keep out of those.

## Commits
- **One commit:** `M9-A1: app states and the main menu (0569)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Amend after each part that compiles. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design:** add nothing it doesn't name (no title art, no confirmation on Exit).
- **Game start, Restart, Quit:** keep working as today (M9-A2 changes Quit and the launch).
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the states and where the run condition sits; the main menu; the launch and `--menu`; the QA screenshot path; the tests and checks; anything left. Then **Handoff**, at most 8 lines, for M9-A2 (launch and teardown, Quit to the menu).
