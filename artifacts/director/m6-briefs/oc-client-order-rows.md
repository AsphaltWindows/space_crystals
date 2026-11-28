# Task OC: The client's order arms from one row per order kind

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **This is a refactor of the client's order handling (`crates/game/src/command_ui/`): no behaviour change. Your budget is 50 tool calls, a hard limit.**

## Why
In the sim, a new order kind is now its row in the registry and its module's `impl Steps`. The client still matches on every kind in four places, so a new kind also edits each of them (`artifacts/director/x4-mechanics-audit.md > 3. Hubs`, "A new order kind", its "In the client" bullet; read only that bullet). The aim: one client row per kind.

## Where things stand
- **The sim's registry:**
  - `crates/sim/src/orders/registry.rs`: `OrderKind::spec()` with its `OrderSpec`, and the payload accessors `target()` and `point()`;
  - `docs/architecture/behaviours.md > Adding an order kind`.
- **The client's matches:** `grep -n 'OrderKind::Thrust' crates/game/src` finds them, since each names every kind:
  - `command_ui/indicators.rs`, two: the indicator a kind's order draws;
  - `command_ui/resolution/pointer.rs`, one: what the pointer shows for it;
  - `command_ui/systems/outbox.rs`, one: what the client checks before it sends the order.
- **The precedent:** the panel commands' table (`command_ui/interface/commands/table.rs`), one `Row` per command, read through lookups.

## Goal
1. **One client row per `OrderKind`,** in one place, holding the facts these four matches hold, read through lookups.
   - **No repeats:** a fact the sim's `OrderSpec` or its accessors already give (whether a kind targets an object or a point) is read from there, not repeated in the row.
2. **The four matches go.** A match that depends on more than the kind may stay, if it ends in a wildcard, so that a new kind doesn't edit it.
3. **The doc:** in `docs/architecture/behaviours.md > Adding an order kind` and `docs/architecture/client-architecture-command-ui.md`, a new kind edits its sim row, its `impl Steps` and its client row.

## Tests
- **Count first:** before you change anything, run `cargo test --workspace --no-fail-fast` and keep the counts of passed and ignored tests. The same tests pass after, unchanged.
- **The panels' snapshot** passes unchanged: `cargo test --workspace --lib -- snapshot::`.
- **A new test:** every order kind has a client row, checked over the registry's kinds.
- **The full gate,** green.

## Don't
- **No behaviour change:** the same indicators, pointers and checks for every order.
- Don't change the sim, beyond making `pub` an item of the registry that the client needs.
- Don't change the panel code in `command_ui/interface/` or `crates/game/src/kinds/`: PB2 refactors it beside you.
- Don't change the AI. Don't edit anything under `artifacts/`.

## Report
At most 6 lines:
- the row's form, with one kind as an example;
- the matches over every kind left in the client, with why;
- the tests, and the gate's result.
