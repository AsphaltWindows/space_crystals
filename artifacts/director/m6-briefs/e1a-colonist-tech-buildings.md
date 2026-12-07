# Task E1a: the Colonists' six tech buildings, warped in from the Beacon (design change 0548)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, budget and handoff apply. **This is an entity phase**: you assemble buildings from what exists; no new mechanic. **Your budget is 70 tool calls, a hard limit.**

## The design
- **The change entry** `artifacts/designer/changes/0548-colonists-tech-building-placeholders.md`: its table of numbers, its Implementation impact and its Verification are your acceptance.
- **The six buildings' docs** in `factions/colonists/structures/`: `exophysics_engine.md`, `fusion_core.md`, `relay_array.md`, `navigation_spire.md`, `psionic_amplifier.md`, `structural_analyzer.md`. Each has its stats under its "Placeholder stats" paragraph (cite the heading above it: the design-citation test checks headings).
- `factions/colonists/economy.md > Warp In` (the Warp In command, odd-sized placement, `> Constructs List`) and `factions/colonists/structures/README.md > Tech Model` (no TechPrerequisites for Colonists buildings).
- The armor of buildings: grep `Building armor` in `artifacts/designer/design/systems/combat.md`.

## As built
- **How to add a structure:** `docs/architecture/adding-a-unit-or-structure.md` (80 lines; read it whole). The registry is `kind_registry!` in `crates/sim/src/defs.rs`: append the six at its end, in the order of 0548's table.
- **A plain Colonists building to copy:** the Egress Node, `crates/sim/src/defs/colonists/structures/egress_node.rs` (its def) and `crates/game/src/kinds/colonists/egress_node.rs` (its client kind).
- **The Beacon's Warp In list:** `crates/sim/src/defs/colonists/structures/beacon.rs` (`warp_in`, about line 27). Its client menu: `crates/game/src/command_ui/interface/templates/colonists/beacon.rs`, whose Warp In (Advanced) shows the tech buildings, today as greyed `Planned` entries (`templates/planned.rs`: `ExophysicsEngine`, `FusionCore`, `RelayArray`, `NavigationSpire`, `PsionicAmplifier`, `StructuralAnalyzer`).
- **Generated files:** the panel snapshot (`crates/game/src/command_ui/interface/tests/panels.snapshot.txt`, re-blessed with `SC_BLESS=1`) and the controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`).

## Goal
1. **Six defs,** one module each under `crates/sim/src/defs/colonists/structures/`, named as their design files: Size, SymmetryType AAAA, MaxHP, MaxShields, armor by the Building armor rule, SightRange, Groupable, as 0548's table gives. Each is warped in from the Beacon for its cost and WarpInTime, with HP and Shields rising as other Colonists buildings' do. Their panels have no commands beyond selection.
2. **The Beacon's Warp In (Advanced)** offers the six: their `Planned` entries go, their real entries come, in the menu's order. The remaining planned entries (the three refineries, the Skysling, the Plasma Turret, the Robo Portal's and the Bio Portal's planned units) stay as they are.
3. **Their client kinds:** placeholder looks like the other Colonists buildings', each with the label its `Planned` entry had (`EE`, `FC`, `RA`, `NS`, `PA`, `SA`), so the label test keeps them unique.
4. **Unlocks are not yours:** what each building unlocks (the Slinger, the Observer, and so on) comes with those units' phases. Don't add requirements to anything.
5. **The computer players** (`crates/ai`): only what no longer compiles.

## Tests
- **The sim** (a test file of your own under `crates/sim/tests/`, in the program that holds the Colonists' tests; check `crates/sim/Cargo.toml` and `docs/architecture/sim-scenarios-and-tests-setup.md`): from an established Beacon, each of the six warps in for its cost over its WarpInTime, its HP and Shields rising; a 3x3 one is placed as the odd-sized Warp In places; each finished one has its stats.
- **The client:** the Warp In (Advanced) menu offers the six live, and the rest as before; a selected one shows an empty command panel.
- **One golden,** `colonists_tech_buildings`, with the other Colonists goldens (grep `colonists` in `crates/sim/tests/golden/`): a Beacon warps in the six, and Drones keep gathering meanwhile. No other golden may move.
- **QA shots** at 720p: the Warp In (Advanced) menu, and a base with the six standing. Find how shots are taken with `grep -n -i 'screenshot\|qa' docs/architecture/client-architecture-placement-and-tests.md docs/architecture/qa-mode.md`. Look at each PNG yourself; give their paths in your report.
- **The docs:** `docs/architecture/sim-scenarios-and-tests-factions.md` (the Colonists' part), the regenerated controls doc and the panel snapshot.

## Checks
- **While you work:** the program with your sim tests, and `cargo test --workspace --test game`.
- **At the end, once each** (by about 50 of your calls):
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time. The first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Running beside you
**M1** works on weapon reloads in `crates/sim/src/toggle.rs`, `conversion.rs`, `combat.rs`, `combat/phases.rs` and `defs/units.rs` (`ModeToggleDef`). Keep out of those.

## Commits
- **One commit:** `E1a: the Colonists' six tech buildings (0548)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the first building warps in, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **The design:** don't change its numbers. Leave the refineries, the Skysling and the Plasma Turret planned.
- **Goldens:** re-bless none but your new one.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 7 lines: the six defs and their kinds' order; the Warp In menu; the client kinds; the tests and the golden; the shots' paths and what they show; the checks; anything left.
