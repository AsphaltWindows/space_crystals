# Task OR1: The order registry: one row per order kind, and each kind's facts from it

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **This is a refactor of `crates/sim`: no behaviour changes, and no golden moves. Your budget is 80 tool calls, a hard limit.**

## Why
Adding an order kind today edits 17 exhaustive matches in 13 files: `artifacts/director/x4-mechanics-audit.md > 3. Hubs`, its first bullet and proposal 1 (read only that section). The aim is that adding one edits a table row, the order's own module and the client's presentation. This phase builds the table and moves the facts about each kind into it. A second phase, OR2, will move `check`, `start` and the run into each order's module.

## Where things stand
- **The enum:** `OrderKind` (`crates/sim/src/orders.rs`) has about 31 variants: unit, one-field and struct variants. Its JSON form is in every replay and golden.
- **Its exhaustive matches:** `grep -rn 'OrderKind::Thrust' crates --include=*.rs` finds them, since each names every variant.
  - **Facts about a kind (this phase):**
    - `OrderKind::target`, `Order::destination` and `Order::outlives_target` (`orders.rs`);
    - `tether::allows` and `vehicle_deploy::moves`;
    - `orders/destinations.rs` and the hash (`orders/hash.rs`);
    - the match in `defs/units.rs`;
    - `Sim::give_order` (`sim/commands.rs`) and `onto_map` (`sim/gate/orders.rs`);
    - `testing/commands.rs` and `testing/invariants.rs`.
  - **Behaviour (OR2's):** `check_order` (`sim/gate/orders.rs`), and `start` and the run (`orders/run.rs`).
  - **The client** (`crates/game/src/command_ui/`, 7 matches): not this phase.
- **The precedent:** `kind_registry!` (`defs.rs`) generates `ObjectKind` and `kind.def()` from one row per kind.

## Goal
1. **The registry:** an `order_registry!` macro, invoked once in a new `crates/sim/src/orders/registry.rs`, with one row per kind. It generates:
   - **`OrderKind`:** the same variants, in the same order, with the same serde form, so that existing replays and goldens load unchanged. A struct variant may become a one-field variant holding a struct, since its JSON stays the same.
   - **`OrderKind::spec(self) -> &'static OrderSpec`:** the kind's facts, written in its row. These are its name, its hash tag, its payload's shape, and the answers the fact matches above compute: whether it walks to its point, outlives its target by knowledge, is allowed while tethered, moves a deployed vehicle, and so on. Choose the fields from what those matches ask, and keep them plain data.
   - **Payload accessors,** where they help: the target, the point, the point clamped onto the map.
2. **Replace the fact matches** listed above with `spec()` and the accessors. Where a match computes something per kind that isn't a fact, keep it, and say why in your report.
3. **The hash:** each kind keeps its tag number and writes the same bytes. No golden is re-blessed.
4. **The doc:** a short section "Adding an order kind" in `docs/architecture/behaviours.md`:
   - the row, the order's module, and the client's arms;
   - the hash tag: always the next free number, never reused.

## Tests
- **Count first:** before you change anything, count the tests that pass. The same tests pass after, and no test changes beyond a renamed function.
- **In `registry.rs`:** every kind's tag is unique, and one value per kind survives a JSON round trip.
- **The goldens** pass unchanged: `cargo test --workspace --test sim -- golden`.
- **The full gate,** green.

## Don't
- Don't change any order's behaviour.
- Don't move `check_order`'s behaviour arms, `start` or the run: OR2 does.
- Don't change the client beyond what a renamed sim function needs.
- Don't edit anything under `artifacts/`.

## Report
At most 8 lines:
- the registry's shape, with one row as an example, and `OrderSpec`'s fields;
- the matches you replaced, and any you kept, with why;
- the tests, and the gate's result;
- for OR2: how `check`, `start` and the run could dispatch through the registry, from what you saw.
