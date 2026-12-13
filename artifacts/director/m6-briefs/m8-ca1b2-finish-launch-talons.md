# Task M8-CA1b2: finish M8-CA1b's Launch Talons: the build, its tests, the end checks (the Star Portal's rally is a later phase)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then M8-CA1b's brief for its design locations and its goals 1, 2, 4 and 5 (skip its "Your first command" and its goal 3, the portal's rally, which is not yours): `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m8-ca1b-launch-talons-and-portal-rally.md`. Don't read `ARCHITECTURE.md`, the plans or other briefs. **The Carrier's phases fill 140k in 68 to 100 calls: keep yours tight.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); don't read the whole diff (its file list: `git show --stat HEAD`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. Start no timers or sleeps of your own. **Amend after each step that works; write the tests with one shared setup helper.**

## Your first command
Your worktree starts at origin/master (M8-CA1a merged). Bring in M8-CA1b's work in progress (one commit, `8eab2447`), seed your build cache from its worktree (idle; built at M8-CA1a's code with part of its own), and build, in the background:
`git cherry-pick 8eab2447 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a0106e310992147f6/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Where M8-CA1b stopped (its report; not compiled since a rename, nothing tested)
- **The order**: `OrderKind::LaunchTalons(Target)`, registry tag 56, `ends_at: Stands` (`orders/registry.rs`, its tests updated); steps in `orders/launch_talons.rs` (start stops the carrier and sets `Behaviour::LaunchTalons(LaunchStream::default())`; run never completes); `Order::outlives_target` true for it (the step judges the target).
- **The gate**: `Sim::check_launch_talons` (`sim/holding/launches.rs`): `LacksAbility` (no Hangar carrier among the units), `check_target_known` on an object, `NothingInside` (none has a passenger); `InStasis` from the shared gate. It refuses an empty carrier even Shift-queued, as Unload All does.
- **The stream**: `Sim::step_launch_talons` → `launch_stream` → `launch_target` / `launch_talon` (`launches.rs`), called in `sim/phase.rs` after `step_drops`. The first look snapshots the passengers (0589, `LaunchStream.units`) and resolves the target; none aboard or the target gone: the order dropped with `SimEvent::OrderDropped`. Then one Talon every `launch_interval` frames (`carry::launch_interval`), the first at once, each through `leave_hangar` at `hangar::spots(carrier, n)[k]`, with an Attack or Attack-move, and `SimEvent::TalonLaunched { unit, carrier }`. 0590's stop in `launch_stream` (the enemy's `target_view` no longer Visible). A disabled carrier holds its stream; a stasis or a new order drops the order.
- **State**: `orders::state::LaunchStream { units, out, next, target }`, hashed under Behaviour tag 34 (`orders/state/hash.rs`), saved by serde.
- **Last build**: failed on a duplicate `fn launch` (one in `sim/drones.rs`); renamed `launch_talon`, not compiled since. `use super::Target;` in `orders/state.rs` probably stays.

## The target, by the Director's reading (Q0255, open, non-blocking)
- An **enemy unit** the owner sees: Attack; the launch stops when it dies or leaves sight (0590). Built.
- An **enemy structure**, seen or remembered in the fog: **Attack** (not an Attack-move, as M8-CA1b built for a remembered one); the launch stops when it is destroyed or its owner sees its place without it (its record gone), as a rally on a structure ends (`systems/controls/interface.md > Rally points on enemy objects`), not when it is merely out of sight. Change `launch_target` / the stop rule to this, in one place easy to change.
- Anything else (own, neutral, a point): Attack-move to its position at the first look. Built.

## Goal, in this order
1. The workspace compiling (and the plainest client arm wherever a match needs one; no new look).
2. The target reading above.
3. **Tests** in `crates/sim/tests/carrier.rs` (its helpers): launch on an enemy unit (one Talon every 8 frames from the first at once, each with Attack, each a `TalonLaunched`); on a point (Attack-move); refused empty (`NothingInside`) and in stasis (`InStasis`); queued behind a Move; two Carriers in one command, each launching its own; a new order mid-stream (the rest stay aboard); a stasis mid-stream (dropped, the rest aboard); a full Carrier with two followers (six out, the two board into the freed places and stay aboard: 0589); the enemy unit dying after two are out (the launch stops, four aboard: 0590) and leaving sight mid-stream (the same); a remembered enemy structure (Attack; the stream runs on in the fog); the second half of `a_talon_at_the_full_carrier_keeps_its_enter_and_follows_it` (it boards once a launch frees a place); a save/load round trip and the state hash mid-stream (the loop in `tests/transport/saves.rs`).
4. A failing test: the rule against the design first; fix the code if wrong, the test if it set things up outside the rules.
5. `cargo test -p sc_sim --no-fail-fast` green, then the end checks.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move: report any, don't re-bless); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**MQ8a3b** (the invariants: `crates/sim/src/testing/`, `crates/sim/src/sim/stasis.rs`'s visibility, `crates/sim/tests/transport/surfacing.rs`, `crates/sim/src/disable/` tests, `docs/architecture`'s invariant list). Keep out of those.

## Commit
Amend M8-CA1b's commit as you go, its subject at the end `M8-CA1b: Launch Talons (the Talons aboard at the press, one every 8 frames; stopped if its enemy is lost)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The Star Portal's rally into a Carrier** (the next phase: leave `production/`, `sim/producers/` and the production defs alone), **the service aboard** (M8-CA2), **the client's looks and panel** (M8-CA3), **the design** (a gap goes in your report), **the goldens**, the AI.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file you regenerated by mistake: regenerate it again or leave it, and say so), no interactive git; amend only M8-CA1b's commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the build fixes; the target reading as built; each test (green, or what it found and what you changed); the hash tags (Behaviour 34, registry 56) confirmed; design gaps; the checks (each, green or not). Then **Handoff**, at most 3 lines, for the portal's rally phase and M8-CA2.
