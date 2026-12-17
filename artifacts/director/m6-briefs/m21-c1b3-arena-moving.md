# Task M21-C1b3: moving placed objects in the Arena; the phase's docs and checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take the phase's work in progress (one commit: turning and removals, their 8 tests green, never formatted), seed your build cache from M21-C1b2's worktree, format, and run the Arena's and the editor's client tests, in the background:
`git cherry-pick 55565e467 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a821b0764f9f412d4/target target && cargo fmt --all && cargo test --workspace --test game -- arena:: editor:: 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -30`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md`, section "Setup" (its Placement by hand bullet). Yours: placed objects moved during setup, the normal placement rules applying, and turned as structures are in the map editor, a new one facing east until turned (`core/arena.md > Setup`).

Already in master: placing, selecting and deleting (`crates/game/src/editor/arena/placing.rs`: `arena_object_at`, `Selection::ArenaObject { side, index }`), each refused with the sim's reason when it adds a problem; the sim's `ArenaObject::facing: Rotation` (a unit's: east turned clockwise by quarter turns, `Rotation::R270` facing north) and `orientation: BuildingOrientation` (a structure's, as a map's spawns have it), both given to the fight.

## What the Director decided (technical; line numbers drift: code from them, trace only what then fails)
`G/` is `crates/game/src/`, `T/` is `crates/game/tests/`.
- **Moving**: with Select, dragging a placed object moves it, as the Layout tool's drag moves a starting object; its occupants go with it. The drop is one undo step, refused with the sim's reason when it gives the setup a problem it hadn't with the object where it was, the object then back where it was.
- **A delete during a drag**: `delete_arena_object` ends the gesture first, as `edit_arena_object` now does, since a delete shifts the later objects' indexes.
- **Not yours**: the ghost with its verdict, the outlines and the problems list (the next phase), the sim.

## What is done (the phase's commit: turning and removals; its 8 tests in `T/arena/moving.rs` green)
- With Place, the turn keys (R, Shift+R, F, Shift+F) and the turn buttons turn `tools.orientation` for a structure or `EditorTools::facing` for a unit (east by default, kept for the next placements). With Select and an object selected, `turn_arena_object` (`G/editor/arena/moving.rs`) turns it through `edit_arena_object` (one undo step, refused with the sim's reason; a structure re-snapped about its centre). `Editor::turn` hands an Arena document to `turn_arena`. `moving::turn_enabled` enables both the key (`report_placing`, `G/editor/input.rs`) and the buttons (`is_enabled`, `G/editor/ui.rs`); with an object selected the turn keys turn it, so F mirrors it there instead of choosing Fill (accepted by the Director). The turn row sits under the Arena's Selection section; the Place text and the selection's text name the facing (`moving::turn_name`).
- `remove_arena_occupant` edits the document directly, unchecked; `edit_arena_object` (`G/editor/arena/object.rs` about 377) is `pub(super)` and ends the gesture at its top.

## The map for moving (from M21-C1b and C1b2)
- The Layout tool's drag: `press_layout` (`G/editor/layouts.rs` about 271) opens an edit with `doc.begin_edit()` and starts `GestureKind::MoveLayoutObject { slot, faction, index, offset }` (`G/editor/gesture.rs` about 43; its drag about 150); `finish_gesture` (about 160) ends the open edit.
- The Arena's: a `GestureKind::MoveArenaObject { side, index, from, offset }` beside it, started on a press that hits an object in `select_arena_object` (`G/editor/arena/placing.rs` about 111); the drag moves the object through `EditorDoc::arena_mut()` (`G/editor/doc.rs` about 139), snapped with `objects::dragged_spawn` as `moving::turned` (`G/editor/arena/moving.rs` about 32) does.
- The drop, in `finish_gesture`: the setup's problems with the object at `from` against those with it where it is, the moved object's own first, as `place_arena_object` checks a placement (a shared helper for the two is welcome); refused: `doc.cancel_edit()` and the reason in the status line.
- `delete_arena_object` (`G/editor/arena/placing.rs` about 117): `finish_gesture()` first.

## Goals, in this order (amend your commit after each)
1. **Formatted**; the Arena's and the editor's tests green; `cargo clippy --workspace --all-targets -- -D warnings` clean.
2. **Moving**, as mapped, and the delete ending the gesture.
3. **Moving's tests** (in `T/arena/moving.rs`): a drag moves a unit, one undo step; a drag moves a structure, snapped to the tiles, its occupants with it; a drag into an overlap, and one onto blocked ground, refused with the reason, the object back where it was; the fight starts a moved unit where it was dropped.
4. **The docs**: `docs/architecture/map-editor.md`'s Arena part (turning with Place and with Select, the keys and the buttons, F with an object selected, moving, removals never refused); `docs/playtest/game-flow.md`'s Arena (turning and moving; its list of what isn't there yet updated). Markdown lines at most 120 characters, a code span never split across lines, no quoted passage (describe a UI label, don't quote it).
5. **The checks**: the full run (`cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep -c FAILED`, `grep -c 'test result'`, `grep FAILED` on it), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --test sim_game design_citations`, `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves); the subject without `WIP `.

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `M21-C1b: moving and turning placed objects in the Arena`. Its message ends with:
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
At most 12 lines:
- moving: the drag, the drop and its refusals;
- anything done otherwise than decided, and why;
- the tests; the docs; the checks, each green or not;
- any gap;
- what is left, as a map for the next agent.
