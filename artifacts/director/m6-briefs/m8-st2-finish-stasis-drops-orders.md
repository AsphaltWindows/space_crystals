# Task M8-ST2: finish M8-ST (a unit put in stasis drops its orders; orders to a unit in stasis refused: the sim): build, test, fix, check

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, the sections "How you work" and "M6 in the ruleset's form (T101): your checklist": their rules on reading, tests, comments, context and handoff apply. Then M8-ST's brief, for its goal, design, map, tests and rules: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m8-st-stasis-drops-orders.md` (skip its "Your first command"). Don't read `ARCHITECTURE.md`, the plans or other briefs. **M8-ST spent 154k of context in 94 calls: keep yours tight.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); **don't read the whole diff**: read what an error or a failing test points at. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -60`). Start no timers or sleeps of your own. **Compile after each fix; amend after each step that compiles.**

## Your first command
Your worktree starts at origin/master. Bring in M8-ST's work in progress (one commit, `abed481a`), seed your build cache from its worktree (idle; built with that commit but for three unused imports removed after), and build, in the background:
`git cherry-pick abed481a && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aa70c217d392c7546/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## What M8-ST wrote (its report; it built with `--all-targets` before the imports' removal; **no test has run**)
- **The drop**: `crate::stasis::drops_orders` (`stasis.rs`) drops the current order and the queue, in order, stops the move (momentum zeroed), resets the idle engagement and disengages the attack; `Sim::stasis` (`sim/stasis.rs`) calls it and raises one `SimEvent::OrderDropped` per order, so every source goes through it. Kept: a vehicle deploy that has started (`Orders::deploying`, burrow and surfacing too), modes, toggles, transformations (not orders). `preserve_clears` and `breaks_channel` deleted; their calls in `cast_on.rs` (`step_casts`) and `modes.rs` (`use_ability`) simplified. A Shroud broken by a stasis now raises its `OrderDropped` (it is an order).
- **The gate**: `Sim::check_order` (`gate/orders.rs`) leaves out the units in stasis, refusing `Reject::InStasis` when every unit is; `Sim::can_cast` (`casts.rs`) likewise for area casts. Disable untouched.
- **Docs**: done (`stasis.rs`, `cast_self.rs`, `command.rs`, `modes.rs`, `casts.rs`, `docs/architecture/combat.md`).
- **Tests added**: `cast_self/tests.rs`: `a_move_given_in_its_stasis_is_refused_and_a_group_leaves_it_out`, `a_stasis_from_any_source_drops_its_orders` (with a unit with no orders: no event); `stasis/tests.rs`: `a_stasis_shield_on_an_enemy_attack_moving_leaves_it_idle_still_auto_targeting`; `stasis/tests/paused.rs`: `a_raised_riot_shield_stays_raised`. **Changed**: `cast_self`'s `it_is_held_…` and `a_press_behind_queued_orders_…` (the drop events); `a_move_given_in_its_stasis_runs_after_it` and `a_stasis_shield_on_it_leaves_its_orders_to_resume` replaced; `untouched.rs`' three orders-resume tests replaced by `its_own_orders_are_dropped_and_it_is_idle_after_the_stasis` and `an_order_given_in_stasis_is_refused`; `paused.rs`' `a_repairer_in_stasis_repairs_nothing` became `a_repairer_in_stasis_drops_its_repair`.
- **Its suspects**: other lib tests that put a unit with live orders in stasis (`anchor`, `relay`, `regeneration_field`, `ability_cooldown`, `testing/invariants/frozen.rs`); the `paused()` helper's cast path in the repair test (`a_vehicle_in_stasis_is_not_repaired` should still pass: the repairer's order is kept).

## Goal, in this order
1. **Build** and fix its errors and warnings. Amend.
2. **The tests green**: `cargo test -p sc_sim --lib -- stasis cast_self disable`, then `cargo test -p sc_sim --lib` whole, then `cargo test -p sc_sim --test sim_gdo_colonists` and `--test sim_cults` (Shroud), fixing what fails: a test that expected orders to resume after a stasis follows the new rule (name each in your report); a wrong rule: fix the code as M8-ST's brief says. Amend after each.
3. **The end checks, once each**: `cargo test --workspace --no-fail-fast` to the end (the AI's and the client's tests included); `cargo test --workspace --test sim_golden` (**a moved golden goes to the Director**: report which and why; re-bless none); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M8-SQ2b2** (the client: `crates/game/src/command_ui/`, `crates/game/src/interface/`, `crates/game/tests/commands/`). **The client is not yours**: don't touch `crates/game`; if a client test fails because of the new rule, name it in your report.

## Commit
Amend M8-ST's commit as you go; at the end its subject is `M8-ST: a unit put in stasis drops its orders, whatever the source; orders to a unit in stasis are refused (0584)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The client** (`crates/game`), **the AI's play**, **the looks**.
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only M8-ST's commit, which is yours to finish.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: what failed and what you fixed (tests changed, named); the checks (each, green or not; goldens moved, if any); anything left. Then **Handoff**, at most 5 lines, for the client (events, refusals) and MQ8 (invariants).
