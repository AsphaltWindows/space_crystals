# Task MH2: a multi-hit attack spends ammo and surges once per cycle (design change 0532)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, budget and handoff apply. **Your phase is a mechanic.** **Your budget is 45 tool calls, a hard limit.**

## The design
- `systems/mechanics/multi_hit_attacks.md` (moved out of `systems/combat.md`), its rules on ammo and charge, the burst round the attacker and the lead-in;
- `systems/mechanics/aircraft_landing.md > Rearming archetypes`: one round is one attack cycle;
- **the change entry** `artifacts/designer/changes/0532-multi-hit-ammo-burst-lead-in.md`, with its Verification. In short:
  1. **Ammo and charge: one per cycle**, not per delivery. An aircraft's ammo counts salvos. A unit with charged attacks (the Laser Battery's surges) draws one attack's charge per cycle. Spent with the first delivery; a cycle needs one round to start.
  2. A burst round the attacker keeps blasting after its target dies: as built.
  3. The lead-in is 1 frame: as built.

## As built (multi-hit merged in `6edeb689`)
- `crates/sim/src/combat/phases.rs`: `deliver` is one delivery, and it spends a round (`Shooter::spends_rounds`, `Volley::rounds`, about line 212) and a surge (`Volley::surges`, about line 246) on every delivery; `delivers_early` finds the early deliveries from Firing's clock; `end` makes the last.
- The tests: `crates/sim/src/combat/phases/tests/multi_hit.rs`, and the ruleset check's in `crates/sim/src/ruleset/check/tests.rs` (`a_multi_hit_attack_s_firing_holds_its_hits`).
- Ammo and rearming: `crates/sim/src/aircraft.rs`, `crates/sim/src/landing/`. Surges: `crates/sim/src/surge.rs`.

## Goal
1. **One round and one surge per cycle,** spent with the cycle's first delivery, whichever tick that is (with HitCount 1, the only delivery, as now). Find it from Firing's clock as `delivers_early` does; add no state if you can. If you must add state, it is saved and hashed, and an existing attack's state hashes the same bytes as today.
2. **Every other delivery of the cycle** still deals its damage (a surge's damage on each, if the attack has surges) and spawns its projectile, as now.
3. **Tests,** in `multi_hit.rs` or beside the aircraft's ammo tests, with test defs (no unit of the design has a multi-hit attack with ammo or surges):
   - 0532's first Verification item: a test aircraft with 4 ammo and HitCount 3 fires 4 full salvos (12 hits) before it returns to rearm, and its rearm takes RearmTimePerAmmo × 4;
   - a multi-hit attack with surges draws one surge's charge per cycle;
   - 0532's second item, if MH's tests don't already have it: a burst centred on the attacker, HitCount 3, its target killed by the first blast; the second and third still go off and damage what is in the radius;
   - the third item (HitCount 3, HitInterval 2: Firing 4 refused, Firing 5 accepted), if the ruleset check's test doesn't already cover it.
4. **The docs:** the multi-hit paragraph of `docs/architecture/combat.md` (grep it for "Multi-hit"), and the doc of what you change.

## Behaviour, goldens, perf
- **Goldens:** none may move. No unit with ammo or surges has a multi-hit attack, so a golden that moves is a bug: stop and report it.
- **Saves:** read and written as today.
- **Perf:** the single-hit path stays as cheap as now.

## Checks
- **While you work:** `cargo test --workspace --lib -- combat::` and the combat and air programs (`cargo test --workspace --test sim_combat`, `--test sim_air`).
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time. The first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Commits
- **One commit:** `MH2: a multi-hit attack spends ammo and surges once per cycle (0532)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- If the budget message comes before the end, commit what you have, marked WIP, and list what is left.

## Don't
- **The design:** don't change its rules or numbers, and give no unit a HitCount above 1.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 6 lines: where the round and the surge are spent now, and how the first delivery is found; the tests; the hash, the saves and the goldens; the checks; anything left.
