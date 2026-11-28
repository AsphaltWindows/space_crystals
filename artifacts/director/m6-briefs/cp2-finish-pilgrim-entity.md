# Task CP2: Finish CP, the Pilgrim as an entity: the build, what is missing, the golden, the controls doc and the gate

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on phases, reading, tests, comments, budget and handoff apply. **This is an entity phase, in `crates/sim` and `crates/game`. Your budget is 80 tool calls, a hard limit.**

## Start
Your worktree is at master. CP's work is on branch `worktree-agent-ac2b6d08ad718da1d`, rebased on master: run `git merge --ff-only worktree-agent-ac2b6d08ad718da1d`. CP's brief is `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/cp-pilgrim-entity.md`: its Goal, Tests, Don't and Report apply to you.

## Where things stand
CP wrote the code but never compiled it: it ran out of budget behind its own stacked builds. The Director fixed one compile error (a `Reject::NotDocked` pattern in the client's feedback text). There may be more, in the tests especially.

## Goal
1. **Build the whole workspace:** `cargo build --workspace --all-targets`, in the background, with nothing else in cargo meanwhile. Fix what fails.
2. **Check CP's diff against its brief's Goal,** items 1 to 7, and finish what is missing.
3. **The golden `cults_pilgrim`:**
   - check that its scene shows what CP's brief lists in item 6, and tune its ticks if it doesn't;
   - bless it: `SC_BLESS=1 cargo test --workspace --test sim -- golden_cults_pilgrim`;
   - no other golden may move.
4. **The controls doc:** `UPDATE_DOCS=1 cargo test --workspace --test game -- playtest_docs::`.
5. **The full gate,** green.

## Report
CP's brief's Report, then its Handoff for the QA pass.
