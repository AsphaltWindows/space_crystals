# Task M8-4a2: finish M8-4a (Disable's core): build, keep the suite green, test, document, check

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. Then M8-4a's brief, for its goal, design and rules: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m8-4a-disable-core.md`. Don't read `ARCHITECTURE.md`, the M8 plan or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`); **don't read the whole diff**: read what an error or a failing test points at. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -60`). Start no timers or sleeps of your own. **Compile after each fix. Amend your commit after each step that compiles**, so that what you leave is never lost.

## Your first command
Your worktree starts at origin/master. Bring in M8-3 (a self-cast stasis; the Director is gating it now) and M8-4a's work-in-progress (one commit on it), seed your build cache from M8-4a's worktree, and build, in the background:
`git cherry-pick bc0b58a4 2c3d57b8 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ae8dc98c2a3f85915/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## What M8-4a wrote (its report; **none of it compiled or tested yet**)
- **The data:** `OnUnitEffect::Disable` (hash tag 4), `CastTargets::Enemy`; on `OnUnitDef` three new last fields, `bases: &'static [UnitBase]` (empty: any; read through `leak::slice`), `leash: Option<f32>`, `queueable: bool`; the 17 existing literals carry `bases: &[], leash: None, queueable: true`. `Ruleset::check` (`ruleset/check.rs`) refuses a Disable with time 0, no leash, or a leash not longer than its range (also with no range), and two casts of one effect, `OnUnit` or `OnSelf` (sorting `SpellDef::key`).
- **The state:** `crate::disable` (`disable.rs`): `Disabled { caster, until }`, `holds`, `takes(def, t)`, `ends(o, tick)`, `DisabledCapability` (tag 45, last in `CAPABILITIES`); `Object::disabled` (serde-optional, set in `Object::new`).
- **The cast** (`sim/cast_on.rs`): `may_cast_on` refuses an own or neutral target for an `Enemy` cast; for a Disable, `disable::takes` (an unlisted base or underground: `InvalidCastTarget`; already disabled: `TargetDisabled`; stasis: the existing check). `Sim::disable` (`sim/disable.rs`) zeroes velocity, momentum and sidestep but keeps the mover's goal and path (`mover.stop()` would end a Move on release), abandons the attack as `freeze` does, pushes `SimEvent::Disabled { unit, caster, until }`; the cooldown starts on M8-2's path. A Shift-queued cast of a def with `queueable: false`: `Reject::NotQueueable` (`orders/cast_on.rs`' `check`). `Sim::disabled_of`.
- **`can_act`** (`crate::acts`) at the six sites. **Watch:** in `combat/step.rs`, replacing `!in_delay` adds a falling check; if a golden moves, put back `!in_delay && !disable::holds` there. The gate: a press that reaches only units that can't act answers `InStasis`, else the new `Reject::Disabled`, else `LacksAbility`: make sure a falling or in-delay unit gets what it got before.
- **Held:** `body_of` treats a disabled unit as frozen, `can_yield` refuses it; the movement step's `held` path (`wait`: it stands, keeps its goal, its stuck clock paused). The turret: `may_attack` false clears the engaged and locked targets, so `turret::step` should hold its facing (unconfirmed).
- **The end:** `Sim::step_disables` in the economy phase right after `step_transports` (`phase.rs`): released once `until <= tick + 1`, as stasis is, acting again from tick `until`.
- **The client:** a `viewer_events` arm for `Disabled`; "Disable" in both label matches of `commands/table.rs`. The AI crate unchecked.

## Goal, in this order
1. **Build** the whole workspace; fix each error (the client and `crates/ai`: only a stub where an exhaustive match forces it). Amend.
2. **The existing suite green:** `cargo test --workspace --no-fail-fast` to the end, then `cargo test --workspace --test sim_golden`: **no golden may move**, and no existing test may change its expectation (a change of behaviour for a unit that isn't disabled is a bug in this work: fix the code). Amend.
3. **The tests** of M8-4a's brief, in `crates/sim/src/disable/tests.rs` (exists, empty; add `mod tests;`), its setup taken from `sim/stasis/tests.rs`: a test caster with a free `OnUnit` Disable on its own cooldown, `targets: Enemy`, bases Wheeled, Tracked, Hover, Mech, Drill, a leash, `queueable: false`. Write the refusals as **one table-driven test** (infantry, an aircraft, a building, an own vehicle, an underground DrillUnit, a second Disable, a target in stasis, a Shift-queued cast: each refused, nothing spent, no cooldown started; a surface DrillUnit taken). Then: stops dead, fires and moves at nothing, the turret holds its facing, exactly the time, still damaged; orders resume after, an order given meanwhile held and run after, an ability pressed on it refused; units sent through it path around it and it doesn't budge; the save round trip while disabled; a recast refused by the cooldown. Amend after each test that passes.
4. **The def's tests** (the checklist): `Ruleset::check`'s new refusals (`ruleset/check/tests.rs`), the structure tests for `bases`, `leash`, `queueable` (`ruleset/tests.rs`, as M8-3's `a_cast_on_itself_is_structure_and_its_numbers_live`), and the round trip the checklist names.
5. **The docs:** a Disable entry in `docs/architecture/combat.md` beside Stasis's; `crate::acts` where the architecture docs list the sim's modules (grep); module docs cite the design, never quote it.
6. **The end checks, once each:** `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals data::` and the tuning test program.

## Running beside you
- **M9-U1, then M9-C1** (the menus: `crates/game/src/front_end*`). Keep out of those.

## Commit
Amend M8-4a's commit as you go; at the end its subject is `M8-4a: Disable's core: the state, the cast, one can-act predicate, a held body (0567, 0572)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **M8-4b's part:** the leash, the other ends, the paused processes, the removal path, invariants.
- **The Psion's def:** give it nothing yet (M8-7).
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset --hard`, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit (the cherry-picked M8-3 stays as it is).
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: what failed and what you fixed; the six sites and the gate's answers (what changed for a falling or in-delay unit: nothing, or what); the turret; the tests (each, green or not); the checks; anything left. Then **Handoff**, at most 6 lines, for M8-4b and M8-6.
