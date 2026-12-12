# Task M9-E1a2: finish M9-E1a (the Map Editor from the main menu and back): build, test, fix, check

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work": its rules on reading, tests, comments, context and handoff apply. Then M9-E1a's brief, for its goal, design and rules: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m9-e1a-editor-from-menu.md` (skip its "Your first command"). Don't read `ARCHITECTURE.md`, the plans or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); **don't read the whole diff**: read what an error or a failing test points at. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -60`). Start no timers or sleeps of your own. **Compile after each fix; amend after each step that compiles.**

## Your first command
Your worktree starts at origin/master. Bring in M9-E1a's work-in-progress (one commit, `f7d59d7e`), seed your build cache from an idle one, and build, in the background:
`git cherry-pick f7d59d7e && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aa2118b2ddfae91d3/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## What M9-E1a wrote (its report; **never compiled; no test has run**)
- **Entering:** the menu's Map Editor enabled (`MainMenuButton::enabled()` gone; `menu_button` passed `true`), setting `AppScreen::Editor`; `editor::enter_editor` on `OnEnter(Editor)` opens the `--editor` start (`EditorStart`, from the `EditorEntry` resource on the first entry) or `EditorStart::new_map(config)` (`files::new_map(NEW_MAP_NAME)` with the command line's `SimConfig`, the default maps dir, player 1).
- **Lifecycle:** `EditorPlugin { first, config }` always added, every system gated by `in_state(AppScreen::Editor)` (the EditorSystems sets, the UI's and overlay's Present systems; `spawn_editor_ui`/`spawn_overlay` moved from `Startup` to `OnEnter(Editor)` after `enter_editor`). `enter_editor` inserts every editor resource fresh, `ConfirmClose`, `ClientMode::Editor`, `EDITOR_INSETS`, a preview sim paused at tick 0, the camera at the local player's start view. `leave_editor` (`OnExit`) removes them all, `ConfirmClose` included, sets `ClientMode::Game` and `HUD_INSETS`, and calls a new `launch::idle_sim` (which `quit_to_menu` now uses too). `start_game` and `start_playback` set `ClientMode::Game`. Every UI and overlay root and each slot label has `DespawnOnExit(AppScreen::Editor)`. A new `EditorDoc::following(rev, …)` continues revision numbers across entries; `ui::lists::rebuild` takes `Query<(Entity, Ref<L>)>` and forgets what it showed when the list is newly added; `place_slot_labels` respawns its labels when their count doesn't match.
- **Leaving:** a new `EditorAction::Leave` (allowed while the new-map dialog is open) and a toolbar button "Main Menu"; `Editor::leave` (`editor/document.rs`) sets `NextState(MainMenu)`, discarding unsaved changes.
- **`--editor` and the play-test:** `build_app` always inserts `ClientMode::Game` and passes `first` for `--editor`; the play-test code unchanged (it stays on the Editor screen).
- **Tests, unrun:** `crates/game/tests/front_end/map_editor.rs` (four: open and leave; a fresh second entry; a play-test via Open of `a_good.json`; a game and a replay after the editor), registered in `tests/front_end.rs`; five helpers in `front_end/custom_game.rs` made `pub(super)`. **Docs:** `docs/architecture/front-end.md`' "### Map Editor", `docs/architecture/map-editor.md`' "Entering and leaving".
- **Its risks, to check first:** `enter_editor` is `pub(crate)` but referenced as `super::enter_editor` from `editor/ui.rs` and `editor/overlay.rs`, and its doc links name the private `EditorEntry` (a rustdoc warning?); `.run_if(editing)` on a tuple of sets in `configure_sets` (may need `in_state(...)` twice, or `distributive_run_if`); `EditorDoc::following`'s struct-update syntax; `assert_left` expects the idle map's name "Empty 32x24" (a guess: check it); editor tests may assume revision 0 at the start (now 1), or `ClientMode::Editor` inserted at build.

## Goal, in this order
1. **Build the workspace** and fix its errors (the library first, then the tests). Amend.
2. **The tests green:** `cargo test -p space_crystals --test game front_end::map_editor`, then the editor's own (`cargo test -p space_crystals --test editor`, and the lib's `editor::` tests), then the front end's and the HUD's (`--test game front_end:: game_end:: replay::`), fixing what fails (a wrong scene: fix the test; a wrong rule: fix the code as M9-E1a's brief says). Amend after each.
3. **The end checks, once each:** `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs` (re-bless with `UPDATE_DOCS=1` if they must change; revert `docs/playtest/placeholders.md`, which must not change).

## Running beside you
- **The Shield Battery's finisher** (`crates/sim/src/regeneration_field*`, the client's `command_ui/`, `combat_effects/stasis_looks*`, `hud/info_panel/hint.rs`). Keep out of those.

## Commit
Amend M9-E1a's commit as you go; at the end its subject is `M9-E1a: the Map Editor from the main menu and back: its lifecycle (0569, 0574)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The unsaved-changes question on leaving** (M9-E1b), **the sim**.
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only M9-E1a's commit, which is yours to finish.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: what failed and what you fixed; the existing tests that changed and why; the checks (each, green or not); anything left. Then **Handoff**, at most 5 lines, for M9-E1b (where the Leave goes, how "unsaved" is known, the dialog to reuse).
