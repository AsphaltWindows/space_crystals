# Task E8a-1: the Transporter, the unit (design change 0536)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. **An earlier agent (E8a) read the code and wrote the plan below: follow it, and read only the lines it names** (the client's files are large: read them by line ranges, never whole). Keep tool output short (head, grep, cut, `-q`).

## Your starting point
Your worktree starts at origin/master. E8a's draft def is finished but not registered or compiled: `cp /home/iv/dev/space_crystals/.claude/worktrees/agent-abc3d2728182704eb/crates/sim/src/defs/colonists/units/transporter.rs crates/sim/src/defs/colonists/units/` (the `TRANSPORTER` def, its `RECIPE`: 125 Space Crystals, 400 frames, requires a Relay Array, and a unit test).

## The design
- `factions/colonists/units/transporter.md` (43 lines): its placeholder stats, Energy and ObjectInterfaceState.
- The change entry `artifacts/designer/changes/0536-transporter.md`: its Verification's training, energy and Transport items are your sim tests' acceptance.
- **Not this phase:** the targeting of the Transport's clicks (E8a-2), the minimap pick, the shimmer, the arrival's effect and the golden (E8b).

## Goal (the plan; paths under `crates/`)
1. **The registry:** `pub(crate) mod transporter;` in `sim/src/defs/colonists/units.rs`; `Transporter => colonists::units::transporter::TRANSPORTER,` last in `kind_registry!` (`sim/src/defs.rs`, after Lancer, about line 327).
2. **The recipe:** `crate::defs::colonists::units::transporter::RECIPE` appended to the Robo Portal's recipes (`sim/src/defs/colonists/structures/robo_portal.rs`) and to its test's expected list (about line 85).
3. **`Planned::Transporter` removed** (`game/src/command_ui/interface/templates/planned.rs`): the variant, its arms in `name`, `label` and `is_unit`, its entry in `ALL` (which becomes `[Planned; 9]`); `templates/colonists/robo_portal.rs` drops `planned: &[(2, Planned::Transporter)]`; tests: `interface/tests/gathering.rs` (about lines 85 and 108) drops the Robo Portal's case, and `interface/tests.rs:457` expects `robo[2] = Some(Train(ObjectKind::Transporter))`.
4. **The panel's F:**
   - `PanelCommand::CastOn(OnUnitEffect)` (`game/src/command_ui/interface/commands.rs:37`); its row in `commands/table.rs`: `.target().queues()`, `Gives::Nothing` (in E8a-2 the click builds the command); its label "Transport", within `names.rs`'s length limit.
   - `templates/parts.rs`: `fn casts_on(kind, grid)` beside `casts` (line 112), reading `unit.spells` through `SpellDef::on_unit` and putting `OnUnitEffect::Transport` in F; called where `mirage` and `casts` are.
   - Greyed F: a branch in `interface/conditions/probes.rs::refusal`: `Reject::NotEnoughEnergy` when no recipient has `spell.needs()` energy (`sc_sim::energy::has`), as `SpellDef::needs` documents.
   - **In this phase F only starts the targeting:** `resolution.rs::target_resolution` (line 465) resolves `CastOn(_)` to nothing yet, so a click is an invalid target click and right-click or Escape cancels; E8a-2 resolves it. Any other exhaustive match gets the least arm that compiles.
   - The rest as the design's ObjectInterfaceState: Q Move, E Hold Position, S Patrol, X Stop, no attack commands; right-click Move (Follow on a unit). Whatever the Observer's panel shows for W, the Transporter's shows the same.
5. **The client kind** `game/src/kinds/colonists/transporter.rs`: a copy of `observer.rs` (Round, tagged, `PanelTemplate { without_attacks: true, ..PanelTemplate::of(InterfaceTemplate::BasicCombatUnit) }`), its body larger than the Observer's (48x48), drawn raised as aircraft are; label "TP" (no kind uses it); its arm in `kinds::of`. Check that its energy bar and the InfoPanel's energy line show (they read `def.energy`).
6. **The computer players** (`crates/ai`): only what no longer compiles.

## Tests
- **The sim:** `sim/tests/transporter.rs`, with its `mod` line in `sim/tests/sim_gdo_colonists.rs`. Copy `sim/tests/observer.rs`'s `field()`, `portal(relay)` and `train()` (`TestSim::at`, `run_until`, `sim().validate`); for the casts, the helpers of `sim/src/sim/transport/tests.rs` (`cast_by`; energy through `sc_sim::energy::of`; `SimEvent::Transported`). Cover:
  - trained at the Robo Portal's E only once a Relay Array stands, for 125 and 400 frames, 2 Beacon Capacity;
  - its energy: 200, 50 at the start, 0.75 a second;
  - 0536's items with the real Transporter: a Drone for 25, frozen 16 ticks and arriving beside it below; a target costing 50 refused at 40 energy; two Transporters transporting each other.
- **The client** (beside the panel tests in `game/src/command_ui/interface/tests/`, or in `game/tests/commands/portals.rs` where the Observer's training is): the Robo Portal's E greyed "Requires a Relay Array" without one and live with one; the Transporter's F starting the targeting.
- **Generated files:** the panel snapshot (`SC_BLESS=1 cargo test -q -p space_crystals --lib -- every_kinds_panel_matches_the_snapshot`; only the Robo Portal's E and the new Transporter's panel may change) and the controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`).
- **The docs:** `docs/architecture/sim-scenarios-and-tests-factions.md` (the Colonists' part) and `docs/playtest/m3.md` (wherever the planned Transporter is listed as greyed).

## Checks
- **While you work:** `cargo test -p sc_sim --test sim_gdo_colonists transporter` and `cargo test -p space_crystals --lib`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end (no golden may move);
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep and the perf A/Bs. One cargo command at a time.

## Running beside you
- **M6a** (Overcharge) is being merged: it renames `OnUnitDef::delay` to `time`. Keep `delay` as your worktree has it: the Director renames it at the merge.
- **M6b** (the Regeneration Field) may start in the sim: `defs/spells.rs`, `command.rs`, `shields.rs`, `energy.rs`, `sim/modes.rs`. Keep out of those, but for the least arm an exhaustive match needs.

## Commits
- **One commit:** `E8a-1: the Transporter (0536)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once a Transporter trains. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design:** don't change its numbers or the Transport's rules (the sim's mechanic is done).
- **Goldens:** don't re-bless any. **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or any other worktree (copying the draft from E8a's is the one read), or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 7 lines: the def, recipe and registry; the panel and the Planned removal; the client kind; the tests; the generated files and docs; the checks and anything left; what E8a-2 (the targeting) should know.
