# Task M6a-2: finish Overcharge (design change 0538, its Overcharge): a rename, the sim's tests, the docs, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Keep tool output short (head, grep, cut, `-q`), and read files by the lines you need. Don't read `ARCHITECTURE.md` or other briefs: what you need is below.

## Your starting point
Your worktree starts at origin/master (e1afb7cc). Bring in the work: `git merge --ff-only worktree-agent-abc4d1dcb1731de57` (one WIP commit, `293de604`): M6a, Overcharge, a targeted unit cast that raises a unit's MaxShields for a time. It builds without warnings and its unit tests pass. Its brief, for what it was to build and test: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6a-overcharge.md` (read its Goal and Tests). The design: `factions/colonists/units/shield_battery.md > Overcharge` (6 lines) and its placeholder stats' Overcharge line; `systems/mechanics/energy_and_effects.md > Timed effects (buffs and debuffs)`; 0538's Verification, its Overcharge item (`artifacts/designer/changes/0538-shield-battery.md`).

## What the WIP commit has (its author's report)
- `OnUnitEffect::Overcharge` (hash tag 2); `OnUnitDef::amount: f32` (a new last field); the duration in `OnUnitDef::delay`. `sim/cast_on.rs`'s `may_cast_on` asks `overcharge::takes` (a unit whose def has MaxShields); `cast_on` calls `Sim::overcharge` (`crates/sim/src/sim/overcharge.rs`), which calls `crate::overcharge::give` (`crates/sim/src/overcharge.rs`: `takes`, `holds`, `raise`, `longest`, `cut`; its module docs are the design as built: read them first).
- `BuffKind::Overcharge`; `Buff::max_shields: f32` (serde default, left out of files when 0, hashed only for an Overcharge); `Buff::new` for every literal; `buffs::keep` (a recast replaces the buff: its time restarts and Shields rise again up to the raised maximum); at the wear-off `buffs::step_object` calls `overcharge::cut`.
- `Object::max_shields` (`transform.rs`) adds `overcharge::raise` (an `is_empty` fast path), so regeneration, the hit-point invariant, SetRules, the InfoPanel and the bars follow it; `Sim::change_kind` (`sim/kinds.rs`) and a cancelled transform (`sim/transform.rs`) keep the raise.
- `overcharge::holds` keeps the buff through a transformation to any kind with Shields (a Drone deploying into a Beacon keeps it): not in the design; the Director is asking the Designer.
- The client's mark (`combat_effects/buffs.rs`: a cross in the shield bar's blue); `Ruleset::check` refuses a duration of 0 or an amount not above 0 (`an_overcharge_s_amount_and_duration_are_positive`).

## Goal
1. **Rename `OnUnitDef::delay` to `time`:** the effect's time in ticks (the Transport's delay, the Overcharge's duration; the Stasis's next), its doc saying so. One `sed` per pattern over the sites (`grep -rn '\.delay\b\|delay:' crates/ docs/`), the Transport's included; `cargo build --workspace --all-targets` after.
2. **The sim's tests,** `crates/sim/src/sim/overcharge/tests.rs` (and `#[cfg(test)] mod tests;` in `sim/overcharge.rs`), modelled on `crates/sim/src/sim/transport/tests.rs`: a test caster on the Shield Battery's numbers (MaxEnergy 200, 50 at the start, 0.75 a second; 50 energy, cast range 6 grid units, +50 for 320 frames) and a `TestDef` target with 40 MaxShields (a Rifle Legionnaire made so):
   - 0538's item: 40/40 to 90/90 at the cast; 60 damage to 30/90, then regenerating toward 90 at its rate; after 320 frames a maximum of 40 and at most 40;
   - a recast during it: the time restarts (the wear-off 320 frames after the recast) and 50 more up to 90, never above;
   - a wear-off with Shields under the base maximum leaves them;
   - refused: 49 energy, an enemy, an own unit without Shields, a structure; out of range, the caster approaches and casts;
   - a Drone deploying into a Beacon under it (`TestDef`s with Shields), as built (the `holds` rule);
   - save and load mid-buff: the same state and hash.
3. **The client:** if a client test can give a unit an Overcharge (a debug command, or a kind the client's tests can use), test the InfoPanel's 90; if not, leave it to the Shield Battery's phase (E11) and say so.
4. **The docs:** `docs/architecture/combat.md` (its Transport's entry is the targeted casts' latest: add Overcharge beside it; keep out of its turret section) and the buffs' doc in `docs/architecture/` (find it by `grep -rln 'BuffKind' docs/`).
5. **The commit:** amend into one commit named `M6a: Overcharge (0538)`, with a body of a few lines, ending with:
   Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
   Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Checks
- **While you work:** `cargo test -p sc_sim --lib -- overcharge cast_on buffs transport`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end (no golden may move: one that does is a finding, report it, don't re-bless);
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time.

## Running beside you
- **E4-2** finishes the Lancer: `crates/sim/src/movement.rs`, `combat/turret.rs`, the Lancer's def and the Heavy Portal's recipes, the client's kinds and panels, `crates/sim/tests/lancer.rs`, the goldens' list, `docs/architecture/combat.md`'s turret section. Keep out of those.

## Don't
- **The design:** don't change its rules or numbers. Don't build the Shield Battery, its Regeneration Field or its Stasis Shield.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 7 lines: the rename; the tests (and any bug they found, with its fix); the client's test or why not; the docs; the checks and anything left; the handoff for E11.
