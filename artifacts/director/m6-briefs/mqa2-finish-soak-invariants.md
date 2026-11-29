# Task MQa2: Finish MQa: M6's soak invariants, compiled, tested and swept

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work". Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 40 tool calls, a hard limit.**

MQa wrote M6's soak invariants and stopped at its budget before the code ever compiled. Its brief is `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/mqa-soak-invariants-and-air-perf.md`: its goal 1 and 2 and its checks stand. Its goal 3, `air_perf`'s scene, is no longer yours: another phase takes it.

## Start
- **Take MQa's work:** your worktree is fresh from master, so `git reset --hard worktree-agent-afab7a858e45f0b9c`. That branch is master plus MQa's one WIP commit.
- **First build:** a fresh worktree's first build is slow on this loaded machine. Run `cargo build -p sc_sim --tests` once, in the foreground, with a long timeout, before anything else.

## What MQa wrote, uncompiled
- **L1** (`testing/invariants/landings.rs`), extended:
  - every aircraft's ammo is at most its max, on the map and held (`u32`, so never below 0);
  - a landed aircraft's Airfield is its owner's, by `aircraft_landing.md > Assigned base` and `gdo/structures/airfield.md`;
  - two negative cases: 99 rounds, and another player's Airfield.
- **U1:** unchanged; it covers the carriers.
- **X1, new** (`burrows.rs`): a burrowed unit is hidden from every other player, through `Vision::sees`. A neutral owner's is skipped and marked a placeholder. It is in `rules()`.
- **J1, new** (`relays.rs`): the armed Prism's chain, by `relay.rs` and `laser_battery.md > Relay`, run through `RelayCapability::invariant`. It allows a unit with no lock, since `relay::forget` and a change of kind drop locks before the next relay step. Its negative test covers 8 edits.
- **Q1, new** (`thrusts.rs`): a unit has spent at most `ThrustDef::charges` thrust charges (the Prism's 3), held units too, through `ThrustCapability::invariant`.
- **MQa's guesses:**
  - the `ObjectKind::Rifleman` name in X1's test;
  - the JSON shapes `"relay": {"Lock": [..]}` / `{"Armed": [..]}` and `"thrust": {"used": n}`;
  - J1's test positions, which assume 64 su a tile and `gu(8)` about 512 su;
  - `mod relays` placed after `research` in `invariants.rs`.

## Goal
1. **Build it and make it green:** `cargo test -p sc_sim --lib -- invariants`. Fix the compile errors and the guesses.
2. **Make each check able to fail.**
   - **X1, as written:** its negative test can't fail, because it asks the same `Vision::sees` that does the hiding. Point it at what each player is actually given instead: the per-player view that the client and the computer players read. Its negative test then breaks that view, not the rule.
   - **If no such separate view exists,** say so, and keep X1 only if it checks something `Vision` doesn't already guarantee, for example that a burrowed unit is in no other player's visible objects after the vision step.
   - **J1:** keep its allowance only for the tick in which a lock is dropped. If an armed Prism can stay without a live chain for longer, that is a finding to report, not something to allow.
3. **The checks:**
   - `cargo test -p sc_sim --lib`;
   - `cargo test -p sc_sim --test sim_game`;
   - **the seed sweep,** `cargo test -q -p sc_sim --test sim_game -- --ignored seed_sweep`:
     - a new check that fails there is either a wrong invariant or a real bug, so find out which;
     - fix a wrong invariant;
     - report a real bug with its seed and tick, and don't fix the sim;
   - `cargo test --workspace --test sim_golden`: the goldens check the invariants; none may move, and none may fail;
   - the test programs with the air, carrier, Tunnel, Subterranean Transport and relay tests (`grep -lE 'air|carr|tunnel|transport|relay|prism' crates/sim/tests/sim_*.rs`);
   - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- **Amend** MQa's commit, and give it the final message: `MQa: M6's soak invariants (L1 extended; X1, J1, Q1)`.
- Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **MQd** (`air_perf`'s landing scene): `crates/sim/tests/air_perf.rs` only.
- **The Director's gate** on CB (the Bastion) and GB (the Bunker), which may be on master by your merge.

## Don't
- **The sim's rules:** don't change them. An invariant that a rule breaks is a bug report, not a fix.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't leave cargo runs going in the background when you report.

## Report
At most 6 lines:
- each check: its name, what it checks, and whether the fuzz runs it;
- X1's and J1's changes;
- the seed sweep's result, and any real bug, with its seed and tick;
- the goldens and the other checks.
