# Task M6b-2: finish the Regeneration Field and 0555's Overcharge change: build, fix, test, document, gate

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs: what you need is below. Keep tool output short (head, grep, cut, `-q`), and read files by the lines you need.

## Your starting point
Your worktree starts at origin/master (ffc44b80). Bring in the work: `git merge --ff-only worktree-agent-aa7d48994f7d9178e`, two commits **never compiled** (their author ran out of context before the first build finished):
- `40adead7` **M6a-3 (0555)**: `overcharge::holds` (`crates/sim/src/overcharge.rs`) takes only units with Shields; in `crates/sim/src/sim/overcharge/tests.rs`, `a_drone_deploying_into_a_beacon_loses_it` (rewritten) and `a_unit_converting_its_weapon_keeps_it` (new: a Rifle Legionnaire converting by `Ability::Convert`; its wear-off tick may need adjusting). `Sim::change_kind` needed no change: its capabilities' loop drops the buffs before the `overcharge::raise` clamp; the Drone test confirms it.
- `c74e96b4` **M6b WIP**, all in `crates/sim/src`:
  - `SpellDef::Field(RegenFieldDef { drain, needs, radius, factor })` and `SpellDef::field()` (`defs/spells.rs`; `defs::FieldDef` is the ground fields' name);
  - `Ability::Field { on }` (`command.rs`), gated in `sim/gate/orders.rs::check_ability` by `check_spell` (`Reject::NotEnoughEnergy` below `needs`; `LacksAbility` without a field), applied by `sim/modes.rs::use_ability` through `regeneration_field::switch`;
  - `regeneration_field.rs` (read its module docs first): `Object::regeneration_field: bool` (`object.rs`), `FieldCapability` (hash tag 42), saved and hashed only while on, off on a change into a kind without a field; Q0240's one place, `ENERGY_REGENERATES_WHILE_ON`;
  - the drain in `energy::step` through `energy::drain` (`energy.rs`), right after the object's regeneration, switching the field off when the energy is empty;
  - the aura in `shields::step` (`shields.rs`): `Fields::on(objects)` once a tick; none on, the old `regenerate` path; else `regenerate_by` with the highest factor of the owner's fields covering the object's centre;
  - `ruleset/check.rs`'s refusals; the tests in `regeneration_field/tests.rs` (a Drone `TestDef` caster; Rifle Legionnaires given 40 Shields and no attack).
- Its brief, for what it was to build and test: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6b-regeneration-field.md` (read its "First: design change 0555", Goal and Tests).
- The design: `factions/colonists/units/shield_battery.md > Regeneration Field` and `> Overcharge` (Through a transformation); `artifacts/designer/changes/0538-shield-battery.md` (its Regeneration Field item) and `0555-overcharge-through-transformation.md`.

## Goal
1. **Build** (`cargo build --workspace --all-targets`) and fix what doesn't compile. Its author expects `unit.second_attack` in the tests (maybe not a `UnitDef` field) and the client's exhaustive matches over `Ability` and `SpellDef` in `crates/game` (give `Field` the least arm; no button and no look: the Shield Battery's phase, E11, adds them).
2. **The tests:** `cargo test -p sc_sim --lib -- overcharge regeneration_field shields energy tank`; fix their timing and positions, and the code where a test shows a real bug (say which in your report). Every case of the WIP brief's Tests must be covered and green.
3. **The docs:** `docs/architecture/combat.md`, beside the Overcharge's entry: the Shields' regeneration under a field, and the Overcharge's line on transformations per 0555; `crate::energy`'s module docs (its spending now includes the field's drain).
4. **Two commits at the end,** in this order: `M6a-3: Overcharge ends when its unit becomes a building (0555)` (only `crates/sim/src/overcharge.rs` and `crates/sim/src/sim/overcharge/tests.rs`, plus the docs' 0555 line if you like) and `M6b: the Regeneration Field (0538)` (the rest). To rebuild them: `git reset --soft ffc44b80`, then `git commit -m "<M6a-3 message>" -- <its files>`, then `git commit -am "<M6b message>"`. Each message has a body of a few lines and ends with:
   Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
   Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Checks
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end (no golden may move: one that does is a finding, report it, don't re-bless);
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs. One cargo command at a time.

## Running beside you
- **E8a-1** (the Transporter unit): `defs/colonists/units/transporter.rs`, `kind_registry!`, the Robo Portal's recipes, the client's `command_ui/interface/` (`PanelCommand::CastOn`, `templates/parts.rs`, `conditions/probes.rs`), `kinds/colonists/`, the panel snapshot, the controls doc, `sim/tests/transporter.rs`. Keep out of those, but for the least arm an exhaustive match needs.

## Don't
- **The design:** don't change its rules or numbers. Don't build the Shield Battery, its panel, its look or its Stasis Shield.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: what didn't compile and how you fixed it; the tests (and any real bug, with its fix); the docs; the two commits; the checks and anything left; the handoff for E11 (the Battery's def, the D button, the look's reads).
