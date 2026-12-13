# Task M9-Qd: the Map Editor opened from the main menu draws no toolbar, panels or terrain, and its new-map step blacks the screen: find and fix (design changes 0569, 0574)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. **Agents on this code have spent their context reading: keep yours tight.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.** You may look at screenshots you take (Read a PNG), sparingly: one at a time, only when a question needs one.

## Your first command
Your worktree starts at origin/master (the editor from the menu merged: M9-E1a, M9-E1b; the QA scripts on the menus: M9-Q). Bring in M9-Qc's scripts (one commit, `7edf35cb`: `qa/menus/*.json` and its README), seed your build cache from an idle one, and build, in the background:
`git cherry-pick 7edf35cb && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a1fe9c9d8fe2e0970/target target && cargo build --workspace -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## What the Director saw (screenshots from `qa/menus/editor.json`, run with `cargo run -- --menu --no-record --input-script qa/menus/editor.json` after `mkdir -p target/qa-menus`, 1280x720)
1. **`editor_open.png`** (the Map Editor clicked on the main menu): the editor's frame only: an empty top bar (no toolbar buttons), empty left and right panels (no tools, presets or lists), the map area black with one small blue square in its middle; no terrain.
2. **`editor_changed.png`** (after the H tool and a click on the map): the same empty bars and panels; one grey tile with the blue "S1 start" marker; the rest black.
3. **`editor_new_map_dialog.png`** (after Ctrl+N; on a changed map the first Ctrl+N only warns "do that again", see the script) and **`editor_new_map_closed.png`** (after Escape): **the whole screen black**, bars and panels gone.
The front end's tests (`crates/game/tests/front_end/map_editor.rs`) pass because they check resources and entities, not what is drawn.

## As built (M9-E1a, M9-E1b)
`crates/game/src/editor.rs`: `EditorPlugin` always added, its systems gated by `in_state(AppScreen::Editor)`; `enter_editor` on `OnEnter(Editor)` (every editor resource inserted fresh, `ClientMode::Editor`, `EDITOR_INSETS`, a preview sim paused at tick 0, the camera at the local player's start view; the `--editor` start on the first entry, else `EditorStart::new_map`); `leave_editor` on `OnExit` (resources removed, `ClientMode::Game`, `HUD_INSETS`, `launch::idle_sim`); `spawn_editor_ui` / `spawn_overlay` moved from `Startup` to `OnEnter(Editor)`; `DespawnOnExit(AppScreen::Editor)` on every UI and overlay root and each slot label; `EditorDoc::following(rev, …)` continuing revisions across entries; `ui::lists::rebuild` forgetting what it showed when a list is newly added; `place_slot_labels` respawning its labels. The new-map dialog: `editor/ui/dialog.rs` (`NewMapDialog`), its action in `editor/actions.rs` / `editor/document.rs`.

## Goal
1. **Find the causes, comparing with `--editor`**, which M9-E1a said is unchanged: take the same first shot with `--editor` (see `docs/architecture/qa-mode.md` for the editor's QA flags: `--editor-script`, screenshots), and say whether `--editor` draws its toolbar, panels and terrain. Likely places: systems that build the toolbar, tools, presets, lists or the terrain still in `Startup` (or keyed to a first frame or a resource's insertion that now happens before or without them), so that from the menu they never run; and for the black screen, the new-map action changing state, despawning the camera or the UI (`DespawnOnExit`), or re-entering `AppScreen::Editor`.
2. **Fix them** so the editor opened from the menu draws exactly what `--editor` draws (the toolbar with its buttons, the tools, the panels, the map's terrain), on the first entry and on a second one; and the new-map dialog opens over the editor and closes back to it.
3. **Tests that would have caught it:** in `crates/game/tests/front_end/map_editor.rs`, check the editor's toolbar buttons, tool palette and terrain exist after a menu entry and after a second entry (the entities the drawing needs, e.g. the toolbar's button entities with their texts, the terrain's mesh or tiles: whatever `--editor`'s own tests check), and that the new-map dialog opens and closes with the editor's UI and camera still there.
4. **Shots for the Director:** run `qa/menus/editor.json` again and list its files (as M9-Qc's README says); if the script needs a step changed to reach the same screens, change it.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs` (re-bless with `UPDATE_DOCS=1` if they must change; revert `docs/playtest/placeholders.md`, which must not change).

## Running beside you
- **The client's Shift forms for casts** (`crates/game/src/command_ui/`). Keep out of those.

## Commit
Two commits: M9-Qc's cherry-picked scripts as they are, and yours on top: `M9-Qd: the Map Editor opened from the main menu draws its toolbar, panels and terrain; its new-map dialog keeps the editor (0569, 0574)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The QA harness** (its pointer clicks on the editor's buttons: another phase), **the editor's tools and dialogs** beyond what the fix needs, **the sim**.
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`; screenshots never committed.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a run finish), and don't leave cargo or game runs going when you report.

## Report
At most 8 lines: what `--editor` draws in the same shot; each cause found and its fix; the tests added; the checks (each, green or not); anything left. Then **Handoff**, at most 5 lines, for the Director's shots (the command and what each shot should show now).
