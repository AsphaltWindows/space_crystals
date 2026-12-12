# Task M8-6a1: the Psion's spells in its def, and its R, F and D buttons (design changes 0566, 0567, 0573)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. **The panel's files are long and heavily documented: an agent before you spent its whole context reading them. Below is its map: go straight to the lines it names (`sed -n 'A,Bp'`, 40 lines at most at a time), never a whole file, and write code early.** **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.** If the context message comes before the tests have run, hand off with everything written and compiling.

## Your first command
FIRST_COMMAND

## The design
`factions/colonists/units/psion.md`: `> Abilities` (Ability Cooldowns, no energy; **Groupable false**: one press, one caster), and its placeholder lines (Disable: R, range 5 GU, 80 frames, leash 8 GU, cooldown 320; Phase Anchor: F then a left-click on a point, 16 SU a frame, max 8 GU, cooldown 240; Phase Shift: F again while the anchor flies, the F button **becomes** Phase Shift; Preserve: D, 48 frames of stasis, cooldown 480; its ObjectInterfaceState: BasicCombatUnitInterfaceState (Q Move, E Hold Position, A Attack, S Patrol, X Stop; no W, no D Attack Ground) plus R, F, D; right-click as a combat unit).

## The map (from the agent before you; line numbers on master as of its reading)
1. **The def** (`crates/sim/src/defs/colonists/units/psion.rs`; spells in `UnitDef::spells`): Disable `SpellDef::OnUnit(OnUnitDef { effect: Disable, cost: CastCost::Free, range: Some(5.0), targets: CastTargets::Enemy, time: 80, amount: 0.0, cooldown: 320, bases: [Wheeled, Tracked, Hover, Mech, DrillUnit], leash: Some(8.0), queueable: false })` (its model: `crates/sim/src/disable/tests.rs:72`); Phase Anchor `SpellDef::Anchor(AnchorDef { speed: 16.0, max_distance: 8.0, cost: Free, cooldown: 240 })`; Preserve `SpellDef::OnSelf(OnSelfDef { effect: OnSelfEffect::Stasis, cost: Free, time: 48, cooldown: 480 })`. `ruleset/check.rs:158-196` already checks them; update the module doc's "Not built" line and the def's own test.
2. **The panel's parts** (`command_ui/interface/templates/parts.rs`): add `(OnUnitEffect::Disable, R)` to `casts_on`; new parts for the anchor (F) and the cast on itself (D). Check that a HeavyInfantry with a melee attack's base grid gives no W and no D Attack Ground.
3. **New `PanelCommand`s** (`command_ui/interface/commands.rs`, their rows in `commands/table.rs`): `PhaseAnchor` (`.target()`, not queueing, `Later`; its point resolved as `Cast`'s in `command_ui/resolution.rs:487`, giving `Ability::PhaseAnchor { at }`); `PhaseShift` (`Ability::PhaseShift`); `CastSelf(OnSelfEffect)` (`Ability::CastSelf { spell }`); all three `.instance()`. **Labels are 6 characters at most** (the `every_label…` test in `hud/command_panel.rs`); "Disable" (7) and "Preserve" (8) need short labels: follow how the panel already shortens long names (grep its labels), keep them recognisable, and list them in your report.
4. **Shift on a cast that can't be queued:** the `CastOn` row always `.queues()`, and `command_ui/interface/systems.rs:277` sends a queued `OrderKind::CastOn` on a Shift-click, which the sim refuses for the Disable (`NotQueueable`). Make the row's queueing and that click follow the def's `queueable`, so a Shift-click casts at once, as the sim does for `CastSelf` and `PhaseAnchor`.
5. **The F swap:** `Conditions::key` (`command_ui/interface/conditions.rs:490`) is the model (the Field swaps its key the same way): a `Conditions` field set from `sim.anchor_of(id).is_some()` for the PhaseAnchor recipient (ungroupable: one instance per ActiveGroup; `recipients`, `panel.rs:471`), mapping F's PhaseAnchor to PhaseShift (its label and command) while the anchor flies.
6. **Greyed** (`command_ui/interface/conditions/probes.rs`): PhaseShift and CastSelf go through the generic `Command::Ability` probe; PhaseAnchor can probe with any point (`check_anchor` doesn't read it). Extend `cast_on_refusal` with `sc_sim::acts::can_act` (InStasis if `stasis::holds`, Disabled if `disable::holds`, as the gate does in `sim/gate/orders.rs:618`) and the cooldown (`sc_sim::ability_cooldown::left`, giving `CoolingDown`), beside its energy check.

**Not yours** (M8-6a2, after you): a cooldown's time left drawn on its button, and the refusal texts.

## Tests
`command_ui/interface/tests/psion.rs`, modelled on `tests/shield_battery.rs`, with a Psion selected:
- the panel lays out Q, E, A, S, X, R, F, D and nothing else;
- R then a click on an enemy tank gives the Disable's command; on infantry or an own vehicle, an invalid target; a Shift-click casts at once;
- F then a click on a point gives `Ability::PhaseAnchor { at }`; while the anchor flies, F is Phase Shift and gives `Ability::PhaseShift`; after it lands, F is Phase Anchor again;
- D gives the Preserve cast; in stasis or disabled, R, F and D are greyed; cooling down, greyed;
- one game test (where the client's game tests are) that presses R, F, F and D through the sim and sees `Disabled`, `AnchorLaunched`, `PhaseShifted` and the stasis;
- regenerate the panel snapshot (`interface/tests/panels.snapshot.txt`, as its test says) and the controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`; then revert `docs/playtest/placeholders.md` if it changed);
- **The docs:** where the panel's commands are described (grep `docs/architecture` for `CastOn`): R, F and its swap, D.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals data::` and the client's tuning test program.

## Running beside you
- **M9-R3b** (the replay viewer: `crates/game/src/front_end*`, `replay*`, `hud/outcome.rs`, `hud/results.rs`). Keep out of those.

## Commit
One commit, `M8-6a1: the Psion's spells in its def, and its R, F and D buttons (0566, 0567, 0573)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The cooldown drawn on buttons and the refusal texts** (M8-6a2), **the looks** (M8-6b), **QA shots and the Psion's golden** (M8-7), **the AI**.
- **The sim's mechanics:** change none; the def gets data only.
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the def; R, F (the swap), D and their labels; Shift on the Disable; greyed; the tests and checks; anything left. Then **Handoff**, at most 5 lines, for M8-6a2 (where a slot's cooldown should come from and be drawn; which refusals have no text yet).
