# Task PB1: The panels' snapshot, and each panel command's facts in one place

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **This is a refactor of the client's command panel (`crates/game/src/command_ui/interface/`): no behaviour change. Your budget is 60 tool calls, a hard limit.**

## Why
The next phase (PB2) builds each kind's panel from its def's parts instead of a hand-written template. Before that, two things are needed:
- **A net:** a test that pins every kind's panel, so that PB2 can prove it changed nothing.
- **One place per command:** each fact about a `PanelCommand` is a match of its own (`artifacts/director/x4-mechanics-audit.md > 3. Hubs`, "A new order kind", its "With a button" bullet; read only that bullet). A new command edits all of them.

## Where things stand
- **The commands:** `PanelCommand` (`interface/commands.rs`), 63 variants. Their facts are matched in `interface/commands/names.rs` (the name shown, and the name a QA script gives) and `interface/commands/flow.rs` (what a press does: a state change, a command, a target to await). Find any other match on the command that states a fact about it: `grep -rn 'PanelCommand::Move' crates/game/src`.
- **The templates:** `interface/templates.rs` (`InterfaceTemplate`, `PanelTemplate`, `basic_combat_unit_grid`) and its modules by faction. Each kind names its template in its module under `crates/game/src/kinds/` (`ClientKind::template`).
- **The panel tests:** one file per kind with a panel, in `interface/tests/`, plus `crates/game/tests/commands/`.
- **The precedent for a table:** `kind_registry!` (`crates/sim/src/defs.rs`), one row per kind.

## Goal
1. **The snapshot test**, written first, against the code as it is:
   - **What it records:** for each kind in the client's registry, a lone complete object of that kind owned by player 1 in a bare game: its DefaultState grid, slot by slot, with the command, the name shown and whether it is available; then the grid of each menu that one of its commands opens, one level deep.
   - **Where:** a test beside the panel tests (`interface/tests/`) or under `crates/game/tests/`, whichever reaches the panel code without widening its visibility much; the text file it compares beside it. `SC_BLESS=1` writes the file, as for the goldens (`crates/game/tests/replay.rs`). Make it readable, so that a reviewer sees a change in the diff.
   - Commit it, green, before step 2.
2. **The commands' facts in one table:** one row per `PanelCommand`, holding the facts that the matches hold today (its names, its flow, and any other you find). The matches go, replaced by lookups. A variant with a field keeps one row.
3. **The doc:** in `docs/architecture/client-architecture-command-ui.md`, a short section "Adding a panel command": the row, and the snapshot to bless.

## Tests
- **Count first:** before you change anything, run `cargo test --workspace --no-fail-fast` and keep the counts of passed and ignored tests. The same tests pass after, unchanged, beside the new snapshot test.
- **The snapshot** is unchanged by step 2.
- **The full gate,** green.

## Don't
- Don't change any panel: the same commands in the same slots, with the same names, availability and clicks.
- Don't change the templates' structure: that is PB2's.
- Don't change `command_ui/indicators.rs`, `command_ui/resolution/pointer.rs` or `command_ui/systems/outbox.rs`: a later phase moves their order arms to the sim's order registry.
- Don't change the sim or the AI. Don't edit anything under `artifacts/`.

## Report
At most 6 lines:
- the snapshot test: its file, how many kinds and menus it holds;
- the table: its form, and the matches it replaced;
- the tests, and the gate's result;
- for PB2: anything in the templates that the snapshot doesn't pin.
