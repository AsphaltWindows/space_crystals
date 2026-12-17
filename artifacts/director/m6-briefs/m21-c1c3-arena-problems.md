# Task M21-C1c3: the Arena's outlines and problems list

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it (a write refused: check the path is inside it, then report at once if refused again). Take the phase's work in progress (one commit: the placement preview, its 6 tests green, formatted, clippy clean), seed your build cache from M21-C1c2's worktree, and run the Arena's and the editor's client tests, in the background:
`git cherry-pick a76f326bb && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af076683dc7e028e9/target target && cargo test --workspace --test game -- arena:: editor:: 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -30`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md`, section "Setup" (its Tools and Placement by hand bullets), and `artifacts/designer/design/core/map_editor.md`, section "Starting Layouts" (Layout validation, Skirmish Default restriction: the editor shows what is missing). Yours: the map editor's placement tools reused on the Arena's ground (`core/arena.md > Setup`), so placing shows before the click whether the normal placement rules accept it, as the map editor's Layout tool does, and the setup's problems are listed and shown as the map editor lists a map's (`core/map_editor.md > Starting Layouts`).

Already in master: placing, selecting, deleting, moving and turning placed objects (`crates/game/src/editor/arena/placing.rs`, `moving.rs`), each refused with the sim's reason when it adds a problem (one shared check, `placing::new_problem`, `placing.rs` about 42, the object's own problem first), removals never; Start refused with the first problem in the status line (`crates/game/src/editor/arena/start.rs` about 88); the sim's `Scenario::arena(..).validate()` and each problem's object (`ScenarioProblem::arena_object()`, `crates/sim/src/scenario/problems.rs` about 130). A setup can still have problems: loaded from a file, or after a research change lowers a caster's maximum.

## What the Director decided (technical; the map below was read from master by M21-C1c and checked by C1c2; line numbers drift: code from them, trace only what then fails)
`G/` is `crates/game/src/`, `T/` is `crates/game/tests/`.
- **The problems**: an Arena document's problems are its setup's (`Scenario::arena(ground, start).validate()`), listed in `EditorProblems` as a map's are, whenever the document changes.
- **Outlines**: in `draw_overlay`, the selected placed object outlined as a selection is; each placed object with a problem outlined in the problem colour.
- **The problems list** on the Arena's screen, as the map editor's: one line per problem naming the object as the object panel names one (its kind and side, or its kind in its structure and side) and the sim's reason; a click on a line selects that object; with none, a line saying the fight can start.
- **Not yours in this batch**: the docs and the full checks (the next batch's), the preview (done), the sim, the map editor's behaviour on a map (unchanged; every editor test keeps its expectations).

## What is done (the phase's commit)
The placement preview: `placed_object` and `placement_refusal` (`G/editor/arena/placing.rs`), shared by the click and the ghost; `ArenaGhost`, `ArenaPreview` and `update_arena_preview` (`G/editor/arena/preview.rs`, cached on `GhostKey`); the Arena's branches in `place_ghosts` (`G/editor/overlay/markers.rs` about 59) and in `draw_overlay`'s Place arm (`G/editor/overlay.rs` about 323); a unit's ghost turned by `facing_angle` (`G/editor/orientation.rs`); 6 tests in `T/arena/preview.rs`.

## The map (from M21-C1c and C1c2)
- **The problems**: `sync_problems` (`G/editor.rs` about 377) runs only on a map (`run_if(on_map)`, about 206): give it the Arena's branch (or a sibling system for an Arena document); `ScenarioProblem::arena_object()` gives each problem's object (side, index, occupant).
- **Outlines**: `draw_overlay` has `Selection::ArenaObject => None` (`G/editor/overlay.rs` about 289): the object's `spawn_rect` instead; objects with a problem drawn with `BAD_EDGE`; `BAD_EDGE` and `SELECTION_EDGE` (about 59 to 60) made `pub` so the tests read the `OverlayMesh` mesh's vertex colours.
- **The list**: the Arena's screen has no `ProblemList` node (`spawn_sides`, `G/editor/arena/layout.rs` about 92): add one; `rebuild_problems` (`G/editor/ui/lists.rs` about 389) gets the Arena's branch; `focus_problem` (`G/editor/view.rs` about 49) sets `Selection::ArenaObject` from `arena_object()`.
- **Test helpers**: `T/arena/main.rs` (`act`, `arena_setup`, `at`, `tools`); `setup`, `place_at` and `set` in `T/arena/moving.rs` (`pub(super)`); a setup with problems set in the document directly, as `T/arena/moving.rs`' removal tests do.

## Goals, in this order (amend your commit after each)
1. **The Arena's and the editor's tests green** on the phase's code as it is.
2. **The problems** in `EditorProblems` for an Arena document.
3. **The outlines**, with their tests (`T/arena/problems.rs`, registered in `T/arena/main.rs`): the selected object outlined; an object with a problem outlined in the problem colour, and not outlined once it is mended.
4. **The problems list**, with its tests: a setup with problems listing each, naming the object and the reason; a click on a line selecting its object; the list saying the fight can start once they are mended. Then `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, and the Arena's and the editor's tests green.
Your commit's subject keeps `WIP `: the docs and the full checks are the next batch's.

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
- the problems, the outlines, the list;
- anything done otherwise than decided, and why;
- the tests, each green or not; fmt; clippy;
- any gap;
- for the docs: what a playtester sees on the Arena's screen now (the preview, the outlines, the list), as a list for the next agent to describe.
