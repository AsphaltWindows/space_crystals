# Task M8-6a1b: finish M8-6a1 (the Psion's spells in its def, and its R, F and D buttons): build, test, fix, document, check

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, the sections "How you work" and "M6 in the ruleset's form (T101): your checklist": their rules on reading, tests, comments, context and handoff apply. Then M8-6a1's brief, for its goal, design and rules: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m8-6a1-psion-buttons.md` (skip its "Your first command"). Don't read `ARCHITECTURE.md`, the plans or other briefs. **The panel's files are long and heavily documented: two agents before you spent most of their context reading them. Read only what an error or a failing test points at (`sed -n 'A,Bp'`, 40 lines at most at a time), never a whole file, and don't read the whole diff.** **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -60`). Start no timers or sleeps of your own. **Compile after each fix; amend after each step that compiles.**

## Your first command
Your worktree starts at origin/master (M8-5b, Phase Shift, and M8-6b, the Psion's looks, merged). Bring in M8-6a1's work-in-progress (one commit, `ee6211dc`, made on M8-5b's merge), seed your build cache from its worktree, and build, in the background:
`git cherry-pick ee6211dc && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a55ef03b9617e6ad0/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## What M8-6a1 wrote (its report; **the build isn't confirmed: its last build started before its last edits, so its two test files and the module lines adding them have never been compiled; no test or check has run**)
- **Compiled once:** the def (`crates/sim/src/defs/colonists/units/psion.rs`: Disable, Phase Anchor, Preserve with the design's numbers; the module doc and the def's own test updated); the parts (`templates/parts.rs`: `(Disable, R)` in `casts_on`; new parts `anchor` (F, `PhaseAnchor`) and `casts_self` (D, `CastSelf(Stasis)`); `PARTS` now 30); the commands (`commands.rs`, `commands/table.rs`: `PanelCommand::PhaseAnchor` (target, instance, Later), `PhaseShift` (instance, `Ability::PhaseShift`), `CastSelf(OnSelfEffect)` (instance, `Ability::CastSelf`)); the labels Disab., Anchor, Shift, Pres. (dot-shortened like "Overc." and "Suppr."); **Shift on a cast that can't be queued:** the `CastOn` row queues only if some def's cast of that effect is queueable (`on_unit_queueable` in `table.rs`), and the click in `systems.rs` sends a queued order only when `click.queue && click.pending.queues()`, so a Shift-click casts the Disable at once; **the F swap:** `Conditions::anchor_flies` (from `sim.anchor_of(..)` for the `PhaseAnchor` recipients), `key()` mapping PhaseAnchor to PhaseShift while it is set, a test helper `anchor_flying()`, `offers.rs` putting PhaseShift in `commands()` and `offers()`; **the point:** `resolution.rs` resolves a PhaseAnchor click anywhere on the map to `Resolved::Ability(PhaseAnchor { at })`; **greyed** (`probes.rs`): PhaseAnchor probed with `Vec2::ZERO`, PhaseShift and CastSelf through the generic Ability probe, `cast_on_refusal` giving InStasis or Disabled (`can_act`), then CoolingDown, then NotEnoughEnergy, and LacksAbility when no recipient has the spell.
- **Written, never compiled:** `crates/game/src/command_ui/interface/tests/psion.rs` (the layout Q E A S X R F D, the labels, the presses, the F swap and its return after landing, stasis greying all three, cooldown greying); `crates/game/tests/commands/psion_ui.rs` (in the `commands` test program: R and a click on the enemy Bike; infantry and an own Lancer invalid targets; a Shift-click casting at once; R, F, F, D through the sim, checking state: the Bike disabled, the anchor's flight ended, the Psion moved toward the point, the stasis held). It assumes the Psion's spawn and draw positions, and that Shift and `bare_click` behave as in the Transporter's tests.
- **Not started:** the panel snapshot and the controls doc; the docs (`docs/architecture/client-architecture-command-ui.md` ~lines 107-111, the CastOn paragraph: R, F and its swap, D, the Shift rule; maybe a line in `docs/architecture/combat.md` ~670); every check.
- **Its guesses at what may fail:** the layout test's exact grid order (Attack at slot (1,0)); whether the Bike at 192 su is within the cast's range; the tick-40 landing check; existing CastOn tests that relied on NotEnoughEnergy coming first, and the Transporter's Shift-click tests now that the CastOn row's queueing follows the defs.

## Goal, in this order
1. **Build the workspace** and fix its errors (the two test files, the module lines). Amend.
2. **The new tests green:** `cargo test -p space_crystals --lib command_ui::` (the panel's tests, psion's among them) and `cargo test -p space_crystals --test commands psion_ui`, fixing what fails (a wrong scene: fix the test; a wrong rule: fix the code as the design and M8-6a1's brief say). Then **the existing tests M8-6a1's changes may break:** the rest of `--test commands` (the Transporter's casts and Shift-clicks), the panel's and HUD's tests. Amend after each.
3. **Regenerate** the panel snapshot (`interface/tests/panels.snapshot.txt`, as its test says) and the controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`; then revert `docs/playtest/placeholders.md` if it changed). Check the snapshot's diff shows only the Psion's panel (and nothing else moved).
4. **The docs** named above: R, F and its swap, D, Shift on a cast that can't be queued (it casts at once: the Director has asked the Designer, Q0252, and this is the assumption until answered). Cite locations only, never quote the design.
5. **The end checks, once each:** `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals data::` and the client's tuning test program.

## Running beside you
- **M9-R3b** (the replay viewer: `crates/game/src/front_end*`, `replay*`, `hud/outcome.rs`, `hud/results.rs`, `crates/game/tests/replay.rs`, `crates/game/tests/game_end*`). Keep out of those.
- Possibly a sim phase on the burrowed transport's surfacing (`crates/sim/src/vision/`, `combat*`, `disable.rs`, `underground.rs`). Keep out of those; you need nothing in `crates/sim` but the Psion's def.

## Commit
Amend M8-6a1's commit as you go; at the end its subject is `M8-6a1: the Psion's spells in its def, and its R, F and D buttons (0566, 0567, 0573)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The cooldown drawn on buttons and the refusal texts** (M8-6a2, after you), **the looks**, **QA shots and the Psion's golden** (M8-7), **the AI**.
- **The sim's mechanics:** change none; the def gets data only.
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only M8-6a1's commit, which is yours to finish.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: what failed and what you fixed (each new test: green, or fixed how); the existing tests that changed and why; the snapshot's and controls doc's changes; the docs; the checks (each, green or not); anything left. Then **Handoff**, at most 5 lines, for M8-6a2 (where a slot's cooldown should come from and be drawn; which refusals still have no text).
