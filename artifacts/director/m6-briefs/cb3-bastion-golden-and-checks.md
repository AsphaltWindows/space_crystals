# Task CB3: Finish CB: the golden `cults_bastion`, the greyed R's test, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 40 tool calls, a hard limit.**

CB and CB2 built the Bastion (design changes 0485 and 0486) and stopped at their budgets. Its sim part is green, its client builds, and its panel snapshot is re-blessed. What is left is below, and nothing else. Their briefs are for reference only: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/cb-the-bastion.md` and `…/briefs/cb2-finish-the-bastion.md`.

## Start
- **Take their work:** your worktree is fresh from master, so `git reset --hard worktree-agent-a3bf74a446a7abf28`. That branch is master plus one WIP commit, rebased by the Director with no conflict.
- **State:** the client's lib tests and the Chop Shop tests pass. The committed tree wasn't rebuilt after CB2's last edits: `cargo fmt --all`, and the golden file's debug prints removed.

## Goal, in this order
1. **The golden `cults_bastion`** (`crates/sim/tests/golden/cults_bastion.rs`) fails, and has no `.json` yet.
   - **What CB2 found:**
     - the riders do fire on the move;
     - but "it crushed one" fails, because the enemy Recruits die to the riders before the Bastion reaches them;
     - and the Hands of Heaven hit it once in 500 ticks, so it isn't brought down.
     - CB2's last change, three more enemy Recruits at tiles (7, 5) to (7, 7), was never run.
   - **Re-stage the scene so that each check holds,** keeping every check and not loosening one. For example:
     - the Bastion first drives empty over enemy infantry and crushes one, before anyone boards;
     - then 2 Militants, a Gunner and a Recruit board it, and it drives at the enemy, its riders firing on the move;
     - enemy fire strong and close enough to destroy it in the scene's time, so that all four come out alive where it stood.
     - The debug commands have no kill (`Spawn`, `Remove`, `SetPosition`, `SetAutoTargeting`, `SetResources`), so the destruction must be a fight.
   - Bless it as m6-common's "Goldens" says, and give its final hash. The count stays at 46: GB3 adds a golden too, and the Director sets the final count at the merge.
2. **The greyed R's client test.** CB's `r_builds_a_bastion_once_a_machine_shop_stands` never reached the repo. Write it beside the Chop Shop's panel tests:
   - R is greyed with the hint "Requires a Machine Shop" while the player has no Machine Shop;
   - R is enabled once one stands.
3. **The controls doc:** CB2 regenerated it but didn't look. Check that its diff (2 lines) moves only the Bastion's and the Chop Shop's lines.
4. **The checks,** once each, at the end:
   - `cargo test -p sc_sim --lib`, including `data::` (the X2 round-trip) and the defs' tests for the new recipe;
   - the test programs with the garrison, carrier, Chop Shop and Cults tests (`grep -lE 'garrison|carr|chop|cults' crates/sim/tests/sim_*.rs`);
   - `cargo test --workspace --test sim_golden`: only `cults_bastion` is new, and none moves;
   - `cargo test -p sc_ai`: if a row moves, say which and why;
   - `cargo test -p space_crystals`, the lib and `--test game`. Its replay test counts the goldens, so it needs the new `.json`;
   - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- **Amend** the WIP commit as each part goes green, and at the end give it the final message, without the WIP mark: `CB: the Bastion, the Cults' Garrison on treads (0485, 0486)`.
- Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- If the budget message comes before the end, amend what you have and keep the WIP mark.

## Running beside you
- **GB3** (finishing the Bunker and the First Aid Tent): the GDO's files, the golden `gdo_bunker`, the panel snapshot and the controls doc. Only the generated files and the golden count overlap with yours; the Director merges them.

## Don't
- **The Bastion's rules,** beyond what a failing test needs; say where you change them.
- **QA shots:** a later QA pass takes them.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't leave cargo runs going in the background when you report.

## Report
At most 6 lines:
- the golden: how you re-staged it, and its final hash;
- the greyed R's test; the controls doc's diff;
- the checks, and the `sc_ai` rows;
- anything left.
