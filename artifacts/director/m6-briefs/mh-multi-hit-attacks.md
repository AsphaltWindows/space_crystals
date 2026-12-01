# Task MH: multi-hit attacks (design changes 0521 and 0522)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, budget and handoff apply. **Your phase is a mechanic.** **Your budget is 80 tool calls, a hard limit.**

## The design
- `systems/combat.md > Firing > Multi-hit attacks`, and the sections it relies on: `> AttackAttributes`, `> AttackSpeed`.
- **The change entries,** with their readings and Verification:
  - `artifacts/designer/changes/0521-multi-hit-attacks.md`;
  - `artifacts/designer/changes/0522-upgrades-per-damage-instance.md`.
- **In short:**
  - An attack has a HitCount and a HitInterval; a HitCount of 1 is today's attack.
  - Firing holds HitCount deliveries. The last is at Firing's end, and the others come HitInterval apart before it.
  - A delivery is what the end of Firing does today for the AttackType: damage lands, or a projectile spawns.
  - Each delivery is its own damage event: armour, the minimum damage, overkill and the AoE share apply per hit.
  - There is one target per sequence. If it dies partway, the remaining deliveries are wasted. An instant hit lands on nothing and no further projectile spawns; projectiles in flight and location-locked deliveries go on.
  - Under AttackSpeed, the HitInterval scales with the cycle, to at least 1 frame.
  - 0522: an attack upgrade's bonus is added per delivery. No attack upgrade exists yet, so this is only where the bonus will go.

## As built
- **The attack cycle:** `crates/sim/src/combat/phases.rs` and `combat/phases/effects.rs` (`fire`, `strike`: what the end of Firing does).
- **Damage:** `combat/damage.rs` (`release`), `combat/area.rs` (AoE), `combat/projectiles`.
- **Lock and speed:** `combat/target_lock`, `combat/attack_speed.rs`.
- **Definitions:** an attack's def is in `crates/sim/src/defs` (grep `FiringDuration` or `firing`). The ruleset's checks are in `crates/sim/src/ruleset/check.rs`, with tests in `ruleset/check/tests.rs`.
- **Docs:** `docs/architecture/combat.md`. Grep it for "Firing"; don't read it whole.

## Goal
1. **The defs:** HitCount (default 1) and HitInterval (frames) on an attack's def.
   - Every existing attack is HitCount 1 and behaves exactly as now.
   - The ruleset check refuses a def whose FiringDuration can't hold its deliveries, naming the def, with a test beside the others.
2. **The deliveries,** for every AttackType: FullyConnected, HeadDisjointed, TailDisjointed and DoublyDisjointed.
   - Each delivery does what the end of Firing does today, emits the same events, and is its own damage event.
   - **The state:** derive the delivery ticks from Firing's own clock if you can, rather than adding state. If you add state, it must be saved and hashed, and an existing attack's state must hash the same bytes as today.
3. **Wasted deliveries and AttackSpeed,** as the design says.
4. **Tests,** with a test def, since no unit uses it yet:
   - 0521's Verification: HitCount 3, HitInterval 2, FullyConnected, 10 per hit against PointArmor 2 gives three hits of 8, at Firing's end − 4, − 2 and its end;
   - a target dead after the first hit: the other two land on nothing, and the attacker still goes through Cooldown and Reload;
   - a projectile attack spawning one projectile per delivery;
   - a TailDisjointed attack delivering to its locked spot after its target dies;
   - AoE per delivery;
   - AttackSpeed scaling the interval.
   Find how other combat tests build a def of their own (`combat/testing.rs`, `crates/sim/tests/combat_*`).
5. **The docs:** the paragraph on Firing in `docs/architecture/combat.md`.

## Behaviour, goldens, perf
- **Goldens:** none may move. Every existing attack is single-hit, so a golden that moves is a bug: stop and report it.
- **Saves:** they read and write as today; check with the round-trip tests (`grep -rln 'round_trip\|roundtrip' crates/sim`).
- **Perf:** the single-hit path stays as cheap as now. The Director A/Bs `behaviours_perf`, `attack_move_perf` and `structures_perf` at the merge.
- **The client:** no change, unless an event it reads changes shape; then only that.

## Checks
- **While you work:** the combat programs (`cargo test --workspace --test sim_combat`) and `cargo test --workspace --lib -- combat::`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo test --workspace --test sim_golden`;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time. The first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Running beside you
**VQ** is fixing arrival in `crates/sim/src/movement/` and `crates/sim/tests/vehicles/`. Keep out of those.

## Commits
- **One commit:** `MH: multi-hit attacks (0521, 0522)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once item 2 is green for FullyConnected, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **The design:** don't change its rules or numbers. Don't give any unit a HitCount above 1: the Slinger's and the Skysling's values are still to come, and the user is still designing the Colonists' units.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the defs and the check;
- the deliveries: where, and how their ticks are found;
- wasted deliveries and AttackSpeed;
- the tests;
- the hash, the saves and the goldens;
- the checks;
- anything left.
