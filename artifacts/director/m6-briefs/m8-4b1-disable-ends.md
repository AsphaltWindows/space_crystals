# Task M8-4b1: how a Disable ends: the leash, its caster gone, stasis (design changes 0567, 0572; a mechanic phase)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work" (and "M6 in the ruleset's form (T101): your checklist" only if you add a def field). Its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the M8 plan or other briefs. **This is a mechanic phase with one concern**: the ends of a Disable; the paused processes are M8-4b2's. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.**

## Your first command
Your worktree starts at origin/master (M8-3 merged). Bring in M8-4a (Disable's core, one commit; the Director is gating it now: if the gate finds something, he tells you), seed your build cache, then build, in the background (the seed predates M8-4a, so the first build recompiles the sim and what depends on it):
`git cherry-pick f5910432 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a1e01f10482ed9ed4/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design
`systems/mechanics/disable.md > Rules`: the bullets **Leash**, **Also ends** and **Holds through the caster's stasis**; and 0572's Verification (`artifacts/designer/changes/0572-a-disabled-vehicle-cant-be-pushed.md`): walking the caster beyond the leash breaks the tether, and so does Transporting the disabled vehicle away.

## As built (M8-4a)
- **The state:** `Object::disabled: Option<Disabled { caster, until }>` (`crate::disable`: `holds`, `takes`, `ends`; capability tag 45); `OnUnitDef::leash` (grid units) is read nowhere yet.
- **The end step:** `Sim::step_disables` (`crates/sim/src/sim/disable.rs`), in the economy phase right after `step_transports`: it collects the ids where `disable::ends(o, tick)` holds (`until <= tick + 1`) and clears their `disabled`. The other reasons go beside it.
- **The event:** `SimEvent::Disabled { unit, caster, until }`; `Sim::disabled_of(id)`.
- **Tests:** `crates/sim/src/disable/tests.rs` (its test caster and helpers are there: reuse them).
- **Stasis:** `Sim::stasis` (`sim/stasis.rs`); **removal:** the removal path in `sim/removal.rs` (how other capabilities forget a removed object: grep `forget`); **the gap:** `Shape::gap`.

## Goal
1. **The leash:** in the end step, a Disable ends when the gap between its caster and its target, edge to edge (`Shape::gap`, as a weapon's Range), is past its def's leash (`OnUnitDef::leash`, grid units). Judged after movement and after a Transport's arrival in the same tick (say in the step's docs where it runs in the tick and why that order).
2. **Its caster gone:** a removed caster ends the Disables it cast (the removal path: `forget_references` on the capability, or what the removal path uses for references to a removed object); a removed target takes its own state with it.
3. **Stasis:** a target put in stasis has its Disable ended at the cast (`Sim::stasis`); a caster put in stasis changes nothing: the Disable holds and its time runs on, and the leash still applies.
4. **The event:** `SimEvent::DisableEnded { unit, why }`, `why` one of the time, the leash, the caster gone, stasis; the time's end (M8-4a's) sends it too.
5. **The client and the AI** compile (a stub for the new event where an exhaustive match forces it; the tether line is M8-6b's).

## Tests
Beside M8-4a's (`crates/sim/src/disable/tests.rs`), with its test caster:
- the caster walks away: the Disable ends the tick the gap passes the leash, not before (one tick earlier it holds); the vehicle acts again from the next tick;
- the disabled vehicle's owner Transports it away: it ends at the arrival (a Transport of a disabled own unit is allowed: refuse it only if the design or the Transport's own rules do, and say so);
- the caster dies: it ends that tick; the target dies: nothing is left behind (no dangling reference after a save round trip);
- the target put in stasis: it ends at the cast; after the stasis the vehicle isn't disabled;
- the caster put in stasis: it holds, its time runs on, it ends at its time;
- each end sends `DisableEnded` with its reason, once.
- **The docs:** `crate::disable`'s module docs and the Disable entry in `docs/architecture/combat.md`: the ends.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`. Not the seed sweep, `ai_games` or perf.

## Running beside you
- **The M9 phases** (the menus and replays: `crates/game/src/front_end*`, `crates/game/src/replay*`). Keep out of those.

## Commit
One commit, `M8-4b1: how a Disable ends: the leash, its caster gone, stasis (0567, 0572)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **M8-4b2's part:** the processes paused by a Disable (deploy, transform, burrow, unload), carriers, the relay.
- **The Psion's def:** give it nothing yet (M8-7).
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset --hard`, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: where the leash is judged in the tick; the caster's removal; stasis; the event; the tests and checks; anything left. Then **Handoff**, at most 5 lines, for M8-4b2, M8-6b (the tether line: what the client reads) and MQ8a (the invariants).
