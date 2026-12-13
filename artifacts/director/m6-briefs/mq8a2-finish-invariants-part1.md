# Task MQ8a2: finish MQ8a, part 1: the invariants C2 (cooldowns), V3 (Disable), A2 (anchors) wired in, compiled and tested; X2 (stasis and orders) written

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then MQ8a's brief for the design locations and rules (skip its "Your first command" and its Goal list: yours is below): `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/mq8a-invariants-and-soak.md`. Don't read `ARCHITECTURE.md`, the plans or other briefs. **MQ8a spent 143k context in 55 calls, mostly reading: keep yours tight.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); the three drafts are yours to read whole once. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend after each step that compiles.**

## Your first command
Your worktree starts at origin/master. Bring in MQ8a's work in progress (one commit, `0dd527bb`, on the same base), seed your build cache from its worktree (idle; it built master clean), and build, in the background:
`git cherry-pick 0dd527bb && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ace102decd6efb3c6/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## What MQ8a left (its report; **nothing compiled**: the modules aren't in `invariants.rs` yet)
Three drafts in `crates/sim/src/testing/invariants/`:
- **C2, `cooldowns.rs`** (`Cooldowns`, `of`/`check`): every timer between 1 and its def's Cooldown; for a unit on the map at both checks, a timer falls by exactly 1 a tick, or stays if the unit was held in stasis that tick (in stasis at the previous check or now: the cooldown step comes early in the economy phase, the stasis release, `step_falls`, after it); a new timer needs a cast that tick (`CastOn { caster, spell }`, `AnchorLaunched { unit }`, or for Preserve `o.stasis == Some(now + time)`: a self-cast sends no event), starting at the full Cooldown − 1, or the full Cooldown if held; the start check skipped on a `RulesChanged` tick. Held units (passengers) are not compared tick to tick.
- **V3, `disables.rs`** (`Disables`; V1 and V2 are taken): no held unit disabled; a disabled unit's caster on the map and casting a Disable; the target of a listed base, not `below_ground`, not in stasis, within the leash (`past_leash`); `until` in `(now+1, now+time]`; a Disable gone or changed since the last check ended for a reason (time out, caster gone or past the leash, target in stasis), so a caster in stasis keeps its Disable.
- **A2, `anchors.rs`** (`Anchors`, on the map and held): an anchor in flight belongs to a type with the spell; `to` within `gu(max_distance)` of `from`; `launched ≤ now < lands_at ≤ launched + ceil(reach/speed)`; never replaced in flight; a new one matches the tick's `AnchorLaunched` with `launched == now` and `from` where the caster stood at the last check; one that disappears was used (`PhaseShifted`) or fizzled (`AnchorFizzled` at `to`, `lands_at == now`); a `PhaseShifted` unit had an anchor at the last check, its `from` that check's position, its `to` within `BESIDE` (`gu(4.0)`, placeholder: the design says "beside") of `anchor.at(now)`.

## Goal, in this order
1. **Wire them in** (`invariants.rs`): `mod cooldowns; mod disables; mod anchors;`, fields on `Invariants` set in `new`, each `check` chained into `rules()` as the others are; their ids in `Violation`'s doc, the module docs and `check_rules`' doc. Compile and fix the types (`SpellDef::cooldown` returns `u32` where `Tick` is used; `BESIDE` needs a const `gu` or a fn).
2. **A negative test for each** (JSON-edit a saved state, as `frozen.rs`' `a_stasis_or_a_delay_that_thaws_breaks_x1_or_y2`), each breaking one clause and checked for its id and message.
3. **Run `cargo test -p sc_sim --no-fail-fast`** (the invariants run in many sim tests): a new violation on master's behaviour: check the clause against the design first; a sim fix of up to about 20 lines goes in its own commit `MQ8a fix: …` with a test; anything larger, or a clause the design doesn't settle: report it with its reproduction (test, tick, unit) and leave that clause out with a note. Never weaken a clause silently.
4. **X2, stasis and orders** (`stasis.md > Rules`, the "Orders are dropped" item and "Frozen in time"), stateless, in `frozen.rs`: a unit in stasis has an empty `orders.queue`, no `orders.current` unless `orders.deploying()` (a process the design keeps), `attack.target` and `attack.location` both None, and no attack phase among Aiming, AimingAt, Firing, FiringAt. **A likely conflict:** `stasis::drops_orders` calls only `engage(None)`, which keeps a turret's Aiming phase and a Firing phase, while the design abandons an attack sequence under way. Write a test (a unit put in stasis mid-Firing, and a turret mid-Aiming); if the sim keeps them, abandon the sequence in `drops_orders` (its own `MQ8a fix:` commit, with the test) if it's small; else report it. A golden that moves because of the fix: report which and why, don't re-bless.
5. Its negative test; `cargo test -p sc_sim --no-fail-fast` again.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move without the Director); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Left for MQ8a3 (don't start them)
E2 (energy), O2 (around-caster casts), U3 (underground), the aura's negative test, the Psion in the soak fight, the docs' invariant list.

## Running beside you
- **M8-7b** (the client's stasis refusal feedback: `crates/game/`, `qa/`). Keep out of both.

## Commit
Amend MQ8a's commit as you go, its subject at the end `MQ8a: the invariants C2 (cooldowns), V3 (Disable), A2 (anchors), X2 (stasis and orders)`, ` WIP` dropped only when every check is green; fixes in their own commits before it. Messages end with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design** (a gap goes in your report), **the client**, **the AI**, **the goldens**.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only MQ8a's commit and your own fix commits.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: each invariant (id, module, negative test, any clause left out and why); what the sim tests found; the X2 conflict (kept or fixed, the test, goldens); the checks (each, green or not). Then **Handoff**, at most 4 lines, for MQ8a3.
