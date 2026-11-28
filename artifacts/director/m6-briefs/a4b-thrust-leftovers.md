# Task A4b: A4's leftovers: the Prism's R greying test, a click on the Prism itself, and 0489's test

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **This is a small phase, and your budget is 35 tool calls, a hard limit.**

## Where things stand
- **A4 (merged)** made the Prism's queued thrusts claim their charges, and refuses a thrust at its own position (`crates/sim/src/thrust.rs`: `claimed`, `unclaimed`, `stands_on`). The gate's `check_thrust` (`crates/sim/src/sim/gate/orders.rs`) refuses, in order: `LacksAbility`, `NoCharges`, `ChargesClaimed` ("A thrust is queued for every charge left" in the client) and `ThrustAtSelf` ("No direction to thrust in"). The panel's probe already greys R on `ChargesClaimed` (`crates/game/src/command_ui/interface/conditions/probes.rs`).
- **A click on the Prism itself** while Thrust awaits its target is an object click, which the client refuses as an invalid target. Only a ground click becomes a Thrust (`crates/game/src/.../resolution.rs`, near line 458; find it with `grep -rn 'Thrust' crates/game/src --include=resolution.rs`).

## Goal
1. **The client test** (`crates/game/src/command_ui/interface/tests/prism.rs`, beside the existing Prism tests): R greys once every charge left is claimed by queued thrusts, and is available again after a Stop.
2. **A click on the thrusting units themselves:** while Thrust awaits its target, a click on one of the selected units that would thrust is sent as a Thrust at the ground point under the cursor (`target.ground`), so the gate refuses it with its own text. This is 0493's Verification 3: "Click R on the Prism itself. You get the refusal feedback, and the charge count is unchanged." A click on any other object is unchanged. Add a client test.
3. **0489's test**, in `crates/sim/tests/recruit_gathering/`, beside the existing tests:
   - a Recruit carrying 2 crystals, right-clicked onto an unfinished own Storage, assists it and still carries 2;
   - once the Storage completes, that Recruit's next delivery there counts.
   
   The design is `artifacts/designer/changes/0489-unfinished-drop-offs-take-no-deliveries.md`. The resolution's test is already in `rules.rs`, so don't repeat it.

## Don't
- Don't change the sim's thrust rules, or any other object click.
- Don't edit anything under `artifacts/`.

## Report
At most 5 lines: the three tests, the click's change, and the gate's result.
