# Task DS: a moving vehicle stops before its deploy starts (design change 0508)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 45 tool calls, a hard limit.**

Design change 0508 (`artifacts/designer/changes/0508-deploy-starts-after-a-full-stop.md`, answering Q0222) changes when a deploy's frames start. As built, they start in the order's tick while a moving vehicle brakes. Now the vehicle first brakes to a complete stop, and they start in the tick its momentum reaches zero.

## Why
- **The design:** `systems/mechanics/modes.md > Archetype: Deploy (an order)`.
- **As built:**
  - `crates/sim/src/vehicle_deploy.rs`, its module docs: the deploy in place, and the targeted deploy into a structure, which runs as the deploy in place once it arrives;
  - the deploying units: the Artillery Rig and the Laser Battery deploy in place, and the Prospector deploys into the Outpost (check the defs for others with the Deploy archetype);
  - the tests: `crates/sim/src/sim/tests/deploy_at.rs`, and the Rig's and the Laser Battery's test modules.
- **The soak check Y1** (`crates/sim/src/testing/invariants/still.rs`, MQe's): a deploying or deployed unit holds still. It allows the braking while the frames run, which Q0222 asked about. It can now be strict.

## Goal
1. **The rule:**
   - a unit given Deploy without Shift brakes to a complete stop, as at any order that stops it, driving nowhere and attacking nothing meanwhile;
   - the switch's frames start in the tick its momentum reaches zero, so a deploy from full speed takes its braking time longer;
   - a unit at rest starts at once, as now;
   - **the targeted deploy:** a unit that reaches its site still moving stops before its frames start, if the doc's rule covers it. Say how you read it;
   - **Undeploy** starts from rest anyway: check it, change nothing.
2. **Y1, strict:** no movement at all while switching or deployed, unless the tick's inputs teleported it. Its negative test still breaks it.
3. **Tests,** by 0508's Verification:
   - an Artillery Rig deployed at full speed coasts to a stop, and only then do its 48 frames run;
   - the total time from the order is its braking time plus 48 frames;
   - the tests that counted the frames from the order: update them to count from rest, and say which.
- **Code marks:** remove any `Placeholder (Q0222)` mark (`grep -rn Q0222 crates`).
- **The hash:** if you add state, take the next tag above the highest in its namespace (`artifacts/director/hash-tags.md`, the rule since 2026-11-29), and name it in your report.

## Checks
- `cargo test -p sc_sim --lib`;
- the test programs with the deploy, vehicle and Laser Battery tests (`grep -lE 'deploy|vehicle|laser' crates/sim/tests/sim_*.rs`) and `cargo test -p sc_sim --test sim_game`;
- **the seed sweep,** `cargo test -q -p sc_sim --test sim_game -- --ignored seed_sweep`: with Y1 strict, a failure is a wrong rule or a real bug, so find out which;
- `cargo test --workspace --test sim_golden`: goldens with a deploy from motion may move. Re-bless only those, and say why each moved;
- `cargo test -p sc_ai`: if a row moves, say which and why;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- One commit: `DS: a moving vehicle stops before its deploy starts (0508)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit as each part goes green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **MQb5**, a QA pass: `qa/walkthrough/m6/` only. Its Rig scene (g5) deploys from a standstill.
- **The Director's gate** on SM (where the Shadebringer's smoke is laid: `patches.rs`, the vision's docs, the smoke tests and the `syndicate_smoke` golden). Keep out of them.

## Don't
- **The footprint's blocking** during a targeted deploy: as built (0505), and DF's fix of the enemy's paths, merged before you.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the rule as built now, for the deploy in place and the targeted one;
- Y1, and the seed sweep;
- the tests, and those you updated;
- the goldens and `sc_ai` rows that moved, and why;
- anything left.
