# Task R9: The garrison holder, for a structure and a vehicle

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work", "M6 in the ruleset's form (T101): your checklist" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 80 tool calls, a hard limit.**

This is a refactor before **GB** (the GDO Bunker, a garrison structure) and **CB** (the Cults' Bastion, a garrison vehicle). Today a garrison can only be a structure. You make one holder that serves both, and prove the vehicle side on the Bastion. No golden may move.

## Why
- **The design:**
  - `systems/mechanics/garrisoning.md`, all of it: its Parameters, its Rules (every garrison), and its Archetypes (the Garrison structure, the Garrison vehicle);
  - `factions/cults/units/bastion.md > Garrisoning`, with its placeholder stats.
- **The audit:** `artifacts/director/x4-mechanics-audit.md > Garrisoning`, its "For a moving holder, the Bastion": the shape, with the file and line of every part. Its line numbers may have moved.
- **What comes next:** `artifacts/director/m6-plan.md`: `#### GB: The Bunker and the First Aid Tent`, for the Bunker's rows.

## Goal
1. **One `HoldDef` on `ObjectDef`,** as `energy` is. It takes over `holds` and `occupants_fire` from `StructureDef` (`holding.rs`, `combat/occupants.rs`). Every holder that has them now moves to it, and keeps every value.
2. **The fire:** occupants fire from any holder whose `HoldDef` lets them, building or vehicle.
   - Key the fire on the holder's def, or merge `Place::Building` and `Place::Carrier` into one place: the audit's two ways. Choose the one that keeps `Place` hashing as now.
   - A carrier's passengers (the Subterranean Transport's) still don't fire.
3. **A vehicle holder,** by `systems/mechanics/garrisoning.md > Archetypes` (the Garrison vehicle):
   - **entry:** the carrier's boarding: any side, within Proximity, following it as it drives;
   - **exit:** all at once around it, at `carry::ring_spots`;
   - **destroyed:** an `on_destroyed: EvacuateFootprint | EvacuateWhereStood | Die` parameter, in place of the carrier's fixed `passengers_die`, so that:
     - structures evacuate their footprint, as now;
     - the Bastion evacuates where it stood;
     - the Transport's passengers die, as now.
   - **the geometry:** range is measured from the holder's edge (`Shape::of(holder)`) while it moves. Check that the threat code (`with_occupants` in `combat/targeting.rs`) doesn't assume a building, and fix it if it does.
4. **The Bastion as its proof:**
   - give its def the Garrison vehicle's `HoldDef`, by `factions/cults/units/bastion.md > Garrisoning`: its capacity, who, the weapons inside (a Recruit fires the Militant's attack, Militants and Gunners with +1 grid unit of Range, Disciples and illusions don't fire), fire while it moves, the protection, Eject All, and the sight;
   - if its def isn't in the code, add it from the doc's placeholder stats;
   - test it with the debug spawn. Don't make it trainable: the Chop Shop's recipe is CB's.

## Tests
- **Unchanged:** every garrison, occupant-fire, evacuation and carrier test.
- **New, on the Bastion:**
  - infantry board it from any side, and while it drives;
  - its occupants fire while it moves, from its edge, with the weapons the doc gives each;
  - occupants can't be targeted;
  - Eject All brings them out around it;
  - destroyed, they come out alive where it stood;
  - the sight.
- **The goldens:** none moves. `cargo test --workspace --test sim_golden`.
- **Checks:**
  - `cargo test -p sc_sim --lib`;
  - the test programs with the garrison, carrier, transport and Cults tests (`grep -lE 'garrison|carr|transport|cults' crates/sim/tests/sim_*.rs`);
  - `cargo test -p space_crystals` and `cargo test -p sc_ai`, if they read `holds`;
  - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
- **Perf:** don't run it. Keep the per-tick loops' shape; the Director runs the A/B.

## Hash tags
State that is hashed must hash the same as before. A new hashed field hashes only while present. Take the next tag above the highest in its namespace, as you find it in the code, and name it in your report.

## Running beside you
Check `git log --oneline -10 master` at your start, and `artifacts/director/plan.md > In progress`.
- **R8** (the builder part, and one HP restoration module): `UnitDef`, `StructureDef` (a new `heals`), `repair.rs`, `regeneration.rs`, `buffs.rs`. Your `StructureDef` edits may touch the same struct: rebase onto master if it merges while you work.

## Don't
- **GB's and CB's parts:** the Bunker, the Chop Shop's recipe, the Bastion's training and tech prerequisite, and the client.
- **Rules:** no rule or value changes for any holder that exists now.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- **Commit early:** one commit per goal is good. Once a goal's tests pass, commit, and amend as you go. If the budget message comes before anything is green, commit as WIP anyway.

## Report
At most 6 lines:
- the def: `HoldDef`'s shape, and the holders moved to it;
- the fire: which way you chose, and why;
- the vehicle holder: entry, exit and destruction, and what the threat code needed;
- the Bastion: its def, and the tests;
- the goldens (none moved?), the hash tags you used, and placeholders for the Director to file as questions;
- a handoff for GB and CB.

Commit in your worktree: `R9: one garrison holder, for a structure and a vehicle; the Bastion's garrison`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
