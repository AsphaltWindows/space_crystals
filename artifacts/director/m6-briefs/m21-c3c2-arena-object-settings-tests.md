# Task M21-C3c2: a placed object's settings: the tests, the docs, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take the phase's work in progress (one commit: the object's panel, energy and augmentation, building clean, never tested), seed your build cache from M21-C3c's worktree, and run its unit test and the Arena's client tests, in the background:
`git cherry-pick cac2aa69a && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-acfd3403d4e397686/target target && cargo test --workspace --lib object:: 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -30 && cargo test --workspace --test game arena:: 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -30`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md`, sections "Setup" (its Research per side bullet, the Cults' part) and "Vision and energy" (its Casters' starting energy bullet). Yours: a caster's starting energy, set by selecting it and typing a value from 0 to its maximum, its normal start shown until changed (`core/arena.md > Vision and energy`); a placed Cults unit's Enhanced Constitution and Improved Metabolism, each on or off (`core/arena.md > Setup`). Occupants are the next phase's.

Already in master: the sim's side, `ArenaObject { energy: Option<u32>, augmentation: Augmentation, .. }` (`crates/sim/src/scenario/arena.rs`; `None` is the kind's start, `crate::energy::start`; an augmentation's strength follows the side's Temple levels), checked by `Scenario::arena(..).validate()` and given to the fight; the setup screen with Select picking a placed object (`Selection::ArenaObject { side, index }`), its research panel and totals (the army's counts each Cults unit's augmentations).

## What the Director decided (technical; line numbers drift: code from them, trace only what then fails)
`G/` is `crates/game/src/`, `T/` is `crates/game/tests/`.
- **The object's panel**, on the model of the map editor's values of a selected spawn (`SpawnFieldList`, `rebuild_spawn_fields`, `G/editor/ui/lists.rs` about 351; `EditorAction::SetSpawnSettings`): while a placed object is selected, the Arena's screen shows its kind and its settings, in view at 1280x720; nothing when none is selected or the kind has no settings.
- **Energy**, for a kind with energy: a number field (the editor's `text_field`, `G/editor/ui/fields.rs`) showing `ArenaObject::energy`, or the kind's start while `None`; a typed value from 0 to the kind's maximum sets it, one undo step; a value outside, or not a number, is refused with the reason in the status line, the field showing the value kept.
- **Augmentation**, for a Cults unit that can be augmented: Enhanced Constitution and Improved Metabolism, two buttons each on or off (lit by `UiState::is_lit`), each change one undo step.
- Each is an undoable document edit (`EditorDoc::edit_arena`) through new Arena-only `EditorAction`s, refused with the sim's reason when it adds a problem (as placing is).
- **Not yours**: occupants (the next phase), moving and turning objects, the sim.

## What is done (the phase's commit; `cargo build --workspace --all-targets` clean)
- `G/editor/arena/object.rs` (new): `ObjectPanel`, a box of its own over the ground's bottom-left corner (left `LEFT_PANEL_VH + 1`, bottom `STATUS_VH + 1`), in view at 1280x720 whatever the right panel scrolls to (accepted by the Director); `spawn_object_panel` (called from `layout.rs`' `spawn_arena_ui`), `rebuild_object_panel` (in `ui.rs`' ArenaSetup set). It shows the kind and side, an Energy field (`TextField::ArenaEnergy { side, index }`, "0 to N", `max_energy` adding the side's research) and the two Augmentation buttons (`small_button`), and is `Display::None` with nothing selected or a kind without settings. Its unit test `object::tests::a_disciples_settings`, never run.
- Two Arena-only actions, `EditorAction::SetArenaEnergy { side, index, energy }` and `ToggleArenaAugmentation { side, index, augment: Augment }`, through `Editor::edit_arena_object`: one undo step; a change that gives the setup a new `Scenario::validate` problem is refused with "Can't set the {kind}'s {what}: {the sim's reason}". A text that isn't a whole number is refused in `TextField::commit` (`G/editor/ui/fields.rs`; `FieldContext` has `arena: Option<&ArenaStart>`). `UiState::is_lit` lights the Augmentation buttons (`Augment::is_on`).

## The map for the tests (from M21-C3c)
- Typing into a field: copy `type_into` and `field_text` from `T/editor/review.rs` (about 58 to 73), `app.init_resource::<InputFocus>()`, and commit by clearing `InputFocus` before the next `app.update()`.
- The fight and saving: as `T/arena/research.rs` (about 181) does (`start` from `T/arena/after.rs` about 88); the fight's energy is in fixed point (`energy::ONE`).
- Undo clears the selection (`undo` in `G/editor/actions.rs`), so the panel hides after Undo: check the document's values there.

## Goals, in this order (amend your commit after each)
1. **The unit test and the Arena's tests green**; fix what they find (a few lines yours, said in your report; anything larger, report it with a map).
2. **The tests** (`T/arena/settings.rs`, registered in `T/arena/main.rs`): a placed Disciple selected shows its start; its energy set to 200 by typing, it starts the fight with 200 (`core/arena.md > Vision and energy`); a value above its maximum refused with the reason, the document unchanged; a text that isn't a number refused; a Cults unit's two augmentations on and off, the army's total following; a kind without settings shows no panel; Undo of each; a setup saved and loaded keeps them (in a temporary `ArenaDir`).
3. **The docs**: `docs/architecture/map-editor.md`'s Arena part (the object's panel); `docs/playtest/game-flow.md`'s Arena (setting energy and augmentation; its list of what isn't there yet updated). Markdown lines at most 120 characters, a code span never split across lines.
4. **The checks**: the full run (`cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep -c FAILED`, `grep -c 'test result'`, `grep FAILED` on it), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --test sim_game design_citations`, `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves); the subject without `WIP `.

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `M21-C3c: a placed object's settings: a caster's energy, a Cults unit's augmentation`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The Arena's types and rules** (the sim), **prices**, **the AI**: other phases'. **Any number** in the defs.
- **The map editor on a map**: unchanged; every editor test keeps its expectations.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines:
- the tests, and anything in the code they found wrong;
- the docs; the checks, each green or not;
- any gap;
- what is left, as a map for the next agent.
