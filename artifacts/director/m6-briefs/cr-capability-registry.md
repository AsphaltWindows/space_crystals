# Task CR: The capability registry: one list of an object's capabilities, each one's lifecycle in its module

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **This is a refactor of `crates/sim`: no behaviour changes, and no golden moves. Your budget is 80 tool calls, a hard limit.**

## Why
Adding a capability to objects today edits about ten places in eight files: `artifacts/director/x4-mechanics-audit.md > 3. Hubs`, its "A new capability" bullet and proposal 2 (read only that section; its line numbers are out of date). The aim is that adding one edits its own module, one row in a list, and the client where it has commands. The order registry (OR1, `crates/sim/src/orders/registry.rs`) did the same for order kinds.

## Where things stand
- **A capability** is an optional part of an `Object`: what some kinds have and others don't, such as a landing, a carrier's hold, an energy pool, tanks, a toggle, a garrison. Each is set from the kind's def when the object is made, and rebuilt when it changes kind.
- **Its lifecycle is spread out.** Find each by name, not by line:
  - **made:** the `Object` literal in `new_object`, and the fresh parts in `sim/kinds.rs`;
  - **its def's default:** `UnitDef::NONE` (`defs/defaults.rs`);
  - **hashed:** the destructure in `hash.rs`, each part under its tag;
  - **loaded:** `sim/load.rs`;
  - **a change of kind:** `change_kind` in `sim/kinds.rs`;
  - **removal:** what the removal path forgets (`sim/removal.rs`);
  - **checked:** an invariant module, and its link in the chain (`testing/invariants.rs`).
- **The precedents:** `kind_registry!` (`defs.rs`) and `order_registry!` (`orders/registry.rs`).

## Goal
1. **The trait:** a `trait Capability` with one method per step above, such as `fresh`, `hash`, `forget`, `invariant` and `on_change_kind`. Choose the signatures from what the code does today. A step that a capability doesn't take keeps the trait's default.
2. **The list:** one file, `crates/sim/src/sim/capabilities.rs`, names every capability in hash order. `new_object`, load, `change_kind`, removal and the invariants iterate it instead of naming each part.
3. **The hash:** each capability writes the same bytes, under the same tag, in the same order. No golden is re-blessed. The core fields every object has (position, HP, owner and the like) are not capabilities: they stay as they are.
4. **What stays:** a capability's own step in the tick (`phase.rs`), its orders, and the client are not this phase. `Object`'s fields may stay where they are, the list reaching them through accessors.
5. **The doc:** a short section "Adding a capability" in `docs/architecture/object-model-state.md`:
   - the module, the row, and the hash tag (always the next free number, never reused);
   - what the trait's defaults give a capability that has no step of its own.

## Tests
- **Count first:** before you change anything, count the tests that pass. The same tests pass after, and no test changes beyond a renamed function.
- **In `capabilities.rs`:** the list's tags are unique, and in the order the hash writes them.
- **The goldens** pass unchanged: `cargo test --workspace --test sim -- golden`. If the sim tests have been split into several programs by then, run the program that holds `golden/`.
- **The full gate,** green.

## Don't
- Don't change any behaviour, or the order of anything the hash writes.
- Don't move a capability's step in the tick, or its orders.
- Don't change the client beyond what a renamed sim function needs.
- Don't edit anything under `artifacts/`.

## Report
At most 8 lines:
- the trait and the list, with one capability as an example;
- the places that now iterate the list, and any that still name the parts, with why;
- any capability you left out of the list, and why;
- the tests, and the gate's result.
