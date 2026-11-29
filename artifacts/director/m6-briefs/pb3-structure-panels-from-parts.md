# Task PB3: The structures' panels from their parts too

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **This is a refactor of the client's command panel (`crates/game/src/command_ui/interface/` and `crates/game/src/kinds/`): no behaviour change. Your budget is 50 tool calls, a hard limit.**

## Why
The previous phase built every unit's panel from its def's parts, and the template variants went from 23 to 15. Thirteen structure variants keep grids of their own. Five of them hold only one or two commands that a part could bring: EgressNode, Garrison, RadarStation, ExtractionFacility and DefenseSystem. The variants that stay don't yet say why.

## Where things stand
- **The parts:** `command_ui/interface/templates/parts.rs` has one function per def part, and `PARTS` lists them in the order they apply. A later part's command takes a slot that an earlier one filled.
- **A panel:** `templates::grid` takes the base grid (`InterfaceTemplate`), then each part's commands, then the kind module's exceptions (`PanelTemplate::slots`, `menus`, `names`).
- **The variants:**
  - **the bases:** `BasicCombatUnit` and `Unit`;
  - **the structures:** Production, PoolProducer, Altar, DeploymentCenter, ExtractionFacility, DefenseSystem, Beacon, EgressNode, Tunnel, Garrison, Temple, Shrine and RadarStation.
- **The net:**
  - the snapshot test, `cargo test --workspace --lib -- snapshot::`. It pins each kind's DefaultState, its menus one level deep, the commands it offers and its ground right-click.
  - the previous phase's QA script, which takes shots of lone objects' panels: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/pb2/qa.sh`. Copy it to your own directory, then change its worktree path and its list of kinds.

## Goal
1. **Fold the five:** EgressNode, Garrison, RadarStation, ExtractionFacility and DefenseSystem.
   - **The shape:** a base, the parts' commands, and the kind module's exceptions.
   - **A structure base:** add one if the units' bases don't fit.
   - **The parts read the sim's defs:** where the sim's def has the part, such as a garrison's hold, a scan or a plate to build, the client's part reads it.
2. **Any other variant** that folds as simply: fold it too.
3. **Each variant left:** its doc says in one sentence why its panel is its own, such as a menu of stages or a layout of its own, with its design citation.
4. **The docs:** update `docs/architecture/client-architecture-command-ui.md` and `docs/architecture/adding-a-unit-or-structure.md` where they name the variants.

## Tests
- **Count first:** before you change anything, run `cargo test --workspace --no-fail-fast` and keep the counts of passed and ignored tests. The same tests pass after; a test may change only where it names a variant you removed.
- **The snapshot:** unchanged, without a bless. Where a change reaches something the snapshot doesn't pin, extend the snapshot first, blessed against the code as it is (`SC_BLESS=1`), and commit that.
- **QA shots** of the five structures, before and after: byte-identical.
- **The full gate,** green.

## Don't
- **No behaviour change:** the same commands in the same slots, with the same names, availability and clicks.
- Don't change `command_ui/indicators.rs`, `command_ui/resolution/pointer.rs` or `command_ui/systems/outbox.rs`: another phase works there beside you.
- Don't change the sim or the AI. Don't edit anything under `artifacts/`.

## Report
At most 6 lines:
- the variants folded, and the base and parts they use now;
- the variants left, each with its reason in a few words;
- the snapshot, the QA shots, and the gate's result.
