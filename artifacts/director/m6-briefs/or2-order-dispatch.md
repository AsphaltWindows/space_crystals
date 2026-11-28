# Task OR2: Each order kind's check, start and run reached through the registry

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **This is a refactor of `crates/sim`: no behaviour changes, and no golden moves. Your budget is 80 tool calls, a hard limit.**

## Why
The order registry (`crates/sim/src/orders/registry.rs`) holds each kind's facts in its row. But a kind's check, its start and its run are still hand-written matches over every kind, so a new kind still edits each of them. The aim: a new kind is its row and its own module.

## Where things stand
- **The registry:** `order_registry!` makes `OrderKind`, `OrderSpec`, the payload accessors and the hash from the rows (`docs/architecture/behaviours.md > Adding an order kind`).
- **The start and the run:** `orders/run.rs`.
  - `update` is phase 5a: it completes the current order, starts the queued ones and runs the current one.
  - The start's matches set the unit's engagement, its Target Lock and its first `Behaviour`.
  - `run` matches on the kind and its `Behaviour`; most arms call the kind's module (`travel`, `gather`, `enter`, `unload` and the like).
- **The check:** `check_order` (`sim/gate/orders.rs`) has an arm per kind, inside shared filters: the tether, the takers and `onto_map`.
- **The registry phase's suggestion** (a suggestion, not a requirement):
  - give each row the module that runs it (`=> tag 0, in travel { .. }`);
  - have the macro generate the check, start and run dispatch, each arm calling the module's `check`, `start` or `run` with the payload's bindings;
  - each module's `run` unpacks its own `Behaviour` variant and returns the wrong-state result itself.

## Goal
1. **Dispatch from the registry:** each kind's check, start and run reach its module through the registry, not through a hand-written match over every kind.
   - **A default:** a kind with no step of its own takes one, whatever the code does for it today (no check beyond the shared ones, `Behaviour::Plain`, and so on).
2. **Each kind's module** holds its own check, start and run, with its kind's pairing with its `Behaviour` inside.
3. **The shared parts stay shared:**
   - the filters around the check;
   - the engagement and Target Lock rules that every start applies;
   - the completion and the queue in `update`.
4. **The doc:** update `docs/architecture/behaviours.md > Adding an order kind`: after this phase, a new kind edits its row, its module, and the client's arms.

## Tests
- **Count first:** before you change anything, run `cargo test --workspace --no-fail-fast` and keep the counts of passed and ignored tests. The same tests pass after, unchanged except renamed functions.
- **The goldens** pass unchanged: `cargo test --workspace --test sim_golden`.
- **A new test:** every kind dispatches to its module or to the default, for instance the registry's one-of-each list through the check and the start.
- **The full gate,** green.

## Don't
- **No behaviour change:** the same checks in the same order, the same rejects, and the same steps in each tick in the same order.
- Don't change what `Behaviour` hashes or how it serializes.
- **Don't touch the object capability code,** which the capability registry phase refactors beside you:
  - `new_object`;
  - `change_kind` (`sim/kinds.rs`);
  - `sim/load.rs` and `sim/removal.rs`;
  - the object part of `hash.rs`;
  - the invariants' chain (`testing/invariants.rs`).
- Don't change the client or the AI beyond what a renamed sim function needs.
- Don't edit anything under `artifacts/`.

## Report
At most 8 lines:
- the dispatch's shape, with one kind as an example;
- the matches over every kind that are left, with why;
- the tests, and the gate's result;
- a handoff for the client's phase: the client's arms over `OrderKind` (`command_ui/indicators.rs`, `command_ui/resolution/pointer.rs`, `command_ui/systems/outbox.rs`) and what the registry could give them.
