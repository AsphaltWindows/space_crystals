# Task M8-6a: the Psion's abilities: its def's spells and its R, F and D buttons (design changes 0566, 0567, 0573)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.** If the context message comes before the tests have run, hand off with everything written and compiling: a finisher runs the tests and checks.

## Your first command
Your worktree starts at origin/master. M8-5b (Phase Shift: `Ability::PhaseShift`, `Reject::NoAnchor`, `SimEvent::PhaseShifted`) is being gated: bring in its commit first, seed your build cache, and build, in the background:
`git cherry-pick 684e7a1e && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a59fb8bed2e19345f/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design
- `factions/colonists/units/psion.md`: `> Abilities` (all use Ability Cooldowns; **Groupable false**: abilities used one Psion at a time), `> Disable`, `> Phase Anchor and Phase Shift`, `> Preserve`, and its placeholder lines (Disable: R, cast range 5 GU, 80 frames, leash 8 GU, cooldown 320; Phase Anchor: F then a left-click on a point, 16 SU a frame, max 8 GU, cooldown 240; Phase Shift: F again while the anchor flies, the F button becoming Phase Shift; Preserve: D, 48 frames of stasis, cooldown 480; its ObjectInterfaceState: BasicCombatUnitInterfaceState (Q Move, E Hold Position, A Attack, S Patrol, X Stop; no W, no D Attack Ground) plus R, F, D).
- `systems/mechanics/ability_cooldowns.md`: pressed while cooling down, refused with the unavailable-command feedback; **the button shows the time left**.
- `systems/controls/interface.md > Pressing an unavailable command`; `systems/controls/selection.md > No smart-casting`.

## As built
- **The sim:** `SpellDef::{OnUnit (OnUnitEffect::Disable: bases, leash, queueable), OnSelf (OnSelfEffect::Stasis), Anchor}` (`defs/spells.rs`); `Ability::{CastOn?, CastSelf { spell }, PhaseAnchor { at }, PhaseShift}` (grep `enum Ability`); `Sim::ability_cooldown(id, SpellKey)`, `Sim::anchor_of(id)`, `Sim::disabled_of(id)`, `crate::acts::can_act`; the rejects `CoolingDown`, `AnchorInFlight`, `NoAnchor`, `TargetDisabled`, `Disabled`, `InStasis`, `NotQueueable`. The Psion's def: `crates/sim/src/defs/colonists/units/psion.rs` (no spells yet).
- **The client's panel:** `command_ui/interface/commands.rs` (`PanelCommand`: `CastOn(OnUnitEffect)` is the Transporter's targeted cast, awaiting a target unit, the model for R; `Cast(AreaAbility)` the Shrine's point cast, the model for F's point; `Toggle`, `Shroud` and others pressed at once, the model for D and Phase Shift), `commands/{table.rs, sim.rs, flow.rs, names.rs}`, `conditions.rs` (greyed, keys), `panel.rs`, `templates/parts.rs` and the Psion's template (`crates/game/src/kinds/colonists/psion.rs` or `templates/colonists/`); `command_ui/resolution*` (targets: what a click on a unit or a point resolves to); `command_ui/feedback.rs` (refusal texts); `hud/command_panel.rs`, `hud/progress_bar.rs` (a bar's drawing).

## Goal
1. **The Psion's spells** in its def, with the design's numbers: Disable (enemy ground vehicles, as the design's **Which targets**), Phase Anchor, Preserve; exported as data and checked (the checklist).
2. **R: Disable**: `CastOn(OnUnitEffect::Disable)`, awaiting its target, a click on a valid target (an enemy ground vehicle the player sees) casting it, any other click an invalid target.
3. **F: Phase Anchor / Phase Shift**: pressed, Phase Anchor awaits a point (a left-click casts `Ability::PhaseAnchor { at }` there); while the Psion's anchor flies, the F button is **Phase Shift** (its name and look), pressed at once (`Ability::PhaseShift`). The swap follows the one Psion the press casts from (Groupable false: one press, one caster).
4. **D: Preserve**: `Ability::CastSelf` with its spell, at once.
5. **Cooldowns shown:** a button whose ability is cooling down shows the time left (a fill and the seconds), for any spell with a cooldown (generic over `SpellKey`, so later units get it free); pressed then, it is refused with the unavailable-command feedback.
6. **Greyed and feedback** as the gate would refuse: can't act (stasis, disabled, a Transport's delay), cooling down, an anchor already in flight; a refusal's text for each new reject (`CoolingDown` naming the ability, `AnchorInFlight`, `NoAnchor`, `TargetDisabled`).
7. **The Psion's panel:** BasicCombatUnitInterfaceState plus R, F and D, no W, no D Attack Ground; right-click as a combat unit.

## Tests
Beside the panel's own tests (`command_ui/interface/tests*`), with a game where a Psion is selected:
- R then a click on an enemy tank casts the Disable; on infantry or an own vehicle: an invalid target;
- F then a click on a point launches the anchor there; while it flies F reads Phase Shift and pressing it teleports (the sim's `PhaseShifted`); after it lands or is used, F is Phase Anchor again;
- D puts the Psion in stasis; while it is in stasis (or disabled) its buttons are greyed;
- after a cast, the button shows the time left (seconds counting down to the cooldown's end) and pressing it gives the cooldown's feedback text;
- the Psion's panel lays out Q, E, A, S, X, R, F, D and nothing else;
- no golden moves.
- **The docs:** where the command panel's commands are described (grep `docs/architecture` for `CastOn` or "Transport in F"): R, F (the swap), D, the cooldown on buttons.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals data::` and the client's tuning test program. Not the seed sweep, `ai_games` or perf.

## Running beside you
- **M8-6b** (the Psion's looks: `crates/game/src/combat_effects*`) and **the M9 phases** (`crates/game/src/front_end*`, `crates/game/src/replay*`, `lib.rs`' `AppConfig`, `hud.rs`' top bar, `hud/outcome*`). Keep out of those.

## Commit
One commit, `M8-6a: the Psion's abilities: its def's spells and its R, F and D buttons (0566, 0567, 0573)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The looks** (M8-6b), **QA shots and the Psion's golden** (M8-7: the Director takes the shots), **invariants** (MQ8a), **the AI** (no AI use of the Psion's abilities).
- **The sim's mechanics:** change none; the def gets data only. A sim gap goes in your report.
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the def's spells and their check; R, F (the swap), D; the cooldowns shown; greyed and feedback; the panel; the tests and checks; anything left. Then **Handoff**, at most 5 lines, for M8-7 (what its QA shots and golden should cover) and MQ8a.
