# Task MQ8a2b: finish MQ8a2: three red sim tests, the stasis attack-sequence fix, the end checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. **MQ8a2 spent 146k context in 110 calls: keep yours tight.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); don't read the whole diff. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); run single tests by name while you fix. Start no timers or sleeps of your own. **Amend after each step that works.**

## Your first command
Your worktree starts at origin/master. Bring in MQ8a2's two commits (`3cdd43bb` the invariants, `601e3e8f` the fix, both WIP, on an older base: no overlap with what master gained since), seed your build cache from its worktree (idle; built with them), and build, in the background:
`git cherry-pick 3cdd43bb 601e3e8f && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aad1a1f3e8de90822/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Where MQ8a2 stopped (its report)
- **Done, compiling, negative tests passing:** C2 (`testing/invariants/cooldowns.rs`), V3 (`disables.rs`), A2 (`anchors.rs`), wired into `invariants.rs`; a shared test harness `invariants/edits.rs` (`a_tick_on`, `psions()`). **X2** (`frozen.rs`' `orders`: a unit in stasis has no queue, no current order but a deploy, no `attack.target`/`location`, no Aiming/AimingAt/Firing/FiringAt) is wired; its negative test `a_unit_in_stasis_with_an_order_or_an_attack_under_way_breaks_x2` has not been seen passing.
- **The fix** (`601e3e8f`, `stasis::drops_orders`: `attack.cancel()` on Aiming, AimingAt, Firing, FiringAt, for `stasis.md > Rules`: an attack sequence under way is abandoned): its test `its_attack_sequence_under_way_is_abandoned` (`sim/stasis/tests.rs`) **fails**: the test builds its unit with `Object::new`, which has no orders, and `drops_orders` returns early on a unit without orders before the attack code.
- **Red `cargo test -p sc_sim --lib`: 3 failures** (1199 passed):
  1. the fix's test above;
  2. `sim::stasis::tests::untouched::a_crusher_driving_into_light_infantry_in_stasis_crushes_nothing`, tick 4: X2 says "#2 (Peacekeeper) is in stasis engaging Some(ObjectId(1))". Undiagnosed;
  3. a Disable test (`disable` module's tests; the one asserting "still disabled", line ~430): its hand-set Disable was 300 ticks, beyond the spell's 80 that V3 allows; MQ8a2 cut it to 80 and moved the friend's goal "past the bike", and the friend now takes more than 80 ticks to pass.
- `--test sim_game`'s two `design_citations` failures (MQ8a2's comments) fixed, not re-run. Not run: the workspace tests, `sim_golden`, fmt, clippy.

## Goal, in this order
1. **The fix:** abandoning the attack sequence must not depend on the unit having orders: in `drops_orders`, cancel the sequence before (or regardless of) the early return for a unit without orders. Then the fix's test passes as written (also assert the attack's target and location are cleared).
2. **The crusher test:** find out why the Peacekeeper is engaging in stasis. If the test sets stasis by hand (not through `Sim::stasis`, so nothing was dropped), make it go through the sim's stasis entry. If the sim engages a target for a unit in stasis (auto-targeting or a carried-over engage running while it is frozen), that's a sim bug against `stasis.md > Rules` (it can't act): fix it in the fix commit if it is about 20 lines or fewer, with a test; else report it with its reproduction and leave X2's attack clauses on (the test failing is the finding: don't weaken X2).
3. **The Disable test:** keep its "still disabled" assert and the spell's real 80 ticks: start the friend closer, or end the test as soon as it has passed the bike.
4. `cargo test -p sc_sim --no-fail-fast` green (X2's negative test seen passing), then the end checks.

## Goldens
The fix may move goldens where a unit is put in stasis mid-attack (a Stasis Shield or a Preserve: e.g. `colonists_shield_battery`, `colonists_psion`). For such a golden only: confirm the first difference comes at or after a stasis that lands on an attacking unit, then re-bless it (as `crates/sim/tests/golden/` says) and name it in your report with that tick. Any other golden that moves: report it, don't re-bless.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Commits
The fix (`MQ8a fix: a unit put in stasis abandons its attack sequence under way`) is on top after the cherry-picks: amend it with the fix's own changes (its code, its test, any sim change for the crusher case). Put everything else (test setups, invariants) in **one extra commit** on top, `MQ8a: test setups and invariants, finished`, amended as you go; the Director squashes it into the invariants commit at the merge. No interactive git (no `rebase -i`). ` WIP` dropped from the subjects (amend the fix's message before you make the extra commit, or say which still carry it) only when every check is green. Messages end with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **E2, O2, U3, the soak fight, the docs' invariant list** (MQ8a3's), **the client**, **the AI**, **the design** (a gap goes in your report).
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend or fix up only these two commits.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the fix (what moved where; its test); the crusher test (test or sim, what you changed); the Disable test; goldens re-blessed (each, its tick) or moved; the checks (each, green or not). Then **Handoff**, at most 3 lines, for MQ8a3.
