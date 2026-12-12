# Task M8-SBb: finish M8-SB (the Shield Battery's passive Regeneration Field): the client, build, test, fix, check

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, the sections "How you work" and "M6 in the ruleset's form (T101): your checklist": their rules on reading, tests, comments, context and handoff apply. Then M8-SB's brief, for its goal, design, map and rules: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m8-sb-passive-field.md` (skip its "Your first command"). Don't read `ARCHITECTURE.md`, the plans or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); **don't read the whole diff**: read what an error or a failing test points at. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -60`). Start no timers or sleeps of your own. **Compile after each fix; amend after each step that compiles.**

## Your first command
Your worktree starts at origin/master (M8-6a2 merged). Bring in M8-SB's work-in-progress (one commit, `0f75d59c`, made on a cherry-pick of M8-6a2, which master now has), and seed your build cache from its worktree:
`git cherry-pick 0f75d59c && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a9fef4f8acc58d7b9/target target && git log --oneline -2`
**Don't build yet:** the client still uses the removed toggle, so the workspace can't build until goal 1 is done.

## What M8-SB wrote (its report; **nothing compiled: its only build started before its edits; no test has run; the client untouched**)
- **The aura's def:** `UnitDef::regeneration_field: Option<RegenFieldDef { radius, bonus }>` (the last field of `UnitDef`, `defs/units.rs`; `None` in `defaults.rs`); the Battery's `{ radius: 5.0, bonus: 2.0 }`; `SpellDef::Field` and `SpellDef::field()` gone; `ruleset/check.rs` requires radius and bonus above 0.
- **The aura:** `regeneration_field.rs` rewritten (new module doc): `Fields::of(objects)` once a tick in `sim/phase.rs`, just before `shields::step`: each owned unit on the map whose type has the field and isn't held (`acts::held`); the bonus a tick (bonus / 16), flat; several fields: the highest, once; `shields::regenerate_by(shields, max, bonus)` now `shields + (base + bonus)`, capped at the maximum. A held Battery gives nothing; one frozen in a Transport's delay stays in `objects` and gives where it stands; a passenger (`Sim::held`) gives nothing (read from the code, untested). `pub fn gives(o)` for the client's ring.
- **The toggle gone:** `Ability::Field` and its plumbing (`command.rs`, `sim/modes.rs`, `sim/gate/orders.rs`, `testing/commands.rs`); `Object::regeneration_field`, `FieldCapability` (save, hash, tag 42), `Casters`, `Sim::field_casters` and its rebuild in `sim/load.rs`; the drain in `energy::step` and `energy::drain` (the field's only drain code; `Pool::drain` stays, the tanks use it); the stasis and energy module docs.
- **Invariant N2 rewritten** (`testing/invariants/fields.rs`, `Invariants::regenerated` in `testing/invariants.rs`): between two checks an object's Shields rise by at most a tick's base plus one field's bonus, above the base only inside a field of the owner's that gives; objects whose kind or maximum changed are skipped; a field counts if it gave at either check, round where the object stood at either; a negative test.
- **Tests, unrun:** `regeneration_field/tests.rs` (Lancers 6 a second inside and at the edge, 4 just outside, an enemy's 4; an own Beacon, the Battery itself and a Talon inside get it; two Batteries +2; the base raised to 0.5 a tick by `DebugCommand::SetRules`, standing for the unbuilt Fusion Core upgrade: 10 and 8; the Battery in stasis then disabled: 4 while held, 6 after; no energy spent, a Mirage press refused `LacksAbility`; Overcharge to the raised maximum; a save round trip); `sim/stasis/tests/frozen.rs` (one rewritten, one removed); the `ruleset/check/tests.rs` field test; the Battery's def test; the field test in `tests/shield_battery.rs`.

## Goal, in this order
1. **The client** (M8-SB's goal 3), before anything builds: the Battery's D removed (`templates/parts.rs` ~172), the toggle out of `templates/offers.rs`, `commands.rs`, `commands/table.rs`, and its on look out of `conditions.rs` (~313); `hud/info_panel/hint.rs`; the ring in `combat_effects/stasis_looks.rs` (`field_rings` ~56) drawn where `regeneration_field::gives(o)`, keeping its placeholder doc; `stasis_looks_tests.rs` and `interface/tests/shield_battery.rs` updated. Grep the client for `Ability::Field`, `is_on` and `field()`.
2. **Build the workspace** and fix its errors (M8-SB's guesses: the `TilePos`/`Disabled` imports and `sim.validate` in `regeneration_field/tests.rs`; unused imports in `tests/shield_battery.rs`, where `Ability` is still used by `cast()`). Amend.
3. **The tests green:** `cargo test -p sc_sim --lib -- regeneration_field:: stasis:: ruleset::check invariants::fields shields::`, `cargo test -p sc_sim --test sim_gdo_colonists -- shield_battery`, and the client's Battery tests (`cargo test -p space_crystals --lib shield_battery`, `stasis_looks`), fixing what fails (a wrong scene: fix the test; a wrong rule: fix the code as the design and M8-SB's brief say). M8-SB's risks: the Talon, a glider, may leave the radius (asserted within 300 su); other tests in `frozen.rs` reading a caster's Shields now see its field's bonus. Then regenerate the panel snapshot (as its test says: the Battery's rows only) and the controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`; revert `docs/playtest/placeholders.md` if it changed). Amend after each.
4. **The docs:** `docs/architecture` on the field (grep "Regeneration Field", "drain toggle"); `disable.rs`' doc on passive auras. Cite locations only.
5. **The end checks, once each:** `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`: `colonists_shield_battery` and any golden with a Battery will move (its field now always gives): for each, find its first diverging tick and check it comes from the field's bonus before re-blessing it, and list each; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals data::` and the client's tuning test program; `cargo test -p space_crystals --test game playtest_docs`.

## Running beside you
- **M9-R4b** (the replay viewer's seeking: `crates/game/src/front_end*`, `replay*`, `sim_driver.rs`). Keep out of those.

## Commit
Amend M8-SB's commit as you go; at the end its subject is `M8-SB: the Shield Battery's Regeneration Field becomes passive: +2 Shields a second round it, off while held (0576, 0577, 0578)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Other auras or units**, **looks beyond the ring's condition**, **the AI**.
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only M8-SB's commit, which is yours to finish.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the client's changes; what failed and what you fixed; goldens re-blessed and the first diverging tick of each; the checks (each, green or not); anything left. Then **Handoff**, at most 5 lines, for M8-7 (what its QA shots should show) and MQ8a.
