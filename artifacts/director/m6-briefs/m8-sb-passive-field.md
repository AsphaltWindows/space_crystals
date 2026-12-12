# Task M8-SB: the Shield Battery's Regeneration Field becomes passive: +2 Shields a second round it, off while it is held (design changes 0576, 0577, 0578)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); the map below names the places. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.** If the context message comes before the tests have run, hand off with everything written and compiling: a finisher runs the tests and checks.

## Your first command
Your worktree starts at origin/master (the Psion's buttons and M8-SU merged). M8-6a2 (a button's cooldown, the Psion's refusal texts: `conditions.rs`, `panel.rs`, `feedback.rs`, `hud/command_panel.rs`) is being gated: bring in its commit first, seed your build cache, and build, in the background:
`git cherry-pick 885c0173 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aa2118b2ddfae91d3/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design
- `factions/colonists/units/shield_battery.md > Regeneration Field`: a passive aura, always on, no energy, no toggle; own units (ground and air) and buildings whose centre is within its radius regenerate Shields **+2 a second** faster, a **flat** bonus added to their rate (a Fusion Core shield upgrade raises the base, not the bonus); not a timed effect (only while inside); several fields **don't stack**; **off while the Battery is disabled or in stasis**, back when released. Its placeholder lines: radius 5 grid units, +2 a second; its ObjectInterfaceState: **D is empty**.
- `systems/mechanics/disable.md` and `systems/mechanics/stasis.md`: a unit's passive auras stop while it is disabled or in stasis.
- `systems/mechanics/energy_and_effects.md > Drain toggle`: the rule stays in general, but nothing of the Colonists uses it now; the Battery's energy is spent only by Overcharge and Stasis Shield.

## The map (as built: the field as a drain toggle)
- **The sim:** `crates/sim/src/regeneration_field.rs` (its module doc says it all: the press `switch` and `Ability::Field`; the state `Object::regeneration_field`, `FieldCapability`, saved and hashed while on; the drain in `crate::energy::step`; the aura `Fields`/`Casters` gathered once a tick before `crate::shields::step`, by the highest factor), its `tests.rs`; `defs/spells.rs` (`SpellDef::Field`, `RegenFieldDef`), `defs/colonists/units/shield_battery.rs`; `object.rs`, `energy.rs`, `shields.rs`, `stasis.rs` (a drain toggle paused in stasis), `command.rs` (`Ability::Field`), `sim.rs`, `sim/phase.rs`, `sim/modes.rs`, `sim/capabilities.rs`, `sim/load.rs`, `sim/gate/orders.rs`, `lib.rs`; `sim/stasis/tests/frozen.rs`, `testing/commands.rs`, `testing/invariants/fields.rs`, `ruleset/check/tests.rs`. Held: `crate::acts::held(o)` (stasis or disabled).
- **The client:** `command_ui/interface/templates/parts.rs` (~172: the Battery's D, from `regeneration_field::def_of`), `templates/offers.rs`, `commands.rs` and `commands/table.rs` (the toggle's command), `conditions.rs` (~313: the toggle's on look from `regeneration_field::is_on`), `hud/info_panel/hint.rs`; `combat_effects/stasis_looks.rs` (a faint ring of the field's radius round each Battery whose field is on, `field_rings` ~56, drawn from `draw.rs`; a **placeholder** look) and `stasis_looks_tests.rs`; `command_ui/interface/tests/shield_battery.rs`; the panel snapshot (`interface/tests/panels.snapshot.txt`); the controls doc. **The AI:** no use of the field (checked).

## Goal
1. **The aura:** every tick, an object of the Battery's owner's, on the map, with Shields (units, ground and air, and buildings; the Battery's own too), whose centre is within 5 grid units of a Battery's centre (edge included, as built), regenerates its Shields at its rate **+2 a second** (in the shields' fixed point), up to its maximum now; under several fields, +2 once. A Battery held (`acts::held`) gives nothing; one frozen in a Transport's delay still gives, where it stands (as built); one off the map (a passenger) gives nothing (as built: check and report). Its numbers in its def (a passive aura's: radius and bonus, no energy, no cost), exported and checked (the checklist).
2. **The toggle gone:** `Ability::Field`, the field's state on the object (and its save and hash), its drain and its energy check, its stasis pause, its gate and command plumbing; the generic drain-toggle code too if the field was its only user (dead code), said in your report. Saves of the old form needn't load (no save format promise yet: check `sim/load.rs`' tests).
3. **The client:** no D on the Battery's panel (the snapshot and the controls doc regenerated, moving in the Battery's rows only); the hint; the ring drawn round each Battery whose field gives (not held), still a placeholder look, its doc saying so.
4. **Docs:** the module docs above, `docs/architecture` where the field is described (grep "Regeneration Field", "drain toggle"). Cite locations only.

## Tests
- a damaged Lancer near a Battery regenerates at its base rate +2 (4 to 6 a second), at its base rate away from it; an own aircraft inside, and an own building inside, likewise; an enemy's never; two Batteries side by side: +2, not +4;
- a Fusion Core shield upgrade raises the base and leaves the bonus at +2;
- the Battery in stasis, then disabled: nothing while held, +2 again on release;
- the Battery's energy is spent only by Overcharge and Stasis Shield; no command switches a field;
- the Battery's panel: Q W E S X, R Overcharge, F Stasis Shield, D empty; the ring shown while the field gives, not while held;
- the invariants (`testing/invariants/fields.rs`) follow the new rule; a save round trip without the old state.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`: a golden with a Shield Battery may move (its field now always gives): find its first diverging tick and check it comes from the field's bonus before re-blessing it, and list each; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals data::` and the client's tuning test program; `cargo test -p space_crystals --test game playtest_docs` (re-bless with `UPDATE_DOCS=1` if they must change; revert `docs/playtest/placeholders.md`, which must not change).

## Running beside you
- **The M9 phases** (`crates/game/src/front_end*`, `replay*`, `sim_driver.rs`). Keep out of those.

## Commit
One commit, `M8-SB: the Shield Battery's Regeneration Field becomes passive: +2 Shields a second round it, off while held (0576, 0577, 0578)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Other auras or units**, **looks beyond the ring's condition**, **the AI**.
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the aura (where it is gathered, the bonus, the stacking, held, off the map); what of the toggle went (and the drain-toggle code); the client; the tests and checks; goldens moved and why; anything left. Then **Handoff**, at most 5 lines, for M8-7 (what its QA shots should show) and MQ8a (the invariants).
