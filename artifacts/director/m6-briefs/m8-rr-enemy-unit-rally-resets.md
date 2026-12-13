# Task M8-RR: a rally point on an enemy unit is cleared when that unit dies or leaves its owner's sight

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. A small phase: keep it small. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. Start no timers or sleeps of your own.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at nearly master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a25cacf799f1119c9/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/controls/interface.md > Rally points on enemy objects` (rewritten by design change 0590): a rally point on an enemy **unit** is reset (no rally point) when that unit dies or leaves the owner's sight, replacing the ground rally at its last-seen position; a rally on an enemy **structure** is kept as before (on the remembered structure in the fog). The design change's Verification: rally a Barracks on a visible enemy unit, let it leave sight: the marker goes and the next unit comes out with no order; rally on an enemy building, lose sight of it: the rally stays on the remembered building.

## As built
`crates/sim/src/production/rally.rs`: the module docs and `follow` (end of each tick: an enemy unit out of sight becomes `Rally::Point(at)` today); `Production::forget` and `Sim::follow_targets` (what happens when the object is removed or its remembered place is seen empty); `Sim::rally_order` (a new unit's order from the rally; no rally, no order). Tests: `crates/sim/tests/production/rally.rs` (and any other test asserting the ground point: grep `Rally::Point` in `crates/sim/tests`). The client draws the rally marker from the producer's rally.

## Goal
1. `follow`: an enemy unit the rally is on, out of the owner's sight: the rally point cleared (`None`). Check the other ways it can end: the unit dying while seen (cleared, as `forget` does now?), dying unseen (cleared already when it left sight). An enemy structure, an own or a neutral object: unchanged. The module docs and `follow`'s doc say the new rule (cite the location, never quote).
2. Tests: each existing test that asserted the ground point now asserts the rally cleared and the next unit spawning with no command; a test that the structure's rally stays in the fog; the unit dying while seen. A client test only if the client has one on the rally marker leaving with its rally (grep the client's tests for the rally marker); no client code change unless one is needed for the marker to go.
3. Goldens: none should move. If one does, find whether its first difference is a rally on an enemy unit leaving sight: report it, don't re-bless.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M8-CA1b2** (the Carrier's Launch Talons: `carry`, `sim/holding/`, orders, `crates/sim/tests/carrier.rs`), and after it M8-CA1c (the Star Portal's rally into a Carrier: `Sim::release_unit`, the production defs; it leaves `follow` to you). Touch only `follow`, the rally module's docs and their tests.

## Commit
One commit, `M8-RR: a rally point on an enemy unit is cleared when it dies or leaves sight (0590)`, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design**, **the goldens** (report, don't re-bless), **the Star Portal's rally into a Carrier** (M8-CA1b's), the AI.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`, no interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines: the rule as changed (each case: leaves sight, dies seen, dies unseen, a structure); the tests changed and added; goldens; the checks (each, green or not).
