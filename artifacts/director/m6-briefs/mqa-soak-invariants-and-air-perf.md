# Task MQa: M6's soak invariants, and `air_perf`'s landing scene

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work". Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 45 tool calls, a hard limit.**

This is the first part of MQ, M6's QA (`artifacts/director/m6-plan.md > #### MQ: M6's QA`): its soak invariants and one perf scene. A walkthrough with shots and the playtest notes come after, in other phases. No golden may move.

## Why
- **The invariants:** `crates/sim/src/testing/invariants.rs` and its modules. Read the module doc first: it lists every invariant, I1–I7, V1, … U1, with where each lives. Each has a negative test: a state edited to break it, which the check must catch.
- **The sweeps** that run them: `TestSim` after every tick; the golden games (`Invariants::check`); the fuzz (`Invariants::check_rules`, the game's rules alone); the seed sweep (`crates/sim/tests/robustness.rs`).

## Goal
1. **The six invariants MQ asks for.** Some exist in part, so for each, check what the existing ones cover, and add only what is missing:
   - **ammo stays within [0, max]:** L1 (`landings.rs`) checks the rearming against the ammo, but not its bound. Cover every aircraft, in the air, down and held;
   - **a landed aircraft is on its owner's Airfield's pad:** L1 has it on "an Airfield in the game". Check the design on whose Airfield: `systems/mechanics/` and the GDO's and the Syndicate's airfield docs. If an ally's is allowed, the invariant says so. If the docs don't say, keep L1 as it is and report it;
   - **every passenger's carrier exists:** U1 (`carriers.rs`) has it. Confirm, and add nothing;
   - **a burrowed unit is hidden from every other player:** new. See `factions/syndicate/units/subterranean_transport.md` (burrowing) for who may see it; M6 has no detection. Check it through what each player's vision shows of the object;
   - **the armed Prism has a live chain:** new. Use the relay's chain, `crates/sim/src/relay.rs`, and `factions/syndicate/units/prism.md`, with the Laser Battery's and the Relay's docs. Every link is a live object of the Prism's owner that the chain's rules allow;
   - **battery charges stay within [0, capacity]:** new, or an extension of D1 (`tethers.rs`, the drone's battery). First find which charges these are: the drone's battery, or the `UnitDef::charges` that the Prism's def has. Bound each kind that exists.
2. **For each new or extended check:**
   - a letter-and-number name in the module doc's scheme;
   - a line in the module doc;
   - a negative test;
   - a decision whether it is a rule of the game (`check_rules`, run by the fuzz) or of the state only. Follow how the neighbours decide.
3. **`air_perf`** (`crates/sim/tests/air_perf.rs`): a second scene, beside `perf_40_sparrows`, in its form:
   - Hornets landing on Airfields and rearming;
   - Phantoms going in and out of a Tier 3 Tunnel's air doors;
   - each phase timed.
   - Ignored by default, like the first. Run it once in release, and put its numbers in your report.

## Checks
- `cargo test -p sc_sim --lib`: the invariants' unit and negative tests;
- `cargo test -p sc_sim --test sim_game`;
- **the seed sweep,** which runs every invariant over 256 seeds: `cargo test -q -p sc_sim --test sim_game -- --ignored seed_sweep`. A new invariant that fails there is either a wrong invariant or a real bug:
  - find out which;
  - fix a wrong invariant;
  - report a real bug with its seed and tick, and don't fix the sim;
- `cargo test --workspace --test sim_golden`: the goldens check the invariants too; none may move;
- the test programs of the code you read for each invariant (air, carriers, Tunnels, the relay);
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- One commit: `MQa: M6's soak invariants; air_perf's landing scene`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- **Commit early:** once it is green, commit, and amend as you go. If the budget message comes before then, commit as WIP anyway.

## Running beside you
Check `git log --oneline -10 master` at your start.
- **CB** (the Bastion): `defs/cults/units/bastion.rs`, the Chop Shop, the Bastion's tests and client.
- **GB2** (the Bunker and the First Aid Tent), in the Director's gate or finishing: the GDO's defs for those three, `sim/sites.rs`, the shield on entering.

## Don't
- **The sim's rules:** don't change them. An invariant that a rule breaks is a bug report, not a fix.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.

## Report
At most 7 lines:
- each of the six: existing, extended or new, with its name, and whether the fuzz runs it;
- the design points you checked: whose Airfield, who sees a burrowed unit, the chain's rules, which charges;
- the seed sweep's result, and any real bug found, with its seed and tick;
- `air_perf`'s new scene: what it times, and its numbers.
