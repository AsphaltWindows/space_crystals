# Task M6a: Overcharge, a targeted unit cast that raises a unit's MaxShields for a time (design change 0538, its Overcharge)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply; above all, **start `cargo build --workspace --all-targets` in the background with your first call**. **Your phase is a mechanic** in the sim; the Shield Battery itself, its panel and its look are a later phase's (E11). Keep tool output short (head, grep, cut, `-q`).

## The design
- `factions/colonists/units/shield_battery.md > Overcharge` (6 lines), its Energy section (the cast range: out of range the caster approaches, as an Attack does), and its placeholder stats' Overcharge line, only for your test caster's numbers (50 energy, cast range 6 grid units, +50 MaxShields and Shields for 320 frames; MaxEnergy 200, 50 at the start).
- `systems/mechanics/energy_and_effects.md > Timed effects (buffs and debuffs)` (a recast restarts it, it never stacks with itself; buff marks; copies) and `> Cast archetypes > Targeted unit cast`.
- **The change entry** `artifacts/designer/changes/0538-shield-battery.md`: its Verification's Overcharge item is your acceptance (on a `TestDef` caster and target).

## As built
- **Targeted unit casts (M5a, M5b):** `crates/sim/src/defs/spells.rs` (`SpellDef::OnUnit`, `OnUnitDef`, `OnUnitEffect::{Mark, Transport}`, `CastCost`, `CastTargets`, `range`), `crates/sim/src/sim/cast_on.rs` (the gate's checks, the cast; read its module docs), `crates/sim/src/orders/cast_on.rs` (the approach out of range, the queued step). The Transport (`crates/sim/src/transport.rs`, `sim/transport.rs`) is the latest effect: a model for an effect's state, its save and hash, its tests.
- **Timed buffs:** `crates/sim/src/buffs.rs` (`BuffKind::{Area, NullChamber, Sludge}`, their `until`s, how a buff is saved and hashed, the marks the client draws).
- **Shields:** `crates/sim/src/shields.rs` (regeneration up to the maximum); `Object::max_shields` (`crates/sim/src/transform.rs`: a transforming object's maximum is interpolated, `Transform::maximum`); the damage's shield path (`crate::combat::damage`). Find every read of the maximum (`grep -rn 'max_shields' crates/`), the client's displays included.

## Goal
1. **The effect:** `OnUnitEffect::Overcharge`, its amount and duration in its def (as the Transport's delay is), on an own unit with Shields (an own unit without Shields, a structure, an enemy: an invalid target), within its cast range (out of range, M5a's approach).
2. **The buff** (`BuffKind::Overcharge`), for its duration: the unit's MaxShields raised by the amount, read wherever a maximum is read (regeneration, damage, the save's checks, the client's InfoPanel and bars); at the cast, its current Shields raised by the amount, up to the raised maximum.
3. **A recast** on a unit under it: the duration restarts and its Shields rise by the amount again, up to the raised maximum; never two.
4. **The wear-off:** MaxShields back down, current Shields cut down to the maximum.
5. **A maximum that changes under it** (a transformation's interpolated maximum): the raise stays on top of it.
6. **Its buff mark:** the client shows it as other timed effects' marks (`energy_and_effects.md > Timed effects`, buff marks); no new art.
7. **`Ruleset::check`:** refuses an Overcharge with an amount or a duration of 0.
8. **The docs:** `docs/architecture/` (where M5a and M5b documented targeted casts, and the buffs' doc) and your modules' docs.

## Tests (a `TestDef` caster on the Shield Battery's numbers; a `TestDef` target with 40 MaxShields, as the Lancer's)
- **0538's item:** 40/40 to 90/90 at the cast; 60 damage to 30/90, then regenerating toward 90 at its rate; after 320 frames, a maximum of 40 and at most 40.
- **The rest:** a recast during it restarts the duration and grants 50 again up to 90; a wear-off with Shields below the base maximum leaves them; refused with 49 energy, on an enemy, on an own unit without Shields, on a structure; out of range, the caster approaches and casts; a transforming unit under it; save and load mid-buff (the same state and hash); the client's InfoPanel shows 90 while it lasts.

## Behaviour, goldens, perf
- **Goldens:** none may move. A golden that moves is a bug: stop and report it.
- **Perf:** a tick with no Overcharge costs what it does now (a maximum read on every regeneration and hit must stay cheap). The Director runs the A/B.

## Checks
- **While you work:** `cargo test -p sc_sim --lib -- cast_on buffs shields` and your own module's tests.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time.

## Running beside you
- **E4-2** finishes the Lancer: `crates/sim/src/movement.rs` (a hull turning while it coasts), `combat/turret.rs`'s docs, the Lancer's def and the Heavy Portal's recipes (`defs/colonists/`, `kind_registry!`), the client's kinds and panels, `crates/sim/tests/lancer.rs`, the goldens' list. Keep out of those.

## Commits
- **One commit:** `M6a: Overcharge (0538)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once 0538's item is green, and amend as you go. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design:** don't change its rules or numbers. Don't build the Shield Battery, its panel, its Regeneration Field or its Stasis Shield.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 8 lines: the effect and the buff; where the maximum is read; the recast and the wear-off; transformations; the mark; the check; the tests; the checks and anything left; the handoff for the Shield Battery's phase (E11).
