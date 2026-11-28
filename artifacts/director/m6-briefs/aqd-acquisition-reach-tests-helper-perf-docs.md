# Task AQd: The acquisition reach's last scenario tests, a shared reach helper for tests, the perf scenes and the docs

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 90 tool calls, a hard limit.** Each call carries everything read so far, so find lines with `grep -n` and read only those.

## Start
Your worktree is on a branch from master. First merge `worktree-agent-a2a3498b20db2e6fb` into it: `git merge -F <message file> worktree-agent-a2a3498b20db2e6fb`. Write the message with the Write tool, ending with the two attribution lines. The branch holds AQ's work and AQb's, and the merge has no conflicts.

## Where things stand
- **AQ** built the acquisition reach (`systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle`, the **Acquisition reach** paragraph).
  - **The reach** is `orders::world::scan::Acquisition` (`crates/sim/src/orders/world/scan.rs`): `Acquisition::of(kind, attrs)`, then `.radius(source, target)`. It is the larger of the unbuffed SightRange − 1 GU (tunable `tuning.orders.acquisition_sight_inset_gu`) and the weapon Range + half the Silhouette's shorter side. It runs from the unit's centre to the target's edge.
  - **Before AQ,** units acquired within their SightRange from the centre: 5 GU for Guards and Peacekeepers.
- **AQb** (commits `5531d1a3` and `e366a83f`) updated 22 scenario tests to the reach and found no regression in the code.
  - **The pattern:** a Peacekeeper's reach is its Range + 12 su, so it acquires nothing out of Range. A Guard's reach is 256 su, more than its Range, so a Guard still chases. AQb rebuilt chases out of Range with Guards or an Agent.
  - **The reach numbers** AQb wrote into those tests are by hand. `tests/behaviours_soak.rs` has its own `acquisition_radius`, computed independently of the sim's, for its invariant.
- **Left red by AQb, 8 tests whose scenes need a unit that acquires out of Range:**
  - `attack_move_reach::in_a_corridor_the_units_behind_give_up_their_chase_once` (design change 0235's "four Peacekeepers"): the rear ones never have the building in reach, so they never take it.
  - `attack_move_reach::a_firing_position_just_before_a_step_down…`: AQb found that it needs a unit that acquires out of Range and whose Range + 1 + corner exceeds its sight, and no unit has those stats.
  - **6 in `attack_behind_friends`** (two Peacekeeper columns, and the no_room layouts): the rear units notice the building only inside Range.
- **The perf scenes:** AQb measured `behaviours_perf`'s "battle" at 0.30 ms (master: 1.19 ms) and "winners going on" at 0.000 ms (master: 0.085 ms). Its battle likely no longer happens.
- **Another phase, AQc, owns the goldens** (`crates/sim/tests/golden/`). AQc runs beside you on its own branch, and the Director merges the two.

## Goal
1. **A shared reach helper for tests** in `sc_sim::testing` (`crates/sim/src/testing.rs`, or a module under `testing/`). It gives a unit's acquisition reach against a target from the sim's own `Acquisition`, so that no test copies the rule. Add a placement helper too, if the tests need one: a point just inside, or just outside, a unit's reach.
   - **Use it** in the tests below, and wherever AQb's two commits wrote a reach by hand (read their diffs: `git show --stat`, then `git show <commit> -- <file>`). Then the next change to the reach moves no scene.
   - **Keep `behaviours_soak`'s own `acquisition_radius`:** its invariant checks the sim against an independent computation.
2. **The 8 tests: rebuild each scene so that it keeps what it checks.**
   - **Prefer a real unit whose reach exceeds its Range** (a Guard, an Agent), as AQb did.
   - **Where no real unit makes the scene,** set `acquisition_sight_inset_gu` in that test's tuning (find how a test sets a tunable with `grep -rn 'tuning' crates/sim/src/testing/builder.rs`), with a comment saying why.
   - **Retire a test only if its rule is gone from the design.** Name it in your report: the Director decides.
   - Never weaken an assertion just to pass.
3. **The perf scenes:**
   - Rebuild the scenes of `behaviours_perf`'s "battle" and "winners going on" so that the battle is fought again, as their comments describe.
   - Add a check that it is fought (for example, that units die within the measured ticks), so that no scene goes quiet unnoticed.
   - Look the same way at the other perf files whose scenes rely on units acquiring each other (`ls crates/sim/tests/*perf*`).
4. **The docs:**
   - `docs/architecture/behaviours.md` (lines 84, 86 and 104), `docs/movement.md:131` and `docs/architecture/object-model-holding.md:351` still say that units scan their SightRange.
   - Describe the reach once, in `behaviours.md`, citing the design section, and point the other two to it.
   - Say in that paragraph that tests place units with the new helper.

## Tests
- Run the tests you touch as you work.
- **By 60% of your budget, the full gate:**
  - fmt;
  - clippy with `-D warnings`;
  - `cargo test --workspace --no-fail-fast` to the end;
  - the seed sweep.
  
  Only the ten goldens AQc is fixing may fail, in `cargo test -p sc_sim --test golden` and the client's `--test replay`.

## Don't
- Don't change the reach's rule. A question about it goes in your report.
- Don't touch the goldens: they are AQc's.
- Don't build 0497's effective Range (a garrison's +1 GU in the reach). That is phase AQe.
- Don't edit anything under `artifacts/`.

## Report
At most 10 lines:
- the helper: its name, and the tests that use it;
- each of the 8 tests: how its scene was rebuilt, or why it should be retired;
- the perf scenes, and their checks;
- the docs;
- the gate's result.
