# Task RP: one pool type for the Cults' energy and the Shadebringer's tank (a refactor, after M6)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 70 tool calls, a hard limit.**

## Why
- **The design** has one kind of pool with two uses:
  - `systems/mechanics/energy_and_effects.md > Energy pools`: a maximum, a start, and regeneration (a flat rate, or per unit inside), which a timed effect may boost;
  - `systems/mechanics/energy_and_effects.md > Drain toggle`: a tank, "the energy pool's counterpart": its size, whether it starts full, how it refills (for example only inside a network with a service), a drain per toggle on, and a minimum to switch on.
- **The audit:** `artifacts/director/x4-mechanics-audit.md > The Drain toggle and Ground fields`, and its list "After M6": one type for the energy and tank pools.
- **As built, two fixed-point pools with their own code:**
  - **The energy:** `crates/sim/src/energy.rs` (`EnergyDef`, `EnergyRegen`, `Object::energy`, `units`/`points`/`per_tick`, `regenerate`, `after_change`).
  - **The tank:** `crates/sim/src/patches/tank.rs` (`Tank`, `TankDef`, `ToggleDef`, `RATIO_ONE`, `Object::tanks`, `fresh`, `capacity`, `drain`).
  - The client draws both (`grep -rn 'energy::\|tank::\|\.tanks\|\.energy' crates/game/src crates/ai/src`).

## Goal
1. **One pool:** a pool type (its value, in one fixed point) and a pool def (its maximum, its start, how it refills: a rate, a rate per unit inside, or a service in a network, and its minimum to switch on where it has one).
   - The energy and the tank are two uses of it.
   - What each use adds stays with it: the spells' costs and casts (energy), and the toggles that drain it (the tank's `ToggleDef`).
2. **One regeneration step,** with the boosts by timed effects (energy) and the network's refill (the tank) as its parameters, not two loops.
3. **Behaviour unchanged:**
   - **The numbers:** the fixed-point arithmetic gives the same values tick for tick. If the two pools' fixed points differ today, keep each one's scale in its def rather than converting.
   - **The hash:** every golden passes without re-blessing. Each `Object` field's `StateHash` writes the same bytes as today, at the same place.
   - **The tests:** the existing tests pass, moved or renamed only where a name changed. `sc_ai`'s tests pass too.
4. **The docs:** the architecture docs that describe energy and the tank (`grep -ln 'energy\|tank' docs/architecture/*.md`).

## Checks
- **While you work:** the programs with the Cults' casts and the Shadebringer's tests (`grep -l 'energy\|tank\|Shadebringer\|Disciple' crates/sim/tests/sim_*.rs`), and `cargo test -q -p sc_sim --lib`.
- **At the end:**
  - `cargo test -q -p sc_sim --test sim_golden`, `cargo test -q -p sc_ai`, `cargo test -q -p space_crystals --lib`;
  - `cargo test -q -p sc_sim --test sim_game design_citations`;
  - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
- **Not run by you:** the full suite and the perf benches. The Director gates at the merge.
- One cargo command at a time, in the foreground; the first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Commits
- **One commit:** `RP: one pool type for the Cults' energy and the Shadebringer's tank`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit at each green step, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **RT**, one ModeToggle for the Riot Shield and Weapon Conversion: `toggle.rs`, `riot_shield.rs`, `conversion.rs`, their `Object` fields, and the client's reads of them. Keep out of those. You both edit `Object` (`crates/sim/src/object.rs`) and its constructor: touch only your own fields there. The Director rebases one onto the other.
- **RG** comes after you: one sim model for the ground fields, in `patches.rs` and `shroud.rs`. Keep your change to `patches.rs` to what the tank needs.

## Don't
- **Behaviour:** don't change it, nor the design's rules. A behaviour change you find needed is a report, not an edit.
- **Goldens:** don't re-bless any.
- Don't edit anything under `artifacts/`.
- Don't kill processes, and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the shape, in two lines: the pool, its def, the regeneration step;
- what stays with each use;
- the hash and the numbers: unchanged, and how you checked;
- the tests and docs moved;
- the checks;
- anything left.
