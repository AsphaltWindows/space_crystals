# Task AQe2: Finish AQe: its ignored test, 0497 if it is missing, the goldens and the gate

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on phases, reading, tests, comments, budget and handoff apply. **This is a mechanic phase, in `crates/sim`. Your budget is 80 tool calls, a hard limit.**

## Start
Your worktree is at master. AQe's work is on branch `worktree-agent-a231bbe9e68a494fc`, rebased on master: run `git merge --ff-only worktree-agent-a231bbe9e68a494fc`. AQe's brief is `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/aqe-attack-response-and-effective-range.md`: its design sections, Goal, Tests and Don't apply to you.

## Where things stand
AQe built 0499's attack response; `git log -1` describes it. It ran out of budget before three things:
- **One test is ignored:** `units_on_hold_or_attack_moving_dont_answer_a_hit`, in `crates/sim/tests/behaviours_idle.rs`: "its AttackMove scene fails its hit or arrival check". Its commit message counts it among the tests.
- **0497** (AQe's brief, Goal 2): its commit doesn't mention it. Check whether it is built and tested.
- **The goldens and the full gate** were never run.

## Goal
1. **The ignored test:** find whether its scene or the code is wrong, fix that, and un-ignore it.
   - An attack-moving unit doesn't answer a hit as an idle one does (`systems/controls/behaviors.md > BaseAutoTargeting > Responding to attack while idle`).
   - AttackMove's own acquisition still applies to it.
2. **0497,** if it is missing: AQe's brief, Goal 2, with its two tests (Verification 3 and 4).
3. **The goldens:** `cargo test --workspace --test sim -- golden`. Then AQe's brief, Goal 3:
   - remove `syndicate_vs_gdo`'s `CHARGE` if its Guards now charge by themselves;
   - re-bless each golden that moved (`SC_BLESS=1`), with a one-line reason each in your report;
   - never weaken a check.
4. **The full gate,** green.

## Don't
- AQe's brief's Don't list applies.
- Don't edit anything under `artifacts/`.

## Report
At most 8 lines:
- what was wrong with the test, and the fix;
- 0497: built by AQe, or by you, and its tests;
- each re-blessed golden, and why it moved;
- the gate's result.
