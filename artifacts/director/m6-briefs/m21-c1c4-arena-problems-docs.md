# Task M21-C1c4: the Arena's previews, outlines and problems list: the tests, the docs, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it (a write refused: check the path is inside it, then report at once if refused again). Take the phase's work in progress (one commit: the preview, the outlines and the problems list, their 11 tests green, never formatted), seed your build cache from M21-C1c3's worktree, format, and run the Arena's and the editor's client tests, in the background:
`git cherry-pick 549bc0183 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a9a3e8efbbcbbdc6a/target target && cargo fmt --all && cargo test --workspace --test game -- arena:: editor:: 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -30`

## The design (cite locations, never quote)
`artifacts/designer/design/core/arena.md`, section "Setup" (its Tools bullet: the map editor's placement tools reused on the Arena's ground), and `artifacts/designer/design/core/map_editor.md`, section "Starting Layouts" (the editor shows what is missing): the docs cite these.

## What is done (the phase's commit; `T/arena/preview.rs`' 6 tests and `T/arena/problems.rs`' 5 green)
- **The preview**: `placed_object` and `placement_refusal` (`G/editor/arena/placing.rs`), shared by the click and the ghost; `ArenaGhost`, `ArenaPreview`, `update_arena_preview` (`G/editor/arena/preview.rs`, cached on `GhostKey`); the Arena's branches in `place_ghosts` (`G/editor/overlay/markers.rs`) and `draw_overlay`'s Place arm (`G/editor/overlay.rs`); a unit's ghost turned by `facing_angle` (`G/editor/orientation.rs`). The reason is given on the click only, as the Layout tool gives it.
- **The problems**: `sync_problems` (`G/editor.rs` about 379) runs on both screens; on an Arena document it lists the setup's problems (`fight_scenario(doc).validate()`), on a map as before.
- **Outlines** (`draw_overlay`, `G/editor/overlay.rs` about 262 to 300): the selected Arena object in the selection colour, each object with a problem in the problem colour.
- **The list**: `object_name` (`G/editor/arena/object.rs` about 87), `problem_text` and `problem_lines` (`G/editor/arena/start.rs` about 82); `rebuild_problems` (`G/editor/ui/lists.rs` about 389) on both screens, its header counting the problems; `focus_problem` (`G/editor/view.rs` about 49) selects the line's object, centres on it and puts the line in the status line; the Problems header and list in the Arena's right panel between Selection and Fight (`spawn_sides`, `G/editor/arena/layout.rs`).

## What a playtester sees (from M21-C1c3, for the docs)
1. With Place, a ghost under the cursor: green where the setup takes the object, red where it doesn't; the click gives the reason.
2. The selected object outlined in yellow, as on a map.
3. Every object with a problem outlined in red until it is mended.
4. The right panel's Problems, with their count: one red line per problem, the object named and the sim's reason.
5. A click on a line selects that object, centres the view on it and puts the line in the status line.
6. With none, the list says in green that the fight can start.

## Goals, in this order (amend your commit after each)
1. **Formatted; the Arena's and the editor's tests green; `cargo clippy --workspace --all-targets -- -D warnings` clean.** The map editor's own tests matter most here: `sync_problems` and `rebuild_problems` now run on both screens, and every editor test keeps its expectations. A finding in the code: fix it if a few lines and say so; anything larger, report it with a map.
2. **The docs**: `docs/architecture/map-editor.md`'s Arena part (the preview and its shared check, the problems on an Arena document, the outlines, the list and its focus); `docs/playtest/game-flow.md`'s Arena part (what a playtester sees, above; its line on what isn't there yet removed, nothing being left). Markdown lines at most 120 characters, a code span never split across lines, no quoted passage (describe a UI label, don't quote it).
3. **The checks**: the full run (`cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep -c FAILED`, `grep -c 'test result'`, `grep FAILED` on it), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --test sim_game design_citations`, `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves); the subject without `WIP `.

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
At most 8 lines:
- the tests and clippy, and anything they needed;
- the docs;
- the checks, each green or not;
- any gap.
