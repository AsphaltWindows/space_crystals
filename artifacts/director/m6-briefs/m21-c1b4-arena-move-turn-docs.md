# Task M21-C1b4: moving and turning in the Arena: the help, the docs, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take the phase's work in progress (one commit: turning, moving and removals, their 13 tests green), seed your build cache from M21-C1b3's worktree, and run clippy and the Arena's and the editor's client tests, in the background:
`git cherry-pick 9de372772 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a51c21b0c20e1de84/target target && cargo clippy --workspace --all-targets -- -D warnings 2>&1 | grep -E '^(error|warning)' -A7 | head -30 && cargo test --workspace --test game -- arena:: editor:: 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -30`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md`, section "Setup" (its Placement by hand bullet). Yours: placed objects moved during setup, the normal placement rules applying, and turned as structures are in the map editor, a new one facing east until turned (`core/arena.md > Setup`).

Already in master: placing, selecting and deleting (`crates/game/src/editor/arena/placing.rs`: `arena_object_at`, `Selection::ArenaObject { side, index }`), each refused with the sim's reason when it adds a problem; the sim's `ArenaObject::facing: Rotation` (a unit's: east turned clockwise by quarter turns, `Rotation::R270` facing north) and `orientation: BuildingOrientation` (a structure's, as a map's spawns have it), both given to the fight.

## What is done (the phase's commit; `T/arena/moving.rs`' 13 tests green)
- **Turning**: with Place, the turn keys (R, Shift+R, F, Shift+F) and the turn buttons turn the structure or the unit about to be placed (a unit's facing east by default, kept for the next placements); with Select and an object selected they turn it (one undo step, refused with the sim's reason), so with an object selected F mirrors it instead of choosing Fill (accepted by the Director).
- **Moving**: with Select, a press on a placed object selects and grabs it; a drag moves it with its occupants, snapped to the tiles; the drop is one undo step, refused with the sim's reason when it gives the setup a problem it hadn't with the object where it was, the object then back (`G/editor/arena/moving.rs`: grab about 99, move about 116, drop about 136; `GestureKind::MoveArenaObject`, `G/editor/gesture.rs` about 52).
- **Removals** never refused: deleting an object (it ends a drag first) and removing an occupant (`remove_arena_occupant`, unchecked). Placing, a drop and an object's settings share one check, `placing::new_problem` (`G/editor/arena/placing.rs` about 42), the object's own problem first.

## Goals, in this order (amend your commit after each)
1. **Clippy clean; the Arena's and the editor's tests green.** A finding in the code: fix it if a few lines and say so; anything larger, report it with a map.
2. **The Arena's F1 help** (`arena_help_text`, `G/editor/ui/texts.rs` about 106 to 148): turning with Place and with Select (the keys), F with an object selected, a drag to move; its lines at most 72 characters, as the rest.
3. **The docs**: `docs/architecture/map-editor.md`'s Arena part: its Placing bullet (about 79 to 84: a press with Select grabs; a delete never refused), new Turning and Moving bullets, and the lines on an object's settings (about 118 to 119: a removal is never refused and doesn't go through `edit_arena_object`; `placing::new_problem` is the shared check); `docs/playtest/game-flow.md`'s Arena part (turning and moving; its list of what isn't there yet updated). Markdown lines at most 120 characters, a code span never split across lines, no quoted passage (describe a UI label, don't quote it).
4. **The checks**: the full run (`cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep -c FAILED`, `grep -c 'test result'`, `grep FAILED` on it), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --test sim_game design_citations`, `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves); the subject without `WIP `.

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
At most 8 lines:
- the help; the docs;
- the checks, each green or not, and anything they needed;
- any gap.
