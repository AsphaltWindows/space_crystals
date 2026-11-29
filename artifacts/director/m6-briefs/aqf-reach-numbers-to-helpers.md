# Task AQf: The tests' hand-placed reach numbers through the reach helpers

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 35 tool calls, a hard limit.** This is a cleanup of tests, with no change in behaviour.

## Why
- **The acquisition reach:** a unit acquires within one radius per type, `orders::world::Acquisition` (`systems/controls/behaviors.md > BaseAutoTargeting`).
- **The helpers:** `crates/sim/src/testing/reach.rs` gives the sim's own radius to tests, so that a test places its units by it, not by a copy of its rule:
  - `acquisition_reach(kind)`;
  - `acquisition_reach_on(kind, source, target)`;
  - `at_reach(kind, edge, dir, margin)`.
- **What's left:** when the reach was built, six test files were set to it by hand, with distances worked out from the rule, such as `pos(&t, 1) + v(18.0 + 150.0 + 18.0, 0.0)`: half a Silhouette, a reach, half a Silhouette. If the rule or a unit's numbers change, those scenes no longer test what they say.

## The worklist
- `git show 5531d1a3 -- crates/sim/tests/{behaviours_idle,attack_reveal,structures_vision,target_lost,behaviours_travel,attack_move_leash}.rs` shows the 65 lines that set them. Later commits only touched these files' comments.
- All six files belong to the `sim_combat` test program.

## Goal
1. **Each distance that encodes a unit's acquisition reach** becomes a helper call:
   - `at_reach` for a position just inside or outside it;
   - `acquisition_reach` or `acquisition_reach_on` for a distance or a bound.
   Name the unit's kind in the call. Write the margin and the half Silhouettes the scene adds as named terms, not as a sum of literals.
2. **Each scene stays where it is.** Each helper value must equal the number it replaces, within 0.01 space units. Check this before you edit each file, with a temporary `assert!` or `eprintln!` that you remove afterwards. A test that would move fails your check: leave its number, and list it in your report.
3. **Not a reach:** a weapon's Range (`gu(3.0)` against a Guard's Range) or a SightRange that a test checks on its own. Leave those as they are.

## Tests
- `cargo test --workspace --test sim_combat` passes, with the same tests passing and ignored as before your change.
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Don't
- Don't change code outside these six files: no sim code and no helper. If a helper is missing, say so in your report.
- Don't move a scene, a tick or an assertion's bound beyond 0.01 su.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.

## Report
At most 4 lines:
- how many numbers now come from the helpers, per file;
- the numbers left, each with why;
- the `sim_combat` result.

Commit in your worktree: `Tests: the reach numbers of six combat tests through the reach helpers`.
