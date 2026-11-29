# Task MQd: `air_perf`'s second scene: Hornets landing, Phantoms at the air doors

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work". Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 30 tool calls, a hard limit.**

M6's QA (`artifacts/director/m6-plan.md > #### MQ: M6's QA`, its Perf) asks for `air_perf` with Hornets landing and Phantoms at the doors. You write that scene. It is a timing test only, with no checks of the game's rules, and it changes no game code.

## Why
- **`crates/sim/tests/air_perf.rs`:** its doc, and its one test, `perf_40_sparrows`. It is ignored by default and times each phase with `timed_step` and `line`. Your scene is a second test in the same form and file.
- **The setups to copy:**
  - Hornets landing and rearming: the landing tests in `crates/sim/tests/air/` (the Airfields, `Rebase`, AttackGround to empty the ammo);
  - Phantoms through a Tier 3 Tunnel's air doors: `crates/sim/tests/air_doors/entering.rs`, which shows what the network needs, for example an Aerospace Assembly.

## Goal
1. **`perf_hornets_landing_and_phantoms_at_doors`,** ignored like the first, on a flat map:
   - **Player 1, the GDO:** 4 Airfields and 16 Hornets, each rebased to one. An AttackGround on open ground, re-issued every 200 ticks, empties them, so that they fly home, land and rearm over and over. There's nothing there that can die.
   - **Player 2, the Syndicate:** a Tunnel at Tier 3 (`DebugCommand::SetTier`, if the setups use it) and about 12 Phantoms, cycling in and out: `OrderKind::Enter` onto the Tunnel, then an Eject of the Phantoms, alternately.
   - Auto-targeting off, so only the orders act.
   - Run long enough for several cycles of both, about 640 ticks like the first.
   - Each phase timed and printed, as `perf_40_sparrows` does.
2. **The file's doc:** a paragraph on the second scene, in the first's style, with its run command.
3. **Run it once in release:**
   `cargo test -p sc_sim --release --test perf air_perf -- --ignored --nocapture --test-threads=1`.
   Check that both cycles really happen in the run, for example by counting landings and ejects in a quick debug print that you remove afterwards. Put its numbers in your report.

## Checks
- `cargo test -p sc_sim --test perf`: the ignored tests compile, and nothing else breaks;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- One commit: `MQd: air_perf's second scene, Hornets landing and Phantoms at the air doors`. Every commit message ends with:
  Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- If the budget message comes before the end, commit what you have, marked WIP.

## Running beside you
- **MQa2** (the soak invariants): `crates/sim/src/testing/invariants/`.
- **The Director's gate** on CB (the Bastion) and GB (the Bunker).

## Don't
- **Game code:** don't change any. Don't edit anything under `artifacts/`. Don't run the full test suite.
- Don't leave cargo runs going when you report.

## Report
At most 5 lines:
- the scene: its units and orders, and the counts of landings and ejects in the run;
- its numbers, phase by phase, beside `perf_40_sparrows`'s from the same run;
- anything left.
