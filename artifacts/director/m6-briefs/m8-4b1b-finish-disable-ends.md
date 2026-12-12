# Task M8-4b1b: finish M8-4b1 (how a Disable ends): bring it onto master, test, fix, check

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work": its rules on reading, tests, comments, context and handoff apply. Then M8-4b1's brief, for its goal, design and rules: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m8-4b1-disable-ends.md`. Don't read `ARCHITECTURE.md`, the plans or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`); **don't read the whole diff**: read what an error or a failing test points at. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -60`). Start no timers or sleeps of your own. **Compile after each fix; amend after each step that compiles.**

## Your first command
Your worktree starts at origin/master, which has M8-4a merged (and a fix: the `Disabled` event's row in `crates/game/src/viewer_events/tests/table.rs`). Bring in M8-4b1's work-in-progress (one commit; it was made on a copy of M8-4a, which master already has), seed your build cache from its worktree, and build, in the background:
`git cherry-pick 7bb23291 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a64ae266599cd9f40/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## What M8-4b1 wrote (its report; it builds, **no new test has run**)
- **The leash:** `disable::end(o, caster, map, tick)`, called from `Sim::step_disables` (the economy phase, right after `step_transports`: after 5d's moves and the Transports' arrivals). The time first, then a missing caster, then `disable::past_leash` (the gap between the two `Shape::on_map` shapes against `gu(leash)`); the leash read from the caster's def (`cast_on::def_of(caster.kind, Disable)`), not stored, so the save format is as it was.
- **The caster gone:** `Sim::forget_references` first calls `Sim::casters_gone(gone)` (the events), then `DisabledCapability::forget` clears the state; a caster taken into a Tunnel Network counts. A removed target takes its state with it, no event.
- **Stasis:** `Sim::stasis` calls `end_disable(target, Stasis)`; a caster in stasis changes nothing.
- **The event:** `SimEvent::DisableEnded { unit, why: disable::DisableEnd::{Time, Leash, CasterGone, Stasis} }`, once, through `Sim::end_disable` (but at a removal); stubs in `viewer_events.rs` (`self.object(unit)`) and `crates/sim/tests/robustness.rs`.
- **Tests, unrun,** in `crates/sim/src/disable/tests.rs`: the time's end sends its event once; the caster walks past the leash; the vehicle Transported away (a Transport of a disabled own unit is allowed: neither `transport::takes` nor the design refuses it); the caster removed; the target removed, through a save round trip; the target put in stasis; the caster put in stasis. Its guesses at what will fail: the leash test's layout (the caster at (800,700) walking west at 5 SU a tick, so the gap must pass 640 SU within 77 ticks) and the last `sim.tick() + 1 == until` check in the caster-in-stasis test.
- **Its one test run** didn't compile the client's lib tests (likely a match over `SimEvent` variants in `crates/game/src/viewer_events/tests*` that lacks `DisableEnded`).

## Goal, in this order
1. **Build** (the cherry-pick may need a conflict resolved in `disable/tests.rs`: keep master's comment, add M8-4b1's tests). Amend.
2. **The client's tests compile:** give `DisableEnded` its row in `crates/game/src/viewer_events/tests/table.rs`, beside `Disabled`'s (`[W, W, N, W]`, happening to its target), and whatever variant list the tests keep. Amend.
3. **The new tests green:** `cargo test -p sc_sim --lib -- disable::`; fix each (a wrong scene: fix the test; a wrong rule: fix the code, as the design and M8-4b1's brief say). Amend after each.
4. **The end checks, once each:** `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations` (no design change numbers in comments: cite `path/file.md > Section`).

## Running beside you
- **M9-R1a** (leaving a game: `crates/sim/src/economy/defeat.rs`, `command.rs`, `sim/gate*`; the client's `front_end/launch.rs`, `playtest_menu/`, `sim_driver.rs`). Keep out of those.

## Commit
Amend M8-4b1's commit as you go; at the end its subject is `M8-4b1: how a Disable ends: the leash, its caster gone, stasis (0567, 0572)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **M8-4b2's part:** the paused processes, carriers, the relay. **Invariants** (MQ8a).
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: what failed and what you fixed (each test: green, or fixed how); the checks (each, green or not); anything left. Then **Handoff**, at most 5 lines, for M8-4b2, M8-6b and MQ8a.
