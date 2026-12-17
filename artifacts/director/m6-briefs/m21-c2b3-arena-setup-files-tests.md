# Task M21-C2b3: Arena setups saved and loaded: the build, the tests, the docs, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take the phase's work in progress (one commit: the setup's file, unit-tested; the screen and the unsaved-changes guard, written and never compiled), seed your build cache from M21-C2b2's worktree, and build, in the background:
`git cherry-pick 4da3674c9 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a4852221b29ff63be/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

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

## What is done (the phase's commit)
- **The file** (unit-tested, `cargo test --workspace --lib editor::files`, 8 of 8): `G/editor/files.rs`: `default_arena_dir`, `ArenaSetup { ground, start, fight }`, `ARENA_FILE_VERSION` (1), `load_arena`, `save_arena`. Load refuses a file it can't read, another version or none, one that doesn't parse, and a setup the screen can't show (not two sides, or a side played it hasn't); a setup with the sim's problems loads, warned about, as a map does (accepted by the Director). `ArenaFight` has serde. `/arena/` is in `.gitignore`.
- **Written, never compiled** (fix what the build finds; trace only what then fails):
  - The screen: `map_only` (`G/editor/actions.rs` about 204) no longer holds Save, Open, SetName, RefreshFiles and the three Leave actions; `save` and `open` (`G/editor/document.rs`) branch on the document's kind to `save_setup` and `open_setup` in the new `G/editor/arena/file.rs`, beside `ArenaDir` (a lasting resource, `default_arena_dir()` by default). A load resets the gesture, the selection, `tools.side`, `tools.kind`, and Place goes back to Select. `EditorDoc::arena_setup` takes a path. `KeptArena` has `path` and `unsaved`; `enter_arena` reads them, lists the files of `ArenaDir` and inserts `ConfirmClose`. Save in the toolbar; a Setup section at the top of the left panel (the name, the file line, the saved setups, Refresh; `field_row` is `pub(crate)`); the files list rebuilds on both screens (`G/editor/ui.rs` about 116), "No setups yet", the file line says `arena/`.
  - Unsaved changes: `EditorDoc` has an `unsaved` flag (`mark_unsaved`; `is_dirty` includes it), set by a change of the side played or the AI's mode and by a setup coming back from its fight unsaved; Main Menu opens the leave dialog for a setup (`spawn_leave_dialog` takes the screen, a name and the question; the Arena spawns its own); the rule is marked `Placeholder (Q0305)` (in `fight.rs`'s module doc, `enter_arena`, `leave`).
  - Tests updated for the new rule: `T/arena/` main.rs, entry.rs, after.rs, start.rs, ground.rs; a unit test in `doc.rs`.

## Left
- The Arena's help (`G/editor/ui/texts.rs` about 138) says Main Menu leaves the setup at once: give it Ctrl+S, and that unsaved changes are asked about.
- **No test may write to the repository's `arena/` or `maps/`**: tests set `ArenaDir` to a temporary folder before entering the screen (as `T/editor/main.rs` about 37 makes one). After your full run, `ls arena maps 2>&1` in your worktree must find neither.

## Goals, in this order (amend your commit after each)
1. **The build** green, and the tests green: `cargo test --workspace --lib editor::`, `cargo test --workspace --test game arena::`, `cargo test --workspace --test game editor::`; the help's words.
2. **The tests** (`T/arena/files.rs`, registered in `T/arena/main.rs`): a setup saved under its name and loaded back the same (the ground, the sides, the objects, the fight choices); a new setup saved to `<slug>.json`, numbered when taken; a setup loaded, fought and edited saves back to its own file; Load over unsaved changes asked twice; Main Menu over unsaved changes opens the dialog, and its Save writes the file and leaves; a bad file refused with a message; a setup with a problem loads with the warning.
3. **The docs**: `docs/architecture/map-editor.md`'s Arena part (the setup's file, Save and Load, unsaved changes); `docs/playtest/game-flow.md`'s Arena (saving and loading by name, unsaved changes; its list of what isn't there yet updated). Markdown lines at most 120 characters, a code span never split across lines.
4. **The checks**: the full run (`cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep -c FAILED`, `grep -c 'test result'`, `grep FAILED` on it), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --test sim_game design_citations`, `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves); the subject without `WIP `.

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
- the build: what needed fixing;
- the tests, and anything in the code they found wrong;
- the docs; the checks, each green or not; the `ls arena maps` check;
- any gap;
- what is left, as a map for the next agent.
