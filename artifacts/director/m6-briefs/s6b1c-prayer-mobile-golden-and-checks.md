# Task S6b1c: Finish S6b1: the golden `cults_prayer_mobile`, and the last checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 30 tool calls, a hard limit.**

S6b1 and S6b1b built design changes 0455 (attack speed; Metabolism and Inspire as percentages) and 0464 (Mirage copies buffs; Shift+F queues). One golden and the last checks are left. S6b1b's brief, for what was built: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/s6b1b-finish-attack-speed-and-mirage.md`.

## Start
- **Take S6b1b's work:** your worktree is fresh from master, so `git reset --hard worktree-agent-af399bf4a25955051`. That branch is master plus one commit, marked WIP.

## Goal
1. **The golden `cults_prayer_mobile`** (`crates/sim/tests/golden/prayer_mobile.rs`):
   - **The scene:** four Recruits (2 to 5) walk to the Temple once the Prayer-mobile casts Inspire at tick 801, and punch it.
   - **What fails:** its check at about line 200 wants each Recruit to punch at least twice while inspired, every 10 ticks. Recruit #5 lands no punches in that window (`#5: []`).
   - **The cause:** under 0455 an inspired Recruit walks at 5.0 su a tick, not 5.5, so it arrives later. Find out whether that is all of it, or whether #5 also can't reach the Temple to punch, for example crowded out by the others.
   - **The fix:**
     - if it is the timing or the crowding, adjust the scene so that all four punch through the window, for example their gathering spot or #5's start;
     - keep the check as it is, and don't loosen it;
     - if it is a bug in the sim, report it, and don't bless.
   - Then re-bless it, as m6-common's "Goldens" says, and give its new hash.
   - `cults_altar` is already re-blessed (S6b1b). No other golden may move.
2. **The checks:**
   - `cargo test --workspace --test sim_golden`;
   - `cargo test -p sc_ai`: if a row moves, say which and why;
   - `cargo test -p space_crystals`:
     - regenerate the controls doc (`UPDATE_DOCS=1 cargo test -q -p space_crystals --test game playtest_docs::controls`);
     - if the panel snapshot fails on the Mirage row, re-bless it (`SC_BLESS=1 cargo test -q -p space_crystals --lib every_kinds_panel_matches_the_snapshot`), and check that only that row moved;
   - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- **Amend** S6b1b's commit, and drop the WIP mark from its message: `S6b1: attack speed, Metabolism and Inspire as percentages (0455); Mirage copies buffs, Shift+F queues (0464)`.
- Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Don't
- **0455's and 0464's rules,** as built. Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.

## Report
At most 5 lines:
- the golden: the cause, the fix to the scene, and its new hash;
- the `sc_ai` rows; the snapshot and the controls doc;
- fmt and clippy, and anything left.
