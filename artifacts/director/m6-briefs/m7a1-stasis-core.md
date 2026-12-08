# Task M7a-1: Stasis, the cast and the freeze: a targeted unit cast that holds a unit still and untouchable for a time (design changes 0538, its Stasis Shield, and 0539)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (its "Determinism" section at most) or other briefs. **Your phase is a mechanic** in the sim, the first of three on Stasis: keep to its scope (below). Keep tool output short (head, grep, cut, `-q`), and read files by the lines you need.

## The design
- `factions/colonists/units/shield_battery.md > Stasis Shield` (read it all once: about 20 lines), and its placeholder stats' Stasis Shield line for your test caster's numbers (100 energy, cast range 7 grid units, 128 frames; MaxEnergy 200).
- **The change entries:** `artifacts/designer/changes/0538-shield-battery.md` (its Stasis items) and `0539-stasis-no-recast-units-only.md`: their Verification, for what is in your scope, is your acceptance.

## The three phases of Stasis (yours is the first)
- **M7a-1 (yours): the cast and the freeze.** The effect, its targets and refusals, the state, no damage, no move, turn, attack or ability, the full duration.
- **M7a-2: frozen in time.** No HP, Shield or energy regeneration; timed effects, attack sequences, transformations and production paused and resumed; drain toggles paused.
- **M7b: the interactions.** Orders held and resumed; Transports and carriers refusing it; an aircraft holding its point; a queued Stasis dropped; a Transporter in stasis during a delay; crushing and blocking; its look.

## As built
- **Targeted unit casts:** `crates/sim/src/defs/spells.rs` (`OnUnitDef { effect, cost, range, targets, time, amount }`, `OnUnitEffect::{Mark, Transport, Overcharge}`, `CastTargets::{Own, Any}`); `crates/sim/src/sim/cast_on.rs` (read its module docs: the gate's checks, another player's unit seen now, the approach out of range); the latest effects: the Overcharge (`crates/sim/src/overcharge.rs`, `sim/overcharge.rs`) and the Transport (`crates/sim/src/transport.rs`, `sim/transport.rs`).
- **The Transport's freeze** is the nearest model for holding a unit still (`sim/transport.rs`: its module docs and `freeze`; `in_delay` in `may_attack`, the movement step, `check_ability`). Stasis differs: it **pauses** (its orders, attack sequence and velocity are kept for afterwards: M7a-2 and M7b), it doesn't clear them.
- **Damage:** one path, `crate::combat::damage` (`resolve`, single-target and area).

## Goal
1. **The effect:** `OnUnitEffect::Stasis`, its duration in `OnUnitDef::time`, `CastTargets::Any`.
2. **Its targets** (the gate; each refusal costs no energy): a unit only, never a building; another player's unit only if seen now (as built); not a unit already in stasis (0539); not a unit in a Transport's delay.
3. **The state:** the unit in stasis until a tick; saved and hashed only while set, so that no golden moves. Ends after its full duration (no early release).
4. **No damage:** a unit in stasis takes nothing from any hit, single-target or area; it stays a target, and hits on it land and do nothing.
5. **Frozen in place:** no move and no turn (hull or turret): the movement step leaves it and its mover as they are; no attack (it acquires and fires at nothing); no ability (a press refused with a reason the client can name).
6. **`Ruleset::check`:** refuses a Stasis with a duration of 0.
7. **The client:** only the least it needs to compile (e.g. `on_unit_label`/`on_unit_name` in `crates/game/src/command_ui/interface/commands/table.rs`); no look (M7b).
8. **The docs:** `docs/architecture/combat.md` (beside the Overcharge's and the Regeneration Field's entries), your modules' docs.

## Tests (a `TestDef` caster on the Shield Battery's numbers, its energy set to 200; `TestDef` targets)
- **0538's item, its part here:** an enemy vehicle in stasis stops where it is; attacked by your units for 128 frames, it takes no damage, single-target or area, the attackers keep firing at it; after the 128 frames it takes damage again.
- **0539:** a second Stasis on a unit in stasis refused, its caster's energy unchanged; a Stasis on a building refused.
- **The rest:** a Stasis on a unit in a Transport's delay refused; an unseen enemy refused (as built: one test); a unit in stasis neither moves nor turns (position and facing unchanged), fires at nothing, and its ability presses are refused; save and load mid-stasis (the same state and hash).

## Behaviour, goldens, perf
- **Goldens:** none may move. A golden that moves is a bug: stop and report it.
- **Perf:** a tick with no unit in stasis costs what it does now (one cheap check where a unit is stepped). The Director runs the A/B.

## Checks
- **While you work:** `cargo test -p sc_sim --lib -- cast_on stasis` and your own module's tests.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs. One cargo command at a time.

## Running beside you
- **E8a-2** (the client's targeting of a targeted unit cast): `crates/game/src/command_ui/` (`systems.rs`, `resolution.rs`, `cursor.rs`, `outbox.rs`, `feedback.rs`), `crates/game/tests/commands/`. Keep out of those, but for the least arm an exhaustive match needs.

## Commits
- **One commit:** `M7a-1: Stasis, the cast and the freeze (0538, 0539)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once a cast puts a unit in stasis. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design:** don't change its rules or numbers. Don't build what M7a-2 and M7b will (above), the Shield Battery or its look.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the effect and its refusals; the state; where damage, movement, attack and abilities check it; the check; the tests; the checks and anything left; the handoff for M7a-2 (where the pauses go) and M7b.
