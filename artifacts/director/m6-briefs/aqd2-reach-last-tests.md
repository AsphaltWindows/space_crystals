# Task AQd2: The acquisition reach's last red tests: 8 scenes on the old geometry, and one perf scene

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 70 tool calls, a hard limit.** Each call carries everything read so far, so find lines with `grep -n` and read only those.

## Start
Your worktree is on a branch from master. First merge `aq-integration` into it: `git merge -F <message file> aq-integration`. Write the message with the Write tool, ending with the two attribution lines. That branch holds the whole acquisition reach so far (phases AQ, AQb, AQc, AQc2 and AQd), and every golden passes on it.

## Where things stand
- **The acquisition reach** (`systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle`, the **Acquisition reach** paragraph) is `orders::world::scan::Acquisition`.
  - **The rule:** the larger of the unbuffed SightRange − 1 GU (tunable `tuning.orders.acquisition_sight_inset_gu`) and the weapon Range + half the Silhouette's shorter side, from the unit's centre to the target's edge.
  - **Before it,** units acquired within their SightRange from the centre.
  - **Now** a Peacekeeper acquires nothing out of its Range. A Guard's reach is 256 su, more than its Range.
- **The test helpers** (AQd, `crates/sim/src/testing/reach.rs`): `sc_sim::testing::acquisition_reach(kind)`, `acquisition_reach_on(kind, source, target)` and `at_reach(kind, edge, dir, margin)`.
- **Rules are the process's** (`sc_sim::ruleset`): a test can't tune one by itself. `crates/sim/tests/rules.rs` is the model of a test program of its own:
  - its games send `DebugCommand::SetRules` (see its `duel` and `RuleField`);
  - each test holds `one_at_a_time()` for all its games.
- **8 scenario tests are red,** because their scenes need units that acquire beyond their Range. AQd found the reasons:
  - **The ledge test,** `attack_move_reach::a_firing_position_just_before_a_step_down…`, needs a unit whose stats no unit has. With the inset at 0 its Peacekeeper scene works unchanged.
  - **The 5 corridor tests** leave room for only one rear unit. That room lies between the 3 GU of the "near the target" rule, inside which the Failure rule doesn't fire, and the reach. The 5 are `attack_move_reach::in_a_corridor_the_units_behind_give_up_their_chase_once`, and in `attack_behind_friends/` the no_room layouts: the four Peacekeepers' Attack, the AttackMove corridor, the narrow passage and the eight Sabres.
  - **The two Peacekeeper AttackMove columns** in `attack_behind_friends/main.rs`. AQd's switch of them to Agents is unverified and uncommitted: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/aqd_main_agents.patch`.
- **One perf scene fails** on the reach: `structures_perf::four_bases_and_400_units` (`crates/sim/tests/structures_perf.rs:350`, "the small armies' bases fall").
  - At tick 6300, 79 structures are destroyed and player 2 still has one; master's game ends at tick 2300 with all 80 destroyed.
  - Run it with `cargo test -p sc_sim --release --test perf structures_perf -- --ignored --nocapture --test-threads=1`.

## Goal
1. **The 8 scenes, on the old geometry (the Director's decision).**
   - **What moves:** the ledge test and the 5 corridor tests move, unchanged, into a new test program of their own, `crates/sim/tests/reach_inset/`.
   - **How it runs:** every game in it plays on the built-in rules with `acquisition_sight_inset_gu` at 0, set by a SetRules in its first tick, holding `one_at_a_time()` as `rules.rs` does.
   - **Why it may:** their rules (the Failure rule in a corridor, the firing position before a step down) don't depend on the reach. With the inset at 0, a Peacekeeper acquires beyond its Range, as their scenes need.
   - **Each moved test says so,** in one comment line.
   - **Reuse their helpers** with `#[path]` modules, not copies. If a helper module can't be shared, move only what the tests need.
   - **The two AttackMove columns:** apply AQd's patch and run them. If the Agents keep what the tests check, keep them, and rename the tests and their comments, which still say Peacekeepers. If not, move them with the others.
2. **`structures_perf`:**
   - find which unit no longer acquires the last base;
   - re-tune the scene so that every base of the small armies falls, as its assertion says, the way AQc re-tuned the goldens (a move, or an AttackMove or Attack at a named tick);
   - keep its measurements comparable.
3. **If budget remains,** move the reach numbers AQb wrote by hand to `at_reach`. They are in `behaviours_idle`, `attack_reveal`, `structures_vision`, `target_lost`, `behaviours_travel` and `attack_move_leash`.

## Tests
By 60% of your budget, run the full gate:
- fmt;
- clippy with `-D warnings`;
- `cargo test --workspace --no-fail-fast` to the end;
- the seed sweep;
- `structures_perf` and `drones_perf` in release, as above. Report `drones_perf`'s whole-tick means: on a loaded machine the Director saw 0.389 → 0.968 ms, likely noise.

Nothing may fail.

## Don't
- Don't change the reach's rule, the goldens, or the code outside the tests.
- Don't edit anything under `artifacts/`.

## Report
At most 8 lines: where each of the 8 tests went, the perf scene's fix, the hand-placed numbers moved, `drones_perf`'s timings and the gate's result.
