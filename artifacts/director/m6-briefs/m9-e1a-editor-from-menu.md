# Task M9-E1a: the Map Editor from the main menu and back: its lifecycle (design changes 0569, 0574)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.** If the context message comes before the tests have run, hand off with everything written and compiling.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one built on nearly the same code, then build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a4ba8563311aa5f82/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design
- `core/game_flow.md` (its intro: everything returns to the main menu; `> Main Menu`: the Map Editor entry; `> Map Editor`): the Map Editor opens the map editor **on a new default map**, with New (the map creation settings, `core/map_editor.md > Map Creation`) and Open a click away; **leaving the editor returns to the main menu** (the unsaved-changes question is M9-E1b's, after you).

## As built
- **The menu:** `crates/game/src/front_end/main_menu.rs`: `MainMenuButton::MapEditor` shows greyed and a click does nothing (its module doc says so). The screens: `front_end.rs`' `AppScreen` (`MainMenu`, `CustomGame`, `ReplayList`, `InGame`, `ReplayViewer`, and `Editor`, "the map editor, its play-tests included", unused from the menu so far). Launch and teardown of a game and of a replay: `front_end/launch.rs` (`start_game`, `start_playback`, `end_game`, `quit_to_menu`).
- **The editor today (`--editor` only):** `crates/game/src/lib.rs` (~281: `ClientMode::Editor` inserted at startup when editing; ~327: `EditorPlugin { config, scenario }` added only with `--editor`); `crates/game/src/editor.rs` (`EditorPlugin::build` ~126-160: its resources inserted once at build: `EditorDoc`, tools, status, play-test, `EditorFiles`, `EditorProblems`, `EditorActions`, `ConfirmClose`, `NewMapDialog`, `EditorSelection`, `EditorCursor`, `EditorUi`, `Gesture`, `PlayTestRequest`, `PendingConfirmation`, `PlayTestState`, `LayoutPreview`, …); `editor/ui.rs` (the UI), `editor/state.rs`, `editor/playtest.rs` (a play-test runs the edited map as `ClientMode::PlayTest` and comes back); `crates/game/src/platform.rs` (`ConfirmClose`: the window's close asks the editor first while it exists). `ClientMode` (`lib.rs` ~120: `Game`, `Editor`, `PlayTest`; `input_context`). **Found by M9-R2:** `ClientMode` isn't reset when a playback starts: make entering and leaving the editor set and reset it, and check a game and a replay started after an editor visit run as `ClientMode::Game`.

## Goal
1. **From the menu:** the Map Editor entry is enabled; a click enters `AppScreen::Editor` on a **new default map** (as `--editor` without a file opens), the editor's UI and tools as with `--editor`.
2. **Its lifecycle:** `EditorPlugin` always added (its systems run only in `AppScreen::Editor`, or while a play-test it started runs); its state reset on each entry (a fresh document, selection, tools, dialogs, problems), its UI spawned on entry and despawned on leaving; `ConfirmClose` only while the editor is shown; `ClientMode` set on entry and reset on leaving.
3. **Leaving:** a Leave (or Main Menu) button in the editor's UI returns to the main menu at once, the editor torn down (the unsaved-changes dialog is M9-E1b's: for now, leaving discards, as Quit does elsewhere); the camera and the sim's map left as the menu expects.
4. **Unchanged:** `--editor` (with or without a map file) opens the editor as today, and leaving it from there returns to the main menu (as the design's "everything returns to the main menu"); a play-test from the editor still runs and comes back to the editor; a game or a replay after an editor visit is unaffected.

## Tests
Beside the front end's (`crates/game/tests/front_end/`, modules of `--test game`) and the editor's own:
- the menu's Map Editor click enters the editor on the default map (its size and terrain as `--editor`'s), its UI present; Leave returns to the main menu, the editor's UI and resources gone (or reset), `ConfirmClose` gone, `ClientMode::Game`;
- entering a second time starts fresh (a change made the first time is gone);
- a play-test from an editor entered from the menu runs and comes back to the editor;
- after leaving the editor, a Custom Game starts and plays as usual, and a replay plays back, both as `ClientMode::Game`;
- `--editor` still opens the editor (the existing editor tests pass);
- **The docs:** `docs/architecture/front-end.md` (the editor's entry and leaving) and the editor's architecture doc where its startup is described (grep `EditorPlugin`).

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs` (re-bless with `UPDATE_DOCS=1` if they must change; revert `docs/playtest/placeholders.md`, which must not change).

## Running beside you
- **The Shield Battery's finisher** (`crates/sim/src/regeneration_field*`, the client's `command_ui/`, `combat_effects/stasis_looks*`, `hud/info_panel/hint.rs`) and possibly a sim phase on the Psion's queueing (`crates/sim/src/orders*`, `sim/anchor.rs`, `sim/cast_self.rs`, `command.rs`). Keep out of those.

## Commit
One commit, `M9-E1a: the Map Editor from the main menu and back: its lifecycle (0569, 0574)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The unsaved-changes question on leaving** (M9-E1b), **the editor's tools and dialogs** beyond their reset, **the sim**.
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: entering (the default map); the lifecycle (what is reset, spawned, despawned; `ConfirmClose`; `ClientMode`); leaving; `--editor` and the play-test; the tests and checks; anything left. Then **Handoff**, at most 5 lines, for M9-E1b (where the Leave goes, how "unsaved" is known, the dialog to reuse: `editor/ui/dialog.rs`).
