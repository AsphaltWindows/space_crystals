# Task VT: tests for two design answers, a glider losing its target and an unseen obstacle (design changes 0519, 0520)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 30 tool calls, a hard limit.**

Two design changes keep the game as built, and each gives a Verification to test. Neither needs a code change. If a test you write fails, that's a bug: keep the test, mark it `#[ignore = "bug: ..."]` with the bug's one-line description, and report it. Don't change the sim.

## 1. A glider that loses its target during its loop (0519)
- **The change:** `artifacts/designer/changes/0519-gliders-lose-target-out-of-vision.md`. The design is `systems/controls/command_behaviors.md > AttackingObject`, its rule 6: an Attack completes once its target leaves its owner's vision, and a glider gets no exception.
- **As built:** `a_target_inside_its_turning_circle_is_bombed` in `crates/sim/tests/air_doors/specter.rs`, ignored "pending a design question".
  - A Guard 230 su from the Specter, well off its heading, is inside its turning circle.
  - The Specter flies on until the Guard is outside its circle, then turns in (`crates/sim/src/movement/glider.rs`, module docs).
  - The loop carries it about 460 su from the Guard, beyond its 384 su sight, so the Attack ends at about tick 70.
- **The goal:** replace the ignored test with the two cases of 0519's Verification:
  - **a lone Specter** attacking that Guard loses sight of it during its loop and stops attacking: its Attack ends, and no bomb is dropped;
  - **with another unit of its owner spotting the Guard** (a unit standing near the Guard, out of the bomb's reach), it completes the run and bombs it.
  - Both use the existing setup (`bomb_run`). Name each test by what it shows, and correct its doc comment.

## 2. An obstacle the unit can't see (0520)
- **The change:** `artifacts/designer/changes/0520-discovery-by-sight-only.md`. The design is `systems/controls/behaviors.md > PathKnowledge`.
- **The rule:** bumping into an obstacle its owner can't see teaches the pathfinder nothing.
  - The unit re-plans on its owner's knowledge and runs into it again.
  - Its Move ends as failed once its re-plans run out, about 104 ticks.
- **As built:**
  - `crates/sim/tests/path_knowledge/` (`collision.rs`: an unseen structure is open ground for plans, but solid);
  - the smoke's tests (`crates/sim/tests/smoke/main.rs`): a unit sees nothing inside smoke;
  - a Move's re-plans and its failure (`MoveStatus`, the `failed_moves` helper).
- **The goal:** a test of 0520's Verification:
  - an enemy structure inside smoke, never seen;
  - a unit ordered to Move through it bumps into it, re-plans, and stops with its Move failed after about 104 ticks;
  - it never walks into the structure.
  - Put it with the path knowledge tests, or the smoke's if it fits them better.

## Checks
- `cargo test -p sc_sim --test <program>` for each program you add to: find it with `grep -l <module> crates/sim/tests/sim_*.rs`;
- the design citations test, since it checks test comments too: `cargo test -p sc_sim --test sim_game design_citations`;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
- One cargo command at a time, in the foreground; the first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Commits
- **One commit:** `VT: tests for a glider losing its target in its loop, and an unseen obstacle (0519, 0520)`. Every commit message ends with:
  Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit as each test goes green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **LK**, three looks in the client (`crates/game`). Keep out of the client.

## Don't
- **The sim:** don't change it.
- Don't edit anything under `artifacts/`. Don't run the full test suite.
- Don't kill processes, and don't leave cargo runs going when you report.

## Report
At most 5 lines:
- each test: its name, and passed, or failed and marked as a bug;
- any bug found, in a line;
- the checks;
- anything left.
