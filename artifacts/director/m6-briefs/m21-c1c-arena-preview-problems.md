# Task M21-C1c: the Arena's placement previews, outlines and problems list

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and run the Arena's client tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a70609950453274a1/target target && cargo test --workspace --test game arena:: 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -30`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md`, section "Setup" (its Tools and Placement by hand bullets), and `artifacts/designer/design/core/map_editor.md`, section "Starting Layouts" (Layout validation, Skirmish Default restriction: the editor shows what is missing). Yours: the map editor's placement tools reused on the Arena's ground (`core/arena.md > Setup`), so placing shows before the click whether the normal placement rules accept it, as the map editor's Layout tool does, and the setup's problems are listed and shown as the map editor lists a map's (`core/map_editor.md > Starting Layouts`).

Already in master: placing, selecting, deleting, moving and turning placed objects (`crates/game/src/editor/arena/placing.rs`, `moving.rs`), each refused with the sim's reason when it adds a problem (one shared check, `placing::new_problem`, `placing.rs` about 42, the object's own problem first), removals never; Start refused with the first problem in the status line (`crates/game/src/editor/arena/start.rs` about 88); the sim's `Scenario::arena(..).validate()` and each problem's object (`ScenarioProblem::arena_object()`, `crates/sim/src/scenario/problems.rs` about 130). A setup can still have problems: loaded from a file, or after a research change lowers a caster's maximum.

## What the Director decided (technical; the map was read from master today, after moving and turning merged; line numbers drift: code from them, trace only what then fails)
`G/` is `crates/game/src/`, `T/` is `crates/game/tests/`.
- **The ghost and its verdict**: with Place, the kind about to be placed shows at the cursor, at the facing it will take, coloured by whether the placement would be accepted, as the Layout tool's ghost is (`LayoutPreview`, `GhostKey`, `G/editor/layouts/check.rs` about 272; `place_ghosts`, `G/editor/overlay/markers.rs` about 40 to 80): an `ArenaPreview` resource and `update_arena_preview`, checked as a placement is (`placing::new_problem` on the candidate setup), cached on what it depends on so it isn't re-checked every frame; a refused ghost's reason in the status line, as the Layout tool gives it.
- **Outlines**: in `draw_overlay` (`G/editor/overlay.rs` about 187 to 290), the selected placed object outlined, and each placed object with a problem outlined in the problem colour.
- **The problems list**: `sync_problems` (`G/editor.rs` about 377) gains the Arena's branch: an Arena document's problems are its setup's (`Scenario::arena(..).validate()`) in `EditorProblems`; the list (`rebuild_problems`, `G/editor/ui/lists.rs` about 389) shows on the Arena's screen, one line per problem naming the side and the object (and the occupant), and a click on a line selects that object; with none, a line saying the fight can start.
- **Not yours**: moving and turning, the sim, the map editor's behaviour on a map (unchanged; every editor test keeps its expectations).

## Goals, in this order (amend your commit after each; each feature with its tests before the next)
1. **The ghost and its verdict**, with its tests (`T/arena/preview.rs`, registered in `T/arena/main.rs`): the ghost over free ground accepted and over an overlap or blocked ground refused, with the reason; the ghost following the facing.
2. **The outlines**, with their tests where the overlay exposes its state (as the editor's overlay tests do): the selected object outlined; an object with a problem outlined in the problem colour.
3. **The problems list**, with its tests: a setup with problems (set in the document directly) listing each, naming the side and the object; a click on a line selecting its object; the list saying the fight can start once they are mended.
4. **The docs**: `docs/architecture/map-editor.md`'s Arena part (the preview, the outlines, the problems list); `docs/playtest/game-flow.md`'s Arena (what the ghost and the list show; its line on what isn't there yet removed if nothing is left). Markdown lines at most 120 characters, a code span never split across lines, no quoted passage (describe a UI label, don't quote it).
5. **The checks**: the full run (`cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep -c FAILED`, `grep -c 'test result'`, `grep FAILED` on it), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --test sim_game design_citations`, `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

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
- the ghost and its verdict; the outlines; the problems list;
- anything done otherwise than decided, and why;
- the tests; the docs; the checks, each green or not;
- any gap.
