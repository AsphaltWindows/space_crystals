# Task M9-E1b: leaving the Map Editor with unsaved changes asks first: Save, Discard or Cancel (design change 0569)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.** If the context message comes before the tests have run, hand off with everything written and compiling.

## Your first command
Your worktree starts at origin/master. Bring in M9-E1a (one commit, `cc71f0c6`, its gate pending; every check was green before its rebase), seed your build cache from an idle one (M8-SB's, master's code), and build, in the background:
`git cherry-pick cc71f0c6 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a8979e70ecdc3bee6/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design
`core/game_flow.md > Map Editor`: leaving the editor returns to the main menu; **if the map has unsaved changes, the player is asked whether to save first** (a designer reading). The choices: **Save** (then leave), **Discard** (leave without saving), **Cancel** (stay in the editor).

## As built (M9-E1a)
- **Leaving:** `EditorAction::Leave` (the toolbar's "Main Menu" button; allowed while the new-map dialog is open) runs `Editor::leave` in `crates/game/src/editor/document.rs`, which sets `NextState(AppScreen::MainMenu)` at once; the teardown is `editor::leave_editor` on `OnExit(Editor)`, so any way to the main menu tears the editor down.
- **Unsaved:** `EditorDoc::is_dirty()`. `PendingConfirmation(Option<EditorAction>)` (`editor/actions.rs`) holds a destructive action waiting to be asked a second time: `Editor::confirmed(action)` (document.rs) is today's ask-twice status warning for Open, NewMap and Quit; `apply` clears `PendingConfirmation` for every other action.
- **A click's frame:** a widget ignores a click in the frame it appears (`front_end/widgets.rs`' `use_widgets`, M9-E1a's fix), so the dialog's buttons can't take the Leave click that opens it: check your dialog's buttons go the same way.
- **The editor's tests** are modules of `--test game` (`cargo test -p space_crystals --test game editor::`, `front_end::map_editor`); there is no `--test editor`.
- **The dialog to reuse:** `crates/game/src/editor/ui/dialog.rs` (the new-map dialog, `NewMapDialog`; actions allowed while it is open: `allowed_in_dialog`). The editor's Save (grep `EditorAction::Save` and `files.rs`): how a map with no file yet is saved (a name asked, or the default name in the maps directory) is the editor's own: reuse it.
- **The window's close** goes through `ConfirmClose` and `editor/input.rs`' `close_requests` while the editor shows (its own ask-twice); leave it as it is.

## Goal
1. **Leave with no unsaved changes:** to the main menu at once (as built).
2. **Leave with unsaved changes:** a dialog (`dialog.rs`' kind, centred, modal over the editor) asks whether to save first: **Save** saves as the editor's Save does (a map without a file saved as Save would save it), then leaves; a save that fails shows its error as Save does and stays; **Discard** leaves without saving; **Cancel** (and Escape) closes the dialog and stays, the map untouched. While it is open, the other editor actions are unavailable (as the new-map dialog's are). Its texts are plain and short (list them in your report: the design gives none).
3. **Keys:** Escape is Cancel; Save and Discard have no default key (an accidental Enter mustn't discard or overwrite).

## Tests
Beside M9-E1a's (`crates/game/tests/front_end/map_editor.rs`) or the editor's own tests:
- Leave with no changes: the main menu at once, no dialog;
- a change, then Leave: the dialog; Cancel: the editor stays with the change; Escape likewise; Discard: the main menu, nothing written; Save: the map written (to a temporary maps directory), then the main menu; a second entry starts fresh;
- while the dialog is open, a tool's shortcut does nothing;
- **The docs:** `docs/architecture/map-editor.md`' "Entering and leaving" (the dialog) and `docs/architecture/front-end.md`' "Map Editor".

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs` (re-bless with `UPDATE_DOCS=1` if they must change; revert `docs/playtest/placeholders.md`, which must not change).

## Running beside you
- **The M8 phases** (the Psion's queueing: `crates/sim/src/orders*`, `sim/anchor.rs`, `sim/cast_self.rs`, `command.rs`; the client's `command_ui/`). Keep out of those.

## Commit
One commit, `M9-E1b: leaving the Map Editor with unsaved changes asks first: Save, Discard or Cancel (0569)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The window's close** (its own ask-twice stays), **the editor's other dialogs and tools**, **the sim**.
- **The design:** don't change its rules; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`; tests write maps only into temporary directories.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the dialog (where, its texts, its keys); Save of a map without a file; the tests and checks; anything left. Then **Handoff**, at most 5 lines, for M9-Q (what to look at on screen).
