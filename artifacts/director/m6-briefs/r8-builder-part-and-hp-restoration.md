# Task R8: The builder part, and one HP restoration module

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work", "M6 in the ruleset's form (T101): your checklist" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 75 tool calls, a hard limit.**

This is a refactor before **GB** (the Field Engineer's Bunker and First Aid Tent). It changes no gameplay, so no golden may move, with one addition: the Healing area's step (Goal 3), which nothing live uses yet.

## Why
- **The design:** `systems/mechanics/hp_restoration.md`, all of it: Repair (by a repairer), the Healing area with its docked service, and Regeneration.
- **The audit:** `artifacts/director/x4-mechanics-audit.md`: its `### HP restoration`, and its builder-part lines (search `builder part` and `worker.rs:98`).
- **What comes next:** `artifacts/director/m6-plan.md`: `#### GB: The Bunker and the First Aid Tent` and `### T99. The Field Engineer's buildings`. The Field Engineer is a worker that gathers nothing.

## Goal
1. **The builder part:**
   - `builds` and `shares_builds` move out of `WorkerDef` (`crates/sim/src/defs/units/worker.rs`) onto `UnitDef`, as `repairs` moved in M5's N9. A unit then builds without gathering.
   - `WorkerDef::crystals` stays mandatory for a worker that gathers.
   - Every reader goes to the new place: construction, placement, the orders' gates, the capability registry, the AI, and the client's panels.
   - Every unit builds what it built before. Don't make the Field Engineer live: it is GB's.
2. **One HP restoration module:** the four codes become one module, `crates/sim/src/hp_restoration.rs` (or a folder of that name), one part per archetype of the doc:
   - **Repair:** `repair.rs` and its `repair/` folder, moved as they are;
   - **Regeneration:** one regenerate function for both rates, a flat HP/s and a share of MaxHP:
     - the share is `regeneration.rs`'s `regenerate`, with its callers in `network.rs` and `sim/expansions.rs`;
     - the flat rate is the HP part of `step_object` in `buffs.rs`, for the Shrine's buff;
   - **The docked service:** `repair_on` in `economy/supply_run.rs`, the Supply Chopper restored on its Supply Tower.
   - **`StructureDef::heals: Option<HealDef>`** describes the Healing area and its docked variant: who, the radius, the rate, and whether it is docked (the audit's shape). The Supply Tower's docked repair reads it from its def.
   - **The goldens:** keep each f32 operation in the order it is done now, or a golden moves. If one moves, find the reordering and undo it; don't bless it.
3. **The Healing area's step**, by the doc's rules:
   - it heals the eligible units whose centre is within the radius;
   - several sources don't stack: the highest applies;
   - only units on the map: not those inside a building or a carrier;
   - only once the structure is complete.
   - Give the First Aid Tent its `heals` from `factions/gdo/structures/first_aid_tent.md > Healing` if its def is in the code; if it isn't, test with a structure def of the tests' own.
   - Where the step runs in the tick is yours, after the buffs (T99). Name the phase in your report.

## Tests
- **Unchanged:** every test of repair, regeneration, the Shrine's buff, the Supply Chopper's docked repair, construction and placement. Move a test with its code where it belongs, without changing what it checks.
- **New, for Goal 3:**
  - a unit in range heals at the rate, and one out of range doesn't;
  - two sources heal at the higher rate, not the sum;
  - a unit inside a carrier isn't healed;
  - a structure under construction heals nobody;
  - only the eligible units are healed (the doc's "who").
- **The goldens:** none moves. `cargo test --workspace --test sim_golden`.
- **Checks:**
  - `cargo test -p sc_sim --lib`;
  - the test programs with the repair, regeneration, buff, supply and construction tests (`grep -lE 'repair|regen|buff|supply|construction|builds' crates/sim/tests/sim_*.rs`);
  - `cargo test -p space_crystals` (the panels read `builds`), and `cargo test -p sc_ai`;
  - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
- **Perf:** don't run it. Keep the per-tick loops' shape; the Director runs the A/B.

## Hash tags
State that is hashed must hash the same as before. If Goal 3 needs a new hashed field, it hashes only while present. Take the next tag above the highest in its namespace, as you find it in the code, and name it in your report.

## Running beside you
Check `git log --oneline -10 master` at your start, and `artifacts/director/plan.md > In progress`.
- **ST2c and GPb** (in the Director's gate): placement's site check (`placement/site.rs`) and the client's placement. Rebase onto master if they merge while you work.
- **QA2:** screenshots only, no code.

## Don't
- **GB's parts:** the Field Engineer, the Bunker, the Tent's construction, and the client's Construct menu.
- **Rules:** no rate, radius or rule changes.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- **Commit early:** one commit per goal is good. Once a goal's tests pass, commit, and amend as you go. If the budget message comes before anything is green, commit as WIP anyway.

## Report
At most 6 lines:
- the builder part: where `builds` lives now, and its readers;
- the module: its parts, and what moved where;
- the Healing area's step: its phase, the Tent's def or the test def, and the tests;
- the goldens (none moved?), and the hash tags you used;
- placeholders for the Director to file as questions;
- a handoff for GB.

Commit in your worktree: `R8: the builder part on UnitDef; one HP restoration module, with the Healing area`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
