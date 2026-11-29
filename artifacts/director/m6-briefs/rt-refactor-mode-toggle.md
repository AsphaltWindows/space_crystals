# Task RT: one ModeToggle for the Riot Shield and Weapon Conversion (a refactor, after M6)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 80 tool calls, a hard limit.**

## Why
- **The design** has one archetype for both: `systems/mechanics/modes.md > Archetype: Toggle (a mode switch)`, with two parameters, what a press mid-switch does (it reverses from the current point, or the switch completes and then switches back) and what the in-between state allows.
- **The audit** (`artifacts/director/x4-mechanics-audit.md > Unit Modes: Toggle`) proposed one `ModeToggle { forms, ticks, mid_switch: Reverse | FinishThenBack, between: { speed, damage, attack } }`.
- **As built:**
  - `crates/sim/src/toggle.rs` already holds the shared press rule (`pressed`, `toward`).
  - Each user keeps its own state, def and step: `crates/sim/src/riot_shield.rs` (`RiotShield`, `RiotShieldDef`, `ShieldMode`; `factions/gdo/units/peacekeeper.md > Riot Shield (toggled ability)`) and `crates/sim/src/conversion.rs` (`Conversion`; `factions/colonists/units/weapon_conversion.md`), each in its own `Object` field with its own `StateHash`.
  - The client reads them (`grep -rn 'riot_shield\|conversion::' crates/game/src crates/ai/src`).

## Goal
1. **One state and one def:** a `ModeToggle` state in one `Object` field, and one def on the unit's def, with the archetype's parameters. The Riot Shield is `Reverse`; Weapon Conversion is `FinishThenBack`. Their in-between allowances (speed, damage, attack) are def values, not code per unit.
2. **One step:** the toggle's progress, its deferral mid-attack and its form change in one place (`toggle.rs` or a `mode_toggle` module), with nothing left per unit but its def's numbers. What only one of them has, keep, and say why.
3. **Behaviour unchanged:**
   - **The hash:** every golden passes without re-blessing, so the state hashes byte for byte as today. The new field's `StateHash` writes what each old one wrote, at the same place in the object's hash.
   - **The tests:** the existing tests pass, moved or renamed only where a type's or module's name changed.
   - **The AI:** `sc_ai`'s tests pass.
4. **The docs:**
   - the architecture docs that describe these states (`grep -ln 'riot_shield\|RiotShield\|Conversion' docs/architecture/*.md ARCHITECTURE.md`);
   - `docs/architecture/adding-a-unit-or-structure.md`, if it says how a toggle is added.

## Checks
- **While you work:** the programs with the Riot Shield's and Weapon Conversion's tests (`grep -l 'RiotShield\|riot_shield\|conversion' crates/sim/tests/sim_*.rs`), and `cargo test -q -p sc_sim --lib`.
- **At the end:**
  - `cargo test -q -p sc_sim --test sim_golden`, `cargo test -q -p sc_ai`, `cargo test -q -p space_crystals --lib`;
  - `cargo test -q -p sc_sim --test sim_game design_citations`;
  - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
- **Not run by you:** the full suite and the perf benches. The Director gates at the merge.
- One cargo command at a time, in the foreground; the first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Commits
- **One commit:** `RT: one ModeToggle for the Riot Shield and Weapon Conversion`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit at each green step, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **RP**, one pool type for the Cults' energy and the Shadebringer's tank: `energy.rs`, `patches/tank.rs`, their `Object` fields and the client's bars for them. Keep out of those. You both edit `Object` (`crates/sim/src/object.rs`) and its constructor: touch only your own fields there. The Director rebases one onto the other.

## Don't
- **Behaviour:** don't change it, nor the design's rules. A behaviour change you find needed is a report, not an edit.
- **Goldens:** don't re-bless any.
- Don't edit anything under `artifacts/`.
- Don't kill processes, and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the shape, in two lines: the state, the def, the step;
- what stays per unit, and why;
- the hash: unchanged, and how you checked it;
- the tests and docs moved;
- the checks;
- anything left.
