# Task M2: damage by distance (design changes 0531, 0540, 0550)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, budget and handoff apply. **Your phase is a mechanic.** **Your budget is 50 tool calls, a hard limit.**

## The design
- `systems/mechanics/damage_by_distance.md`, all of it (16 lines);
- `systems/combat.md > Range Measurement` (edge to edge) and the damage calculation it points to (armour after the falloff);
- `factions/colonists/units/lancer.md > AttackAttributes` (its numbers, for the tests: MaxDamage 9, MinDamage 3, Range 4) and `> How close it fights` (no closing in);
- **the change entries** `artifacts/designer/changes/0531-lancer-hover-vehicle.md` (its second Verification item: 9 point-blank, 3 at exactly 4 grid units, 6 at 2; one lower each against armour 1), `0540-lancer-energy-weapon-upgrades.md` (an upgrade's bonus comes after the falloff, before armour: no research exists, so only a note where it will go) and `0550-lancer-stops-at-range.md`.

## As built
- **Attack defs:** `AttackAttrs` (`crates/sim/src/defs/units/attack.rs`). Every literal ends with `..AttackAttrs::BASE`: a new field goes at the end of the struct with its usual value in `BASE`, and no literal changes.
- **Delivery:** `crates/sim/src/combat/phases.rs`, `deliver` (one delivery of a Firing; multi-hit attacks deliver several), which builds each hit; `combat/damage.rs` applies armour (grep `hit_damage` or `fn apply`). Where a per-hit upgrade bonus will go is noted at `Shooter::damage` and `effects::strike`.
- **Range, edge to edge:** grep `edge` in `crates/sim/src/shape.rs` and `combat/targeting.rs` for the gap the targeting uses; use the same measure.
- **The ruleset check:** `crates/sim/src/ruleset/check.rs`, its tests in `ruleset/check/tests.rs`.

## Goal
1. **The def:** an optional falloff on `AttackAttrs` (at the end, `None` in `BASE`) holding MinDamage. With it, the attack's Damage is its MaxDamage.
2. **At each delivery:** the gap edge to edge between shooter and target, at that moment. The hit's damage falls linearly from MaxDamage at a gap of 0 to MinDamage at the attack's **base** Range (the def's, without elevation or other range bonuses), rounded down; MinDamage beyond the base Range. Then it is an ordinary hit: armour, the minimum damage, overkill as now. Mind the floating point: 6 at exactly 2 grid units must come out 6, not 5.
3. **Which attacks:** instant deliveries (FullyConnected and TailDisjointed). The ruleset check refuses a falloff on a projectile attack (the design defines no gap for one yet) and one whose MinDamage is above its Damage, naming the def; tests beside the others.
4. **Each delivery of a multi-hit attack** takes its own gap.
5. **The docs:** a paragraph in `docs/architecture/combat.md` (grep "Multi-hit" for the neighbouring one), and your code's docs.

## Tests (with `TestDef`: the Lancer comes in a later phase)
- A test unit with MaxDamage 9, MinDamage 3, Range 4: 9 at a gap of 0, 6 at 2 grid units, 3 at exactly 4; against PointArmor 1, 8, 5 and 2.
- Beyond the base Range (an elevation bonus that lets it fire from further): MinDamage.
- A multi-hit falloff attack: each hit by its own gap (the target moving between hits).
- The ruleset check's two refusals.

## Behaviour, goldens, perf
- **Goldens:** none may move (no attack has a falloff). A golden that moves is a bug: stop and report it.
- **Perf:** a hit without a falloff costs what it does now.

## Checks
- **While you work:** `cargo test --workspace --lib -- combat:: ruleset::` and `cargo test --workspace --test sim_combat`.
- **At the end, once each** (start them by about 35 of your calls; `cargo build` passing is not a check):
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time. The first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Running beside you
- **R2** moves the ruleset's tables to the heap: `crates/sim/src/ruleset.rs`, `ruleset/table.rs`, `crates/sim/tests/rules.rs` and the client's `data/live.rs`. Keep out of those (the ruleset check, `ruleset/check.rs`, is yours).
- **The entity phases** (Colonists buildings, then units) add defs under `crates/sim/src/defs/colonists/`, kinds to `kind_registry!` and client kinds. Keep out of those.

## Commits
- **One commit:** `M2: damage by distance (0531)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the first test is green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **The design:** don't change its rules or numbers. No closing-in behaviour. Don't add the Lancer.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 6 lines: the def; where the gap is measured and the damage computed; the rounding; the check; the tests; the checks and anything left.
