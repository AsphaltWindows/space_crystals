# Task M21-C1c2: the Arena's placement preview and its verdict

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it (a write refused: check the path is inside it, then report at once if refused again). Seed your build cache from an idle one (built at master's code) and run the Arena's client tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a70609950453274a1/target target && cargo test --workspace --test game arena:: 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -30`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md`, section "Setup" (its Tools and Placement by hand bullets), and `artifacts/designer/design/core/map_editor.md`, section "Starting Layouts" (Layout validation, Skirmish Default restriction: the editor shows what is missing). Yours: the map editor's placement tools reused on the Arena's ground (`core/arena.md > Setup`), so placing shows before the click whether the normal placement rules accept it, as the map editor's Layout tool does, and the setup's problems are listed and shown as the map editor lists a map's (`core/map_editor.md > Starting Layouts`).

Already in master: placing, selecting, deleting, moving and turning placed objects (`crates/game/src/editor/arena/placing.rs`, `moving.rs`), each refused with the sim's reason when it adds a problem (one shared check, `placing::new_problem`, `placing.rs` about 42, the object's own problem first), removals never; Start refused with the first problem in the status line (`crates/game/src/editor/arena/start.rs` about 88); the sim's `Scenario::arena(..).validate()` and each problem's object (`ScenarioProblem::arena_object()`, `crates/sim/src/scenario/problems.rs` about 130). A setup can still have problems: loaded from a file, or after a research change lowers a caster's maximum.

## What the Director decided (technical; the map below was read from master today by M21-C1c, which wrote no code; line numbers drift: code from them, trace only what then fails)
`G/` is `crates/game/src/`, `T/` is `crates/game/tests/`.
- **The ghost and its verdict**: with Place, the kind about to be placed shows at the cursor, at the facing it will take, coloured by whether the placement would be accepted, as the Layout tool's ghost is. Checked as a placement is, cached on what it depends on so it isn't re-checked every frame.
- **The reason, as the Layout tool gives it: on the click only** (`G/editor/layouts.rs` about 297). A message on hover would replace each placement's own message at once, the ghost turning red over the object just placed. The ghost carries the click's text, and the tests compare the two.
- **Not yours in this batch**: the outlines and the problems list (the next batch's), the docs, the sim, the map editor's behaviour on a map (unchanged; every editor test keeps its expectations).

## The map (from M21-C1c)
- **The check, shared with the click**: split `place_arena_object` (`G/editor/arena/placing.rs` about 89 to 122) into `placed_object(ground, tools, pos)` (`snap_spawn`, then `clamp_to_map`; a structure, by `turns(kind)`, at facing `R0`, a unit at `tools.facing`) and `placement_refusal(ground, start, side, &object)` (a clone with the object pushed, then `new_problem`, about line 42); the click uses both.
- **The preview**: a new `G/editor/arena/preview.rs`: `ArenaGhost { side, object, refusal }`, the `ArenaPreview` resource and `update_arena_preview`, modelled on `G/editor/layouts/check.rs` about 278 to 327, reusing `GhostKey` (about 272; its fields made `pub(in crate::editor)`). Registered in the Sync set in `G/editor.rs` (about 205) with `run_if(in_state(AppScreen::ArenaSetup))`; `lifecycle::<ArenaPreview>()` added to `editor_resources` (its array's length 17 becomes 18).
- **Drawing**: on the Arena's screen, `place_ghosts` (`G/editor/overlay/markers.rs` about 63 to 79) and the `Tool::Place` arm of `draw_overlay` (`G/editor/overlay.rs` about 320) use the map's `previews::placements`, which knows nothing of the setup's objects: each gets an Arena branch reading `ArenaPreview`; `placement_preview` (`G/editor/overlay/previews.rs` about 130) split so it takes a `fits` bool.
- **Facing**: a unit's ghost turned with `coords::facing_to_rotation(quarters * FRAC_PI_2)`, through a helper beside `quarters` in `G/editor/orientation.rs` (about 105); the sim's `arena::radians` is `pub(crate)`.
- **Test helpers**: `T/arena/main.rs` (`act`, `arena_setup`, `at`, `tools`); `place_at` and `set` in `T/arena/moving.rs` (about 47 to 57); the ghost entities read as `T/editor/edits.rs` does (about 183 to 248).

## Goals, in this order (amend your commit after each)
1. **The shared check** (`placed_object`, `placement_refusal`), the click using it, the Arena's tests still green.
2. **The preview**, its drawing and the facing.
3. **Its tests** (`T/arena/preview.rs`, registered in `T/arena/main.rs`): the ghost over free ground accepted; over an overlap and over blocked ground refused, its text the click's message there; the ghost following the facing (a unit after a turn; a structure); nothing re-checked while nothing it depends on changes. Then `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, and the Arena's and the editor's tests (`cargo test --workspace --test game -- arena:: editor::`) green.
Your commit's subject is `WIP M21-C1c: the Arena's placement previews, outlines and problems list`: the outlines, the problems list, the docs and the full checks are the next batches'.

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `M21-C1c: the Arena's placement previews, outlines and problems list`. Its message ends with:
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
- the check, the preview, its drawing and facing;
- anything done otherwise than decided, and why;
- the tests, each green or not; fmt; clippy;
- any gap;
- a map for the outlines and the problems list, as you found it (only what the map above lacks or got wrong).
