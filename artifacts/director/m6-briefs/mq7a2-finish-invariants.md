# Task MQ7a-2: finish M7's soak invariants: compile, finish, run

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then MQ7a's brief, for what was asked: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/mq7a-soak-invariants.md`: its "Why" and Goal items 1 and 2 are yours; **items 3 to 5 (the soak fight, the AI games, the Missile Turret's test) are not: MQ7a-3 does them after you.** Don't read `ARCHITECTURE.md` or other briefs.

**Budget your context: your predecessor used all of it in 85 calls without compiling once.** Compile early and often. Read functions, not files (`grep -n` then `sed -n 'a,bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output piped through `grep -E '^error|^warning|panicked|FAILED|test result' -A5 | head -40`.

## Your starting point
Your worktree starts at origin/master. Bring in the work: `git merge --ff-only worktree-agent-a09a67b389f159a0f`, one commit, `MQ7a: ... WIP` (`898383ed`), **never compiled**. Its notes:
- **X1, stasis** (a rule, in `rules()`; `crates/sim/src/testing/invariants/frozen.rs`): only units in stasis; its end tick after now+1 and within now plus the longest Stasis Shield (`longest(OnUnitEffect)` from the defs); never in stasis and in a Transport's delay at once; no held unit in stasis; between two checks, a unit in stasis at both kept its position, facing, HP, Shields and energy exactly, and gained no buff. **Y2, Transport's delay** (a rule, same file): it arrives after now and within now plus the longest delay; a unit in its delay at both checks kept its position and facing. A `Frozen` before-state is a field of `Invariants`. Negative test `a_stasis_or_a_delay_that_thaws_breaks_x1_or_y2`.
- **N2, the Regeneration Field** (a rule; `testing/invariants/fields.rs`, called from `FieldCapability::invariant` in `regeneration_field.rs`): on only for a type that has one, and only with energy above 0; held units too. Its negative test assumes a fresh Shield Battery has energy above 0.
- **R2, the reload clocks, and R3, the damage ramp** (`testing/invariants/reloads.rs`): drafted, not wired: add `mod reloads;` to `testing/invariants.rs`; call `reloads::reloads` from `KeptReloadsCapability::invariant` (`kept_reloads.rs`); add a `reloads::Ramps` before-state to `Invariants` as `Frozen` is, and call `reloads::ramps` in `rules()`; its test module's tail is broken (`concat_arrays` doesn't exist): rewrite it (models: SlingerMissile, SlingerRifle, RifleLegionnaire).
- **Not started:** **V2, detection** (for each object its owner's rule hides and each other player: with no complete detector of that player covering it, `sim.vision().sees(p, o)` is false; phase 5f runs last in the tick, so the current positions are the right ones; in `rules()`); **J1's extension** (`testing/invariants/relays.rs`: no Prism in stasis is a link of a lock or armed; casts run before the relay step, so no grace tick); the module doc's lines for X1, Y2, N2, R2, R3, V2 and the `Violation` name list in `invariants.rs`.
- **Risks it saw:** Y2: a unit in a Transport's delay isn't stationary in `movement/scratch.rs::body_of`, so others might push it (if so, that is a real bug: report it); R2: a transform after combat could leave a reload's `elapsed` past its new, shorter reload (find out which the design wants before calling either a bug).

## Goal
1. **Compile** the WIP, then wire and finish R2 and R3, then write V2 and J1's extension; each with its negative test, its module-doc line and its name in the list.
2. **Run**, in this order: `cargo test -p sc_sim --lib -- testing::invariants`; `cargo test -p sc_sim --lib`; `cargo test -p sc_sim --test sim_game`; `cargo test --workspace --test sim_golden` (no golden may move: an invariant a golden breaks is either wrong or a real bug); the seed sweep `cargo test -q -p sc_sim --test sim_game -- --ignored seed_sweep`; the other sim test programs (`cargo test -p sc_sim --no-fail-fast`). Where an invariant fails: find out if the invariant is wrong (fix it) or the sim is (a real bug: report its test or seed and tick, what broke, and don't fix the sim; mark that invariant's check so the runs stay green only if the Director's message says so: otherwise leave it failing and report).
3. **The checks**, once each, at the end: `cargo test --workspace --no-fail-fast` to the end; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.
4. **The commit:** amend MQ7a's commit; its subject becomes `MQ7a: M7's soak invariants` (the soak fight is MQ7a-3's), keeping ` WIP` only if anything of items 1 and 2 is left; its message ends with:
   Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
   Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
   Amend after each part that passes, so a handoff loses nothing.

## Running beside you
- **E11b** (the stasis shell and the field's ring): the client only. Keep out of `crates/game`.

## Don't
- **The sim's rules:** change none (see Goal 2).
- **The soak fight** (`crates/sim/tests/pairings/soak/`), the AI games, the Demolisher's tests: MQ7a-3's.
- **The design:** don't change its rules or numbers. **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report. Start no timers or sleeps of your own.

## Report
At most 10 lines: each invariant (name, what, rule or state) and its negative test; the runs and their results; each failure found (a wrong invariant fixed, or a real bug: where, seed or test, tick, what); the two risks (bug or not); the checks; anything left.
