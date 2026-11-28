# Task PB2: Each kind's panel built from its def's parts

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **This is a refactor of the client's command panel (`crates/game/src/command_ui/` and `crates/game/src/kinds/`): no behaviour change. Your budget is 100 tool calls, a hard limit.**

## Why
- **A unit with a panel of its own** needs a template variant (`InterfaceTemplate`, 23 today), its grid, and its arms in the conditions and the click resolution (`artifacts/director/x4-mechanics-audit.md > 3. Hubs`, its "A new Ability" and "A new unit type" bullets; read only those).
- **Most of a template restates the unit's def:** the Pilgrim's panel is Move, Hold and Stop from its glider movement, F from its Docked hold and R from its Paradrop.
- **The aim:** each def part brings its own commands, and a kind's panel is composed from its def. A kind's module lists only where its design differs.

## Where things stand
- **The templates:** `command_ui/interface/templates.rs` (`InterfaceTemplate`, `PanelTemplate`, `BASIC_COMBAT_UNIT_GRID`, `basic_combat_unit_grid`) and its modules by faction (`templates/{gdo,colonists,syndicate,cults}`), about 2,000 lines in 48 files. Each kind names its `PanelTemplate` in its module under `crates/game/src/kinds/`; 18 use the BasicCombatUnit's.
- **The menus:** `templates/state.rs` (`state_grid`, `menu_grid`: the build and construct menus), `templates/production.rs` (`production_grid`), `templates/site.rs`, `templates/planned.rs`, `templates/offers.rs`.
- **Availability:** `interface/conditions.rs` and `interface/conditions/modes.rs`.
- **Clicks:** `command_ui/resolution.rs` (right-click and AwaitingTarget, by template).
- **The commands' facts:** one row per command in `interface/commands/table.rs` (`PanelCommand::row`). The matches left in `interface/conditions.rs`, `interface/panel.rs` and `command_ui/resolution.rs` depend on the state or the target.
- **The net:** the snapshot test (`interface/tests/snapshot.rs`, its file `interface/tests/panels.snapshot.txt`) pins every kind's DefaultState and its menus one level deep, slot by slot. Run `cargo test --workspace --lib -- snapshot::` after each change; a failure names the first line that differs.
- **What the snapshot doesn't pin:**
  - a selection of several objects or of mixed kinds, and the split between common and group commands;
  - states that depend on the sim: pools, stored units, a network, a busy constructor or one holding a ready building, a toggle switched on, progress;
  - prices, the AwaitingTarget and AwaitingPlacement grids, and the AugmentStateMenu (two levels deep);
  - `PanelTemplate::names`, beyond the names the DefaultState shows.

  Where your change reaches one of these, first extend the snapshot to cover it, blessed against the code as it is (`SC_BLESS=1`) and committed, or name the panel tests that already pin it.
- **The design's rules:**
  - `systems/controls/interface.md > CommandPanel`: its Grid Layout and Standard Slot Assignments, such as Attack always in A and Z for back;
  - `systems/controls/interface.md > BasicCombatUnitInterfaceState`: the base that combat units share, with its conditional slots;
  - each kind's `ObjectInterfaceState[...]` section.

## Goal
1. **A part's commands:**
   - **The parts:** each def part that brings commands, such as a deploy, a toggle, a carrier's hold, a paradrop, a spell, an area ability, a surge, a stock purchase, production, building, repair or a landing.
   - **One declaration each:** the commands the part adds, each with its slot, condition and click resolution.
   - **The form:** a trait, a table or a function per part. Choose it from the code.
2. **A kind's panel is composed from its def:**
   - **The base:** the grid the design gives it, such as the BasicCombatUnit's for a combat unit.
   - **Then its parts' commands.**
   - **Exceptions:** the kind's module lists only where its design differs, such as a command in another slot, one left out, a name of its own or a menu of its own. Where the design gives one part different slots in two kinds, that difference is the exception.
3. **The multi-stage menus** stay behind the same interface: the build and construct menus, the eject menus, the Altar's three stages and the planned entries. Fold one into the composition only where it falls out.
4. **The template variants go** where the composition replaces them. Keep a variant only where its panel is a design of its own that the composition can't express simply, and say why in its doc.
5. **The doc:** in `docs/architecture/client-architecture-command-ui.md`, extend "Adding a panel command" with what a new unit edits: its kind module's row and its exceptions. Also say what a new part edits: its declaration. Update `docs/architecture/adding-a-unit-or-structure.md` where it names the templates.

## Tests
- **Count first:** before you change anything, run `cargo test --workspace --no-fail-fast` and keep the counts of passed and ignored tests. The same tests pass after, unchanged except a renamed function.
- **The snapshot** is unchanged, without a bless, but for what you added to it before your change.
- **The panel tests** (`command_ui/interface/tests/`) and the game tests (`crates/game/tests/commands/`) pass unchanged.
- **QA shots:** take shots of five panels before and after (`docs/architecture/qa-mode.md`): a combat unit, the Pilgrim, the Drone, the Tunnel and the Altar. They must be byte-identical.
- **The full gate,** green.

## Don't
- Don't change any panel: the same commands in the same slots, with the same names, availability and clicks.
- Don't change `command_ui/indicators.rs`, `command_ui/resolution/pointer.rs` or `command_ui/systems/outbox.rs`: a later phase moves their order arms to the sim's order registry.
- Don't change the sim or the AI. Don't edit anything under `artifacts/`.

## Report
At most 8 lines:
- the shape: how a part declares its commands, with one kind's module as an example;
- the template variants left, with why;
- the lines before and after in `command_ui/interface/` and `crates/game/src/kinds/`;
- the snapshot, the QA shots, and the gate's result.
