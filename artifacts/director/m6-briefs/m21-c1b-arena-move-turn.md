# Task M21-C1b: moving and turning placed objects in the Arena

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and run the Arena's client tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a4e3c6ad8f9db3231/target target && cargo test --workspace --test game arena:: 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -30`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md`, section "Setup" (its Placement by hand bullet). Yours: placed objects moved during setup, the normal placement rules applying, and turned as structures are in the map editor, a new one facing east until turned (`core/arena.md > Setup`).

Already in master: placing, selecting and deleting (`crates/game/src/editor/arena/placing.rs`: `arena_object_at`, `Selection::ArenaObject { side, index }`), each refused with the sim's reason when it adds a problem; the sim's `ArenaObject::facing: Rotation` (a unit's: east turned clockwise by quarter turns, `Rotation::R270` facing north) and `orientation: BuildingOrientation` (a structure's, as a map's spawns have it), both given to the fight.

## What the Director decided (technical; the map is from a survey before the Arena's client, line numbers drift: code from them, trace only what then fails)
`G/` is `crates/game/src/`, `T/` is `crates/game/tests/`.
- **Turning, as the map editor turns structures** (`Turn`, `G/editor/orientation.rs`: `Turn::apply`, about 60 to 98; the key and the button the map editor turns with): a unit's `facing` turns a quarter (`Turn::apply_facing` beside `apply`), a structure's `orientation` as a map's. With Place, Turn turns the object about to be placed: `EditorTools` (`G/editor/tools.rs`) gains `facing: Rotation`, kept for the next placements, east until turned. With Select, Turn turns the selected object: one undo step, refused with the sim's reason when it adds a problem (a structure turned into another's footprint).
- **Moving**: with Select, dragging a placed object moves it, as the Layout tool's drag moves a spawn (`G/editor/layouts.rs`: `snap_spawn`, `dragged_spawn`, `clamp_to_map`; a `GestureKind::MoveArenaObject` beside the others, `G/editor/gesture.rs` about 27). The drop is one undo step, refused with the sim's reason when it adds a problem, the object back where it was.
- **A removal is never refused** (a placed object deleted, an occupant removed): no problem the sim checks can come from one, but comparing the setup's problems before and after it reads the later objects' or occupants' problems, at their shifted indexes, as new, and refuses it in a setup loaded with a problem. Find where each removal is checked (`edit_arena_object`, `G/editor/arena/`, and the delete path) and let removals through.
- **Not yours**: ghosts with verdicts, outlines and the problems panel (the next phase), the sim.

## Goals, in this order (amend your commit after each)
1. **Turning**, with Place and with Select; removals never refused.
2. **Moving**.
3. **The tests** (`T/arena/moving.rs`, registered in `T/arena/main.rs`): a unit placed after one turn faces south, and the next one placed keeps that facing; a selected unit turned, one undo step; a selected structure turned, its orientation changed, and a turn into another's footprint refused with the reason; a drag moves a unit, one undo step; a drag onto blocked ground or into an overlap refused, the object back where it was; the fight starts each unit with its facing (`core/arena.md > Setup`); a setup saved and loaded keeps them (in a temporary `ArenaDir`). A removal in a setup with a problem in a later object, and in a later occupant (set in the document directly), accepted.
4. **The docs**: `docs/architecture/map-editor.md`'s Arena part (moving and turning); `docs/playtest/game-flow.md`'s Arena (moving and turning; its list of what isn't there yet updated).
5. **The checks**: the full run (`cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep -c FAILED`, `grep -c 'test result'`, `grep FAILED` on it), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --test sim_game design_citations`, `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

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
- turning: with Place and Select, what turns how;
- moving: the drag and its refusals;
- anything done otherwise than decided, and why;
- the tests; the docs; the checks, each green or not;
- any gap.
