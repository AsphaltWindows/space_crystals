# Task M21-C1b2: turning placed objects in the Arena, and removals never refused

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take the phase's work in progress (one commit, never compiled), seed your build cache from M21-C1b's worktree, and build it with its unit test, in the background:
`git cherry-pick 68aa8ccc0 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a961284622fc93f78/target target && cargo test --workspace --lib orientation 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -30`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md`, section "Setup" (its Placement by hand bullet). Yours: placed objects moved during setup, the normal placement rules applying, and turned as structures are in the map editor, a new one facing east until turned (`core/arena.md > Setup`).

Already in master: placing, selecting and deleting (`crates/game/src/editor/arena/placing.rs`: `arena_object_at`, `Selection::ArenaObject { side, index }`), each refused with the sim's reason when it adds a problem; the sim's `ArenaObject::facing: Rotation` (a unit's: east turned clockwise by quarter turns, `Rotation::R270` facing north) and `orientation: BuildingOrientation` (a structure's, as a map's spawns have it), both given to the fight.

## What the Director decided (technical; line numbers drift: code from them, trace only what then fails)
`G/` is `crates/game/src/`, `T/` is `crates/game/tests/`. The Arena's turning (and, in the next batch, moving) goes in a new `G/editor/arena/moving.rs`, which `G/editor/orientation.rs`' module doc already cites.
- **Turning, as the map editor turns structures** (the key and the button it turns with): a unit's `facing` turns a quarter (`Turn::apply_facing`, done); a structure's `orientation` as a map's. With Place, Turn turns the object about to be placed: `EditorTools` gains `facing: Rotation`, kept for the next placements, east until turned. With Select, Turn turns the selected object: one undo step, refused with the sim's reason when it adds a problem.
- **A removal is never refused**: deleting a placed object already isn't checked; removing an occupant is, through `edit_arena_object`, which compares the problems before and after and so reads a later occupant's problem, at its shifted index, as new. No problem the sim checks can come from a removal.
- **Not yours in this batch**: moving (the next batch's), the docs, the sim.

## What is done (the phase's commit, never compiled)
`G/editor/orientation.rs`: `Turn::apply_facing` turns a unit's facing a quarter either way, and the map editor's two mirror keys (F, Shift+F) mirror it as seen (accepted by the Director); `facing_name` (east, south, west, north); the unit test `a_facing_turns_by_quarters_and_flips_as_seen`.

## The map (from M21-C1b)
- `EditorTools` (`G/editor/tools.rs` about 139 and 156): `facing: Rotation`, `Rotation::R0` by default.
- `place_arena_object` (`G/editor/arena/placing.rs` about 80): a unit placed with `facing: tools.facing`.
- `Editor::turn` (`G/editor/layouts.rs` about 250): on an Arena document, with Place it turns `tools.facing` for a unit kind, `tools.orientation` for a structure; with Select it turns the selected object through `edit_arena_object` (`G/editor/arena/object.rs` about 375), a structure re-snapped about its centre (`objects::spawn_rect(..).center()`, `objects::dragged_spawn`).
- `edit_arena_object`: call `finish_gesture()` at its top, so an edit during a drag never writes a mid-drag position.
- The key and the button enabled in the Arena with Place, or with Select and an object selected: `report_placing` (`G/editor/input.rs` about 93; it needs `Res<EditorDoc>` and `Res<EditorSelection>`) and `EditorAction::Turn` in `is_enabled` (`G/editor/ui.rs` about 262).
- The turn row (`turn_row()`, `G/editor/ui/starting.rs` about 41) under the Arena's Selection section (`G/editor/arena/layout.rs` about 126); the facing in the selection's text (`G/editor/ui/texts.rs` about 302) and in the Place text (about 196), if each is a line or two.
- `remove_arena_occupant` (`G/editor/arena/object.rs` about 355): edits the document directly (one undo step), unchecked.
- No placeable structure has a footprint longer one way than the other, so a real turn never changes the tiles covered: the refusal is tested with a Barracks (3 by 2) set in the document directly at tile (20, 30) and a Bunker at (21, 32); turned about its centre, the Barracks covers (21, 32).

## Goals, in this order (amend your commit after each)
1. **Built**, the unit test green.
2. **Turning**, with Place and with Select, as mapped.
3. **Removals never refused**.
4. **The tests** (`T/arena/moving.rs`, registered in `T/arena/main.rs`): a unit placed after one turn faces south, and the next one placed keeps that facing; a selected unit turned, one undo step; a selected structure turned, its orientation changed; the Barracks' turn refused with the reason, the document unchanged; the fight starts each unit with its facing (`core/arena.md > Setup`); a setup saved and loaded keeps the facings (in a temporary `ArenaDir`); in a setup with a problem in a later occupant (set in the document directly), removing the first occupant accepted; likewise deleting an earlier object with a problem in a later one. Then `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, and the Arena's and the editor's tests (`cargo test --workspace --test game -- arena:: editor::`) green.
Your commit keeps `WIP ` at the start of its subject: moving, the docs and the full checks are the next batch's.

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
- turning: what turns how with Place and with Select, and how the key and the button are enabled;
- removals;
- anything done otherwise than decided, and why;
- the tests, each green or not; fmt; clippy;
- any gap;
- a map for moving (the gesture's start, drag and drop; what to reuse), as you found it.
