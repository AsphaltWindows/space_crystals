# Task M12-C2b: Refract in the client: the checks (finishing M12-C2)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. Read only the lines each fix needs (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time); let the compiler and the tests tell you what is wrong; cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit (rebased on master by the Director), seed your build cache from its idle one, and build, in the background:
`git cherry-pick ce81f6adb && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3ae6d3905010cb5e/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## What the commit has (the earlier phase's tests passed before its last two edits)
Refract in the client: its key in D on the Shadebringer and the Phantom (`command_ui/interface/templates/parts.rs`, `casts_self`), its reasons (`Requires Refract`, stasis, disabled, the air doors: `command_ui/feedback.rs`, `AT_AIR_DOOR_TEXT`), six tests in `command_ui/interface/tests/refract.rs`; its looks (`fog/sight.rs` `Sight::refracts`, `object_render.rs` `MeshKey::of_object`, `object_render/refraction.rs` `sync_refractions`, `combat_effects/shimmers.rs`), two tests in `object_render/burrowed_tests.rs`; the panels' snapshot and `docs/playtest/controls.md` regenerated; the docs. **Since its tests last ran:** the `always_invisible` filter in `sync_refractions` dropped, and comments reflowed in `refraction.rs` and `tests/refract.rs`. The placeholders list (`docs/playtest/placeholders.md`) is master's: regenerate it.

## Goal, in this order (amend the commit after each)
1. **A green build**, no warnings.
2. **The tests by name:** `cargo test -p space_crystals --lib refract` and `cargo test -p space_crystals --lib burrowed` and `cargo test -p space_crystals --lib psion`; a failure: fix the code or the test, whichever is wrong (a test changed to pass must still show its point), and say so.
3. **Generated files:** `UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs` (the placeholders list gains the Refract marks); `cargo test -p space_crystals --lib -- snapshot` must pass as it is (if it doesn't, report why before re-blessing).
4. **The checks**, once each: `cargo test --workspace --no-fail-fast` to the end; `cargo fmt --all` then `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.
5. **The subject** without `WIP `: `M12-C2: Refract in the client: the Shadebringer's and the Phantom's key, its reasons, its looks`, the message ending as it does.

## Running beside you
- **M12-C3**, the disabled vehicle's timer (`combat_effects/disables.rs`, `combat_effects/draw.rs`); it also regenerates the placeholders list (the Director merges it).
- The Director's merge gates, one build at a time beside you.

## Commit
The cherry-picked commit is yours: amend it. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` kept in the subject, and report what is left.

## Don't
- **New features**, **the Assault Bike's and the Specter's key** (a question is open), **the sim**, **the disabled look**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines: the build and the tests (any fix, and why); the generated files (what moved); the checks (each, green or not).
