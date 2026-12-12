# Task M8-4b2: what a Disable pauses: a process under way, a carrier, a relay (design change 0571; a mechanic phase)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work". Its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the M8 plan or other briefs. **This is a mechanic phase with one concern**: what a Disable pauses or stops beyond what M8-4a did. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.**

## Your first command
Your worktree starts at origin/master (M8-4b1 merged). Seed your build cache, then build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a16f8e81c6c4ada87/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design
- `systems/mechanics/disable.md > Rules`: **Fully shut down** (it can't use abilities, deploy or transform, burrow, load or unload) and **A process under way pauses** (deploying or undeploying, transforming, a DrillUnit burrowing or surfacing, a carrier unloading: paused where it is and resumed when the Disable ends, as in stasis; the Disable isn't refused mid-process; the process neither finishes nor is cancelled).
- 0571's Verification (`artifacts/designer/changes/0571-disable-pauses-a-process-under-way.md`).

## As built
- **Stasis's pause points** (`crate::stasis`' module docs: read the bullets "Its progress held", "No work by it" and "A carrier or an aircraft in stasis" only): a vehicle deploy, burrowing and surfacing included (`vehicle_deploy::step`), a transformation (`Sim::step_transforms`), a toggle on its way (`toggle::step_one`), a carrier's loads and unloads (`Sim::step_unloads`, `Sim::check_load`, `Sim::step_loads`, `Sim::step_entries`), the relay (`relay::step`).
- **Disable (M8-4a, M8-4b1):** `crate::disable` (`Disabled { caster, until }` on `Object::disabled`; `holds`, `takes`, `end`, `past_leash`), `crate::acts::can_act` (falling, a Transport's delay, stasis, disabled: none of them) at the six "can't act" sites; `Sim::disable` (`sim/disable.rs`) stops the target dead, keeping its mover's goal and path and its orders; the ends in `Sim::step_disables` (the economy phase, after `step_transports`), `Sim::end_disable(unit, why)` (also from `Sim::stasis`) and `Sim::casters_gone` (the removal path); `SimEvent::{Disabled, DisableEnded}`. Its tests and test caster: `crates/sim/src/disable/tests.rs`.

## Goal
1. **One predicate** for "its progress holds" (stasis or disabled; the name is yours, beside `crate::acts::can_act`), used at each stasis pause point that a ground vehicle can reach: its deploy, undeploy, burrow and surface (`vehicle_deploy::step`), a transformation, a toggle on its way if a vehicle has one, a carrier's unloading. Where stasis's skip also freezes a clock that a Disable must not freeze (a disabled unit isn't in stasis: its buffs, reloads and energy run on), keep the two apart.
2. **A disabled carrier** takes no passenger in and lets none out until it is released, then its unloading goes on where it was; a unit inside it stays inside.
3. **The relay:** a disabled unit relays nothing of its own (an ability). Whether it stays a link of another's relay: as the design says (`factions/syndicate/units/laser_battery.md > Relay`); if it doesn't say, keep what the code does and report it.
4. **The Disable isn't refused** on a vehicle mid-process (a test shows it).

## Tests
Beside M8-4a's (`crates/sim/src/disable/tests.rs` or a `tests/` module beside it), with its test caster and existing defs (0571's Verification):
- an Artillery Rig mid-deploy is disabled: it stays half-deployed (its frame held) for the duration, then finishes deploying, its frames left as they were;
- a DrillUnit mid-burrow: it stays on the surface, can be attacked, and once released finishes burrowing; the same mid-surface;
- a carrier mid-unload: no more passengers come out until it is released, then unloading goes on; a disabled carrier takes no passenger in;
- a transformation mid-way, if a ground vehicle transforms (else a test def's);
- a disabled vehicle's buffs and reload clocks run on (it isn't in stasis);
- no golden moves.
- **The docs:** `crate::disable`'s module docs and the Disable entry in `docs/architecture/combat.md`: what it pauses.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`. Not the seed sweep, `ai_games` or perf.

## Running beside you
- **The M9 phases** (the menus and replays: `crates/game/src/front_end*`, `crates/game/src/replay*`). Keep out of those.

## Commit
One commit, `M8-4b2: what a Disable pauses: a process under way, a carrier, a relay (0571)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The ends** (M8-4b1's) and **invariants** (MQ8a's).
- **The Psion's def:** give it nothing yet (M8-7).
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset --hard`, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the predicate and each site it went to (and any kept apart, and why); carriers; the relay; the tests and checks; anything left. Then **Handoff**, at most 5 lines, for MQ8a (what an invariant should check) and M8-6b (what the client shows).
