# Task E3: the Heavy Portal, the Bio Portal's upgrade (design change 0549, its first stage)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, budget and handoff apply. **This is an entity phase**: you assemble a structure and its upgrade from what exists; the upgrade mechanic is built (M9). **Your budget is 60 tool calls, a hard limit.**

## The design
- **The structure:** `factions/colonists/structures/heavy_portal.md` (31 lines, all of it): its placeholder stats (cite the heading above them: the design-citation test checks headings), its exits and its panel.
- **The upgrade:** `factions/colonists/structures/README.md > Portals > Portal Upgrade Line` (`> Upgrading a portal`: V, the empty queue, paid when ordered, production stops, X refunds in full, completion, several portals selected) and `factions/colonists/structures/bio_portal.md` (its V).
- **The change entry** `artifacts/designer/changes/0549-portal-upgrade.md`: its Verification is your acceptance, but its last line (the Star Portal: a later phase).

## As built
- **How to add a structure:** `docs/architecture/adding-a-unit-or-structure.md` (read it whole). Append `HeavyPortal` at the end of `kind_registry!` (`crates/sim/src/defs.rs`).
- **The upgrade mechanic (M9):** `StructureDef::upgrade: Option<Recipe>`; `Command::Upgrade { objects, command: UpgradeCommand::{Start, Cancel} }`; its refusals (`NoUpgrade`, `Upgrading`, `QueueNotEmpty`, `NotFinished`, `NotUpgrading`, the bank's, `Requires`); `Object::stage_upgrade`, `Sim::step_upgrades`, `Sim::stage_upgrade(id)` (for a progress display); events `StageUpgradeStarted`, `StageUpgradeCompleted`, `StageUpgradeCancelled`. Its tests (`crates/sim/src/sim/stage_upgrades/tests.rs`) use stand-ins: read them for how an upgrade is driven.
- **Models to copy:** the Bio Portal (`crates/sim/src/defs/colonists/structures/bio_portal.rs`, its client kind `crates/game/src/kinds/colonists/bio_portal.rs`, its panel `crates/game/src/command_ui/interface/templates/colonists/bio_portal.rs`: the Production template with a `Planned` slot, `templates/planned.rs`). An upgrade button and an X that cancels an operation: the Syndicate Tunnel's panel (`templates/syndicate/tunnel.rs`). A progress line in the InfoPanel: `crates/game/src/hud/info_panel.rs` (`deploy_line`).
- **Generated files:** the panel snapshot (`crates/game/src/command_ui/interface/tests/panels.snapshot.txt`, `SC_BLESS=1`) and the controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`).

## Goal
1. **The def,** `crates/sim/src/defs/colonists/structures/heavy_portal.rs`: 3x3, AABB with the Bio Portal's open sides, MaxHP 350, MaxShields 25, PointArmor 1, FullArmor 9, SightRange 3, Groupable true; its units leave as the Bio Portal's do; a production building whose list is empty for now (its four vehicles are later phases), BuildQueue max 20; no Warp In recipe (the Beacon's list doesn't change); `upgrade: None` (the Star Portal is a later phase).
2. **The Bio Portal's upgrade:** `upgrade: Some(...)` to the Heavy Portal, 150 Space Crystals, 480 frames.
3. **The Bio Portal's panel:** V, Upgrade to Heavy Portal, sending `Command::Upgrade { Start }` for every selected portal; greyed with a unit queued or in production; during an upgrade, its production buttons greyed and X sending `Command::Upgrade { Cancel }` (Cancel Upgrade) in place of Cancel Production; C still sets the rally point.
4. **The progress:** a selected portal under upgrade shows its progress in the InfoPanel, as a deploy's is shown.
5. **The Heavy Portal's panel:** the Production template with Q, W, E, R as greyed `Planned` entries (the Lancer, Shield Battery, Warden, Demolisher: later phases), X, C, and V a greyed `Planned` Upgrade to Star Portal.
6. **Its client kind:** a placeholder look like the Bio Portal's, a two-letter label no other kind uses; the upgraded portal shows the new kind at once.
7. **The computer players** (`crates/ai`): only what no longer compiles.

## Tests
- **The sim** (a test file of your own under `crates/sim/tests/`, in the program that holds the Colonists' tests; `tests/skysling.rs` is a near model): 0549's Verification: V refused with a unit queued and taken with an empty queue for 150; during the upgrade, a Train refused and the portal still a Bio Portal (its HP and Shields); X: the 150 back, a Bio Portal that trains again; a Bio Portal damaged by 50 HP upgraded: after 480 frames a Heavy Portal at 300/350 HP, the same rally point and position; two portals selected, the bank paying for one: one upgrades. A finished Heavy Portal's stats; the Beacon can't warp one in; it trains nothing yet.
- **The client:** the Bio Portal's V live and greyed; its panel during an upgrade (production greyed, X Cancel Upgrade); the Heavy Portal's panel; the InfoPanel's progress line.
- **One golden,** `colonists_heavy_portal`, with the other Colonists goldens: a Bio Portal's upgrade ordered, cancelled, ordered again and completed. No other golden may move.
- **QA shots** at 720p (`docs/architecture/qa-mode.md`; units spawn at a world `Point`, buildings at a `Tile`): the Bio Portal's panel with V live (empty queue) and greyed (a unit queued); mid-upgrade (greyed production, the progress line); the Heavy Portal selected. Look at each PNG yourself; give their paths in your report.
- **The docs:** `docs/architecture/sim-scenarios-and-tests-factions.md` (the Colonists' part), the regenerated controls doc, the panel snapshot, the guides' lists of what is greyed (`docs/playtest/m3.md`).

## Checks
- **While you work:** the program with your sim tests, and `cargo test --workspace --test game`.
- **At the end, once each** (by about 47 of your calls):
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time.

## Running beside you
- **M5b** (the Transport, a cast that freezes and teleports a unit) works in `crates/sim/src/sim/cast_on.rs`, `orders/cast_on.rs`, `orders.rs`, `defs/spells.rs`, `object.rs` (a new state), `sim/holding/`, `combat/step.rs`, the movement step, `ruleset/check.rs`. Keep out of those; a portal's upgrade needs none of them.

## Commits
- **One commit:** `E3: the Heavy Portal (0549)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the upgrade completes into a Heavy Portal, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **The design:** don't change its numbers. Don't build the Lancer, the Star Portal or any unit the Heavy Portal will train.
- **Goldens:** re-bless none but your new one.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 8 lines: the def and its kind's place; the Bio Portal's upgrade; the panels (V, X, the greyed production); the progress line; the client kind; the tests and the golden; the shots' paths and what they show; the checks and anything left.
