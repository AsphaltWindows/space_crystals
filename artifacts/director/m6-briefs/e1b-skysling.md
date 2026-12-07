# Task E1b: the Skysling, the Colonists' anti-air defence (design changes 0526, 0528)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, budget and handoff apply. **This is an entity phase**: you assemble a structure from what exists; no new mechanic. **Your budget is 60 tool calls, a hard limit.**

## The design
- **The structure:** `factions/colonists/structures/skysling.md` (21 lines, all of it): its TechPrerequisite, its AttackAttributes and its placeholder stats (cite the heading above them: the design-citation test checks headings).
- **The change entry** `artifacts/designer/changes/0528-skysling.md`: its Verification is your acceptance.
- `factions/colonists/economy.md > Warp In` (`> Constructs List`) and `factions/colonists/structures/README.md > Tech Model` (defensive structures are the exception: the Skysling needs an Exophysics Engine).
- **Multi-hit attacks:** `systems/mechanics/multi_hit_attacks.md` (as built: `AttackAttrs::hit_count`, `hit_interval`).

## As built
- **How to add a structure:** `docs/architecture/adding-a-unit-or-structure.md` (read it whole). Append `Skysling` at the end of `kind_registry!` (`crates/sim/src/defs.rs`).
- **Models to copy:** the GDO Missile Turret (`crates/sim/src/defs/gdo/structures/missile_turret.rs`: a structure firing homing missiles, its client kind and how its shots are drawn) and the Slinger (Missile)'s salvo (`MISSILE_SALVO` in `crates/sim/src/defs/colonists/units/slinger_missile.rs`: HeadDisjointed, air only, a multi-hit attack). A plain Colonists building warped in from the Beacon: the Exophysics Engine (`defs/colonists/structures/exophysics_engine.rs` and `crates/game/src/kinds/colonists/exophysics_engine.rs`).
- **The Beacon's Warp In list:** `crates/sim/src/defs/colonists/structures/beacon.rs` (`warp_in`): a `Recipe`'s `requires` lists the kinds that must stand (as the Bio Portal's Slinger recipe does). The list's comment still says "the three buildings": make it true. Its client menu: `crates/game/src/command_ui/interface/templates/colonists/beacon.rs`, whose Warp In (Advanced) shows the Skysling as a greyed `Planned` entry (`templates/planned.rs`).
- **Generated files:** the panel snapshot (`crates/game/src/command_ui/interface/tests/panels.snapshot.txt`, re-blessed with `SC_BLESS=1`) and the controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`).

## Goal
1. **The def,** `crates/sim/src/defs/colonists/structures/skysling.rs`: Size 2x2, SymmetryType AAAA, MaxHP, MaxShields, armour, SightRange, Groupable true, as the design's placeholder stats give; warped in from the Beacon for 150 Space Crystals over 400 frames, its HP and Shields rising as other Colonists buildings' do, only once its owner has an Exophysics Engine.
2. **Its attack:** five homing missiles a cycle at one aircraft, 2 frames apart (Aim 2, Firing 10, Cooldown 2, Reload 18), 8 damage each, Range 7, ProjectileSpeed 18, air only; targeting as the Laser Turret's (the nearest; it keeps its target).
3. **The Beacon's Warp In (Advanced):** the Skysling's `Planned` entry goes and its real entry comes, greyed with its requirement until an Exophysics Engine stands, as the Bio Portal's Slinger button is. The Plasma Turret stays planned.
4. **Its client kind:** a placeholder look like the other Colonists buildings', label `SK` (its `Planned` entry's), its missiles drawn as the Missile Turret's are. Its panel has no commands beyond selection.
5. **The computer players** (`crates/ai`): only what no longer compiles.

## Tests
- **The sim** (a test file of your own under `crates/sim/tests/`, in the program that holds the Colonists' tests; the Slinger's `tests/slinger.rs` is the nearest model): the Warp In is refused without an Exophysics Engine and goes through with one; a finished Skysling's stats; 0528's Verification: five missiles 2 frames apart, every 32 frames, at the nearest aircraft within 7 grid units, 8 each before armour; it ignores ground units.
- **The client:** the Warp In (Advanced) menu's Skysling greyed without an Engine and live with one; a selected Skysling shows an empty command panel.
- **One golden,** `colonists_skysling`, with the other Colonists goldens: a Beacon warps in an Exophysics Engine, then a Skysling, which shoots down an enemy aircraft. No other golden may move.
- **QA shots** at 720p (`docs/architecture/qa-mode.md`; units spawn at a world `Point`, buildings at a `Tile`): the Warp In (Advanced) menu with and without an Engine; a Skysling's salvo in flight at an aircraft. Look at each PNG yourself; give their paths in your report.
- **The docs:** `docs/architecture/sim-scenarios-and-tests-factions.md` (the Colonists' part), the regenerated controls doc, the panel snapshot, and the player's guide where it lists what is greyed (`docs/playtest/m3.md`, grep `Skysling`).

## Checks
- **While you work:** the program with your sim tests, and `cargo test --workspace --test game`.
- **At the end, once each** (by about 45 of your calls):
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time.

## Running beside you
- **M4** (the damage ramp) and **M5a** (targeted unit casts) are finishing in `crates/sim/src/combat*`, `defs/units/attack.rs`, `ruleset/check.rs`, `defs/spells.rs`, `command.rs`, `orders*`, `sim/gate*`, `sim/cast_on*`. Keep out of those.

## Commits
- **One commit:** `E1b: the Skysling (0526, 0528)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the Skysling warps in, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **The design:** don't change its numbers. Leave the Plasma Turret and the refineries planned.
- **Goldens:** re-bless none but your new one.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 7 lines: the def, its kind's place and its recipe; the attack; the Warp In menu; the client kind; the tests and the golden; the shots' paths and what they show; the checks and anything left.
