# Task M21-C2b2: Arena setups saved and loaded: the screen, unsaved changes, the tests

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take M21-C2b's work in progress (one commit: the setup's file, unit-tested), seed your build cache from its worktree, and run the Arena's client tests, in the background:
`git cherry-pick aa939be5d && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a58345fa9ba4157b5/target target && cargo test --workspace --test game arena:: 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -30`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md`, section "After a fight" (its last bullet). Yours: Save and Load setups by name (`core/arena.md > After a fight`). What a setup holds: the ground and each side's faction, research and placed objects with their facing, occupants and energies (`core/arena.md > Setup`, `> Vision and energy`), all in the sim's `ArenaStart` already, and the fight choices (`> The fight`).

Already in master: the setup screen (`crates/game/src/editor/arena/`), the setup document (`EditorDoc` of `DocKind::Arena`: its ground and its `ArenaStart`), `ArenaFight` (the side played and the AI's mode, a resource outside the document), the results, Restart and Edit (`editor/arena/after.rs`; `KeptArena { ground, start, fight }` in `editor/arena/start.rs`).

## What the Director decided (technical; line numbers drift: code from them, trace only what then fails)
`G/` is `crates/game/src/`, `T/` is `crates/game/tests/`.
- **The file**: pretty JSON in `arena/<slug>.json` at the repository root, git-ignored as `replays/` is (`/arena/` in `.gitignore`): a version, the ground (`MapDef`) embedded, the start (`ArenaStart`, serde already) and the fight choices (`ArenaFight` gains serde, its mode through `CombatModeDef`, `G/editor/arena/fight.rs` about 52). A file of another version, or one that doesn't parse, is refused with a message in the status line (what else is refused: below, What is done). Its functions go beside the map's (`G/editor/files.rs`: `default_maps_dir` about 23, `list_maps` 33, `load` 46, `save` 52 with `write_atomically`, `path_for_new_map` about 106): `default_arena_dir`, the setup's load and save.
- **The name**: a setup's name is its ground's name (`MapDef::name`), edited as a map's is (`EditorAction::SetName`; `TextField::MapName`, `G/editor/ui/fields.rs` about 31 and 179; `set_name`, `G/editor/document.rs` about 97). A new setup saves to `arena/<slug>.json` from it, numbered when taken (`path_for_new_map`); a setup loaded or saved once saves back to its own file (`EditorDoc::path`, `mark_saved`).
- **The actions are the map editor's**: `Save`, `Open(PathBuf)`, `SetName` and `RefreshFiles` fit the Arena document too (`EditorAction::map_only`, `G/editor/actions.rs`), and `save` and `open` (`G/editor/document.rs` about 21 and 64) pick the file's form by the document's kind. The saved setups are listed as maps are (`EditorFiles { dir, maps }`, `G/editor/state.rs` about 86 to 115; `FileList`, `rebuild_files`, `G/editor/ui/lists.rs` about 47 and 321); the Arena's entry (`enter_arena`, `G/editor/arena.rs`) points it at `arena/`.
- **The screen** (`G/editor/arena/layout.rs`): Save in the toolbar; in the left panel, a Setup section with the name field and the list of saved setups (a click on one loads it), built by the code the map editor's panels use (`G/editor/ui/layout.rs`: the name field about 281, the files list about 322).
- **Loading** replaces the whole setup: the ground, the start and the fight choices; the undo history starts again; the side being placed and the selection reset. Saving writes the fight choices too. A change of the side played or the AI's mode marks the setup unsaved (still not undoable).
- **Edit after a fight**: `KeptArena` keeps the setup's file and whether it was unsaved, so a setup loaded, fought and edited still saves back to its own file.
- **Unsaved changes** (a design question is open: proceed on this, marked `Placeholder (Q0305)` where the rule is decided): as the map editor guards a map. Load and closing the window need a second click (`Editor::confirmed`, `G/editor/document.rs` about 46). Main Menu opens the leave dialog, Save, Discard or Cancel (`leave` about 276 skips it for a setup today; `LeaveSave`, `LeaveDiscard`, `LeaveCancel` are map-only actions; the dialog must show on the Arena's screen too).
- **Not yours**: dragging and turning, the research panel, prices, the sim (the file uses its types as they are); the map editor's own files and their tests unchanged.

## What is done (M21-C2b's commit; its unit tests pass: `cargo test --workspace --lib editor::files`, 8 of 8)
- `G/editor/files.rs`: `default_arena_dir` (sharing `at_root` with `default_maps_dir`), `ArenaSetup { ground, start, fight }`, `ARENA_FILE_VERSION` (1), `load_arena`, `save_arena` (pretty JSON, the version first, written atomically). Load refuses a file it can't read, another version or none, one that doesn't parse, and a setup the screen can't show (not two sides, or a side played it hasn't). **Accepted by the Director**: a setup with the sim's problems loads, and the problems are warned about, as a map's are: the editor can save such a setup (a terrain stroke under a placed unit isn't guarded), and refusing it would lock the player out of their own file.
- `ArenaFight` has serde (`G/editor/arena/fight.rs`), its mode through `CombatModeDef`; `layout::SIDES` is public.
- `.gitignore` has `/arena/`, anchored (the bare form ignored `crates/game/src/editor/arena/` and both `tests/arena/` folders).

## The map for what is left (from M21-C2b's survey)
- **Actions**: take `Save`, `Open`, `SetName`, `RefreshFiles` and the three `Leave*` actions out of `EditorAction::map_only` (`G/editor/actions.rs` about 205; update its doc comment).
- **Save and Load**: `save` (`G/editor/document.rs` about 21) and `open` (about 64) branch on `doc.kind()` to Arena methods. Loading replaces the document, the `ArenaFight` resource, the selection, the gesture and the side and kind being placed (`tools.side`, `tools.kind`), then warns of the first `Scenario::validate` problem.
- **`KeptArena`** (`G/editor/arena/start.rs` about 30) gains `path` and `unsaved`; its literals in `T/arena/after.rs` (about 76 and 152) and `T/arena/start.rs` (about 149) take the new fields.
- **The folder**: `enter_arena` (`G/editor/arena.rs` about 36) inserts `EditorFiles::new(dir)`, the dir from a lasting resource (e.g. `ArenaDir`, `default_arena_dir()` by default) that tests set to a temporary folder.
- **The screen** (`G/editor/arena/layout.rs`): Save in `spawn_toolbar`; a Setup section with `field_row` (private today, `G/editor/ui/layout.rs` about 258), `text_field(TextField::MapName, ..)`, `(FileList, list_node())` and its `PanelText::File` text (it says `maps/`: `G/editor/ui/texts.rs` about 341); `rebuild_files` (`G/editor/ui/lists.rs` about 321) says "No maps yet": the Arena's words for both.
- **Unsaved changes**: `EditorDoc` (`G/editor/doc.rs`) gains a flag for changed fight choices that `is_dirty` includes and `mark_saved` clears, set by `set_played_side` and `set_combat_mode` (`fight.rs`; update its module doc; `T/arena/entry.rs` about 226 asserts today that the choices leave the setup clean: flip it). The window's close: insert `ConfirmClose` in `enter_arena`. Main Menu: `leave` (`document.rs` about 276) opens the dialog for a setup too; spawn `spawn_leave_dialog` on the Arena's screen (it is `DespawnOnExit(AppScreen::Editor)` and says "this map": `G/editor/ui/dialog.rs` about 138 and 174). `T/arena/main.rs` (about 145 to 200) expects leaving at once and no `ConfirmClose`: update it. The rule's mark: `Placeholder (Q0305)`.

## Goals, in this order (amend your commit after each)
1. **Save, Load and the name** on the Arena's screen, by the map editor's actions; `KeptArena` keeping the file; the folder settable; the existing Arena tests green.
2. **Unsaved changes** guarded as the map editor's (Load and closing the window asked twice; Main Menu's dialog); the fight choices count; the existing Arena and editor tests green, updated where they assert the old rule.
3. **The tests** (`T/arena/files.rs`, registered in `T/arena/main.rs`; temporary folders as `T/editor/main.rs` about 37 makes them): a setup saved under its name and loaded back the same (the ground, the sides, the objects, the fight choices); a new setup saved to `<slug>.json`, numbered when taken; a setup loaded, fought and edited saves back to its own file; Load over unsaved changes asked twice; Main Menu over unsaved changes opens the dialog, and its Save writes the file and leaves; a bad file refused with a message; a setup with a problem loads with the warning.
4. **The docs**: `docs/architecture/map-editor.md`'s Arena part (the setup's file, Save and Load, unsaved changes); `docs/playtest/game-flow.md`'s Arena (saving and loading by name, unsaved changes; its list of what isn't there yet updated).
5. **The checks**: the full run (`cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep -c FAILED`, `grep -c 'test result'`, `grep FAILED` on it), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --test sim_game design_citations`, `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves); the subject without `WIP `.

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `M21-C2b: Arena setups saved and loaded by name`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The Arena's types and rules** (the sim), **prices**, **the AI**: other phases'. **Any number** in the defs.
- **The map editor on a map**: unchanged; every editor test keeps its expectations.
- **The design.** A gap or contradiction goes in your report. No question numbers (besides the `Placeholder (Q0305)` mark), change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- the screen: Save, Load, the name; `KeptArena`; the folder;
- unsaved changes: what asks, and where the rule is marked;
- anything done otherwise than mapped, and why;
- the tests; the docs; the checks, each green or not;
- any gap;
- what is left, as a map for the next agent.
