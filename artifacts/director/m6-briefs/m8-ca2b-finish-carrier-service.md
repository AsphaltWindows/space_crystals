# Task M8-CA2b: finish M8-CA2's service aboard and aura: the build, the tests, the docs, the end checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then M8-CA2's brief for its design locations, its reading of Q0256 and its goals (skip its "Your first command"): `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m8-ca2-carrier-service-aboard-and-aura.md`. Don't read `ARCHITECTURE.md`, the plans or other briefs. **M8-CA2 filled 140k in 74 calls: keep yours tight.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); don't read the whole diff (its file list: `git show --stat HEAD`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: a build can take 15 minutes. Wait for it and don't edit meanwhile** (M8-CA2 and M8-DT both edited during their first build and stopped with nothing compiled). Start no timers or sleeps of your own. Amend after each step that works.

## Your first command
Your worktree starts at origin/master. Bring in the Star Portal's rally (one commit, `0330a7d6`, its gate running) unless master has it by now, then M8-CA2's work in progress (one commit, `0179c7c8`), seed your build cache from an idle one (built at master's code), and build, in the background:
`(git log --format=%s -40 | grep -q "^M8-CA1c: the Star Portal's rally" || git cherry-pick 0330a7d6) && git cherry-pick 0179c7c8 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a6c91e97c57cfe5b3/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Where M8-CA2 stopped (its report; written, never compiled or run)
- **The aura**: data only, `regeneration_aura` (6, 2.0, Air) on the Carrier's def, with a check in its def test.
- **The service**: `ServiceAboardDef { repair_per_second, charge_frames, overcharge: ObjectKind }` on `UnitDef::service_aboard` (serde default, `None` in `UnitDef::NONE`). The Carrier's is 10.0, 128 and the Shield Battery, whose Overcharge cast gives the amount and the time.
- **New module `crate::service_aboard`** (`crates/sim/src/service_aboard.rs`): `def_of`, `Charge { None, Charging(Progress), Charged }` with `step`, `is_charged` and its `StateHash`, `repairs` and `charges` (the picks, independent: Q0256's reading), `overcharge(def)`.
- **The step**: `Sim::step_service_aboard` (`sim/holding/service.rs`), in `sim/phase.rs` right after `step_repairs`, each carrier in id order, skipped while the carrier is held (`acts::held`).
- **The state**: `Held::charge` (`network.rs`), saved only while set, hashed under `Held`'s tag 3 (confirm it is the next free tag of that namespace and that nothing else uses it); `charge: Default::default()` added by sed where a `Held` is built (7 places).
- **The gain**: `leave_hangar` finds the carrier's kind and calls a new private `Sim::leave(unit, kind, pos, facing)`, which overcharges a Charged passenger after `put_on_map`; `throw_out` calls `leave` with a new `ThrowOut::kind` (the carrier is gone by then); `launches.rs` untouched.
- **The Overcharge's expiry aboard**: `buffs::step` already steps held units (no change).
- **The read for M8-CA3**: `held.charge.is_charged()` on what `Sim::passengers` returns.
- **Tests**: 14 in `crates/sim/src/sim/holding/service/tests.rs`, none run.

## Goal, in this order
1. The workspace compiling (likely spots: `hangar.rs`' imports; what the tests reach (`network::Place`, `Sim::stasis`, `overcharge`, `take_off_map`); the borrows in `service.rs`; rustfmt in the tests).
2. **The 14 tests green** (`cargo test -p sc_sim --lib -- sim::holding::service::`), and covering each case of M8-CA2's goals 1 to 3, the aura's six behaviours included (write any that is missing, with the shared helper). A failing test: judge the rule against the design first; fix the code if it is wrong, the test if it set things up outside the rules. The Carrier's own Shields at 6 a second: check its natural regeneration rate if not.
3. **Docs**: the new step in `sim/holding.rs`' module docs and `crate::carry`'s; `service_aboard.rs`' module docs citing the design (never quoting). A ruleset check that the type `ServiceAboardDef::overcharge` names has an Overcharge cast, if the ruleset has a validation of that kind (grep `ruleset` for checks of defs naming other defs); if not, say so.
4. `cargo test -p sc_sim --no-fail-fast` green (the invariants run in many tests), then the end checks.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move: report any, don't re-bless); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M8-DT2** (the detectors: `vision/`, `network/services.rs`, five defs, `testing/invariants/detection.rs`, `crates/sim/tests/detectors.rs`, `radar/`, `null_chamber/`). Keep out of those.

## Commit
Amend M8-CA2's commit as you go, its subject at the end `M8-CA2: the Carrier's service aboard (repair, charging, the Overcharge on leaving) and its aura`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design** (a gap goes in your report), **the goldens**, **Launch Talons** and **the portal's rally** (as built), **the client** (M8-CA3: if a client match needs a new arm to compile, the plainest), the AI.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so), no interactive git; amend only M8-CA2's commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the build fixes; each test (green, or what it found and what you changed), and any you added; the hash tag (confirmed); the docs and the ruleset check; design gaps; the checks (each, green or not). Then **Handoff**, at most 2 lines, for M8-CA3 and M8-CA4.
