# Task M21-C3d: a structure's occupants in the Arena

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and run the Arena's client tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a77eb7612cac33d53/target target && cargo test --workspace --test game arena:: 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -30`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md`, section "Setup" (its What can be placed bullet, and the Defensive structures under it). Yours: occupants for the placed structures that hold units (`core/arena.md > Setup`), each with its own settings, as a placed unit has them (a caster's energy, `core/arena.md > Vision and energy`; a Cults unit's augmentation, `core/arena.md > Setup`).

Already in master: the sim's side, `ArenaObject::occupants: Vec<ArenaOccupant { kind, energy, augmentation }>` (`crates/sim/src/scenario/arena.rs`), checked by `Scenario::arena(..).validate()` (`ArenaProblem::NotAdmitted`, `NoRoom { capacity }`, and an occupant located by `ScenarioProblem::ArenaObject`'s `occupant: Option<usize>`), the occupants starting inside their structure in the fight and counted in the army's total; a structure's holding (`HoldsDef`, `crates/sim/src/defs/structures.rs` about 236). The setup screen's object panel (`crates/game/src/editor/arena/object.rs`: `ObjectPanel`, `rebuild_object_panel`; a placed object's energy and augmentation through `SetArenaEnergy` and `ToggleArenaAugmentation`, `Editor::edit_arena_object`, refused with the sim's reason).

## What the Director decided (technical; line numbers drift: code from them, trace only what then fails)
`G/` is `crates/game/src/`, `T/` is `crates/game/tests/`.
- **The occupants' part** of the object panel, for a selected structure that holds units: one row per occupant (its kind, Remove), and an Add row offering the side's unit kinds the structure admits (as the sim decides; offer only those). Adding appends an occupant at its kind's start, with no augmentation.
- **An occupant's settings**: its energy and augmentation in its row, as the panel shows a placed unit's; the energy and augmentation actions gain the occupant's place (`occupant: Option<usize>`, as the sim's problem locates one).
- Each add, removal and setting is one undo step through `edit_arena_object`, refused with the sim's reason when it adds a problem (a full structure: `NoRoom`).
- **Not yours**: moving and turning objects, the sim.

## Goals, in this order (amend your commit after each)
1. **The occupants' part**: the rows, Add and Remove.
2. **An occupant's settings**.
3. **The tests** (`T/arena/occupants.rs`, registered in `T/arena/main.rs`): a Bunker filled to its capacity, the next refused with the reason; only admitted kinds offered; Remove; an occupant caster's energy and a Cults occupant's augmentation set; the totals counting occupants; Undo of each; in the fight the occupants start inside and fire from it at an enemy in reach (`core/arena.md > Setup`); a setup saved and loaded keeps them (in a temporary `ArenaDir`).
4. **The docs**: `docs/architecture/map-editor.md`'s Arena part (occupants); `docs/playtest/game-flow.md`'s Arena (occupants; its list of what isn't there yet updated).
5. **The checks**: the full run (`cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep -c FAILED`, `grep -c 'test result'`, `grep FAILED` on it), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --test sim_game design_citations`, `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `M21-C3d: a structure's occupants in the Arena`. Its message ends with:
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
- the occupants' part: Add, Remove, what is offered;
- an occupant's settings;
- anything done otherwise than decided, and why;
- the tests; the docs; the checks, each green or not;
- any gap.
