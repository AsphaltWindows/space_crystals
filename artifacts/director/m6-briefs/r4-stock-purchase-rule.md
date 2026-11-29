# Task R4: The stock's purchase rule as a parameter, and purchases that queue up to the free stock

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work", and the sections "M6 in the ruleset's form (T101): your checklist" and "X1's and X2's shapes", since you add a field to a def. Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 50 tool calls, a hard limit.** This is a mechanic. A later slice, GM, builds the Twister on it, so build no Twister here.

## Why
- **The design:** `systems/mechanics/spawned_objects.md > Stock and purchase`. When a purchase can run is a parameter of the stock:
  - **Queues up to the free stock:** the Twister's Buy Mine (`factions/gdo/units/twister.md`).
  - **Only once the previous object has ended:** the Drone Operator's Build Drone.
- **Today** (`crates/sim/src/stock.rs`): only the second rule exists, hard-wired. A press is refused while a purchase runs (`Unbuyable::Buying`), while the drone is out, and while the stock is full.
- **The audit** (`artifacts/director/x4-mechanics-audit.md > 5. Refactor candidates, and the order`, "The stock purchase") puts this rule before GM. Its shape is a purchase rule and a queued count. Goldens stay unchanged if the count is hashed only while it isn't zero.

## Goal
1. **The rule in the def:** `StockDef` gets its purchase rule as a field (an enum, named as you see fit), one value per rule of the design. The Drone Operator's def names its rule explicitly. Its behaviour, its refusals and its tests stay exactly as they are.
2. **Queued purchases:**
   - **A press** is paid at once, through the bank's checked spend, as today. It is refused (`Reject::StockFull`) when the items held, plus the purchase under way, plus those waiting, would pass the type's max.
   - **The purchases** run one after another at the type's frames each. From 0 of 3, three presses buy three items in exactly 3 × frames: the first at `frames`, the second at `2 × frames`, the third at `3 × frames`.
   - **The drone-out rule** belongs to the other rule only.
   - **The count waiting** lives in `Stock`. It is hashed inside the stock's tag 11, after `buying`, and only while it isn't zero (a sub-tag byte, then the count), so that no golden moves. The hash tag registry (`artifacts/director/hash-tags.md`) needs no new tag; say so in your report.
3. **Q0208, open:** the design doesn't say what happens to queued purchases when the carrier dies, or whether one can be cancelled. Build this assumption: the purchases still queued go with the carrier, with no refund, and there is no cancel. Mark it in the code where the rule lives: `Placeholder (Q0208 point 1)` for the death, `Placeholder (Q0208 point 2)` for the cancel.
4. **Its users read the rule:** `sim/drones.rs` (the Buy) and `sim/gate/orders.rs` (the Buy's refusals) call `stock::refusal`. Check the client (`crates/game`) for a copy of the refusal: a panel that greys F while a purchase runs must ask the sim instead.

## Tests
- **The rule's tests,** with a kind given the queuing rule by `test_defs` (m6-common: the sim's unit tests can give a kind other numbers):
  - three presses from 0 of 3: each is paid at its press, and the items arrive at `frames`, `2 × frames` and `3 × frames`;
  - a fourth press is refused as full;
  - with 1 of 3 held, two presses fit and a third is refused;
  - the death of a carrier with queued purchases refunds nothing (Q0208's assumption).
- **The new field is structural:** a ruleset that changes the rule has a `structural_diff`, and one that changes only the stock's numbers has none (m6-common's checklist).
- The Drone Operator's tests pass unchanged.
- **No golden moves:** `cargo test --workspace --test sim_golden`.
- `cargo test -p sc_sim --lib stock`, and the test programs that hold the drone tests (`grep -l drone_operator crates/sim/tests/sim_*.rs`).
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Don't
- Don't build the Twister, its mine, Lay Mine or its panel: those are GM's (`m6-briefs/m6gm-mines.md`, whose "Buy Mine presses queue" part this phase takes over).
- Don't change the Drone Operator's behaviour or its panel.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.

## Report
At most 6 lines:
- the rule's shape: the enum, the `Stock` field and its hash;
- where the Q0208 marks are;
- what the client read, and whether you changed it;
- the tests added, and the goldens' result;
- a handoff for GM: how the Twister's def names its rule.

Commit in your worktree: `Stock: the purchase rule as a parameter; purchases that queue up to the free stock`.
