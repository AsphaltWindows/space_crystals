# Task SCa2: Finish the Shadebringer's Cover in the sim

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 50 tool calls, a hard limit.**

SCa built Cover and smoke's occlusion, and stopped at its budget before its checks were done. Its brief is `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/sca-smoke-sim.md`: its Goal and Tests still stand. You finish it.

## Start
- **Take SCa's work:** your worktree is fresh from master, so `git reset --hard worktree-agent-acd05d384626e9c00`. That branch is SCa's one WIP commit, rebased on master by the Director.
- **GMa (the Twister's mines) merged under it.** The rebase's one conflict was the golden count, now 42 in three places:
  - `crates/sim/tests/golden/main.rs`'s doc;
  - `docs/architecture/replays-and-golden-hashes.md`;
  - `crates/game/tests/replay.rs` (`played`), which holds once `syndicate_smoke.json` is blessed.
- **Build first** (`cargo build -q --workspace --all-targets`), and fix what the rebase broke. GMa added an arm for mines in `vision/hidden.rs`, and `Object::fuse`.

## What SCa built
- **Cover live:**
  - `ToggleDef { lays: Smoke, drain: 10.0 }` in the Shadebringer's `TANK.toggles`;
  - `FieldDef::blocks_sight`, true on SMOKE;
  - `Planned::Cover` removed in the client.
- **The occlusion:** `vision/smoke.rs`, new, with `Vision::see_smoke` in phase 5f; `Eye::smoke`, a revision; and `vision/sight.rs`. An eye whose centre is in smoke stamps nothing, and satellites ignore smoke. `check.rs` and `vision::load` take the patches.
- **The Scan:** the smoke check in `scans.rs`. Its unit test, a scan half over smoke, is written but not run.
- **Tests:** 7 new in `sim_syndicate`, 5 passing.
- **Written but never run:** the golden `syndicate_smoke` (`tests/golden/syndicate_smoke.rs`, registered) and `tests/smoke_perf.rs`.

## Goal
1. **The two failing tests:** `smoke::a_unit_inside_smoke_sees_nothing` and `sludge::cover::a_stationary_shadebringer_with_cover_on_lays_where_it_stands`.
   - Both wait for `orders.is_none()`, which never comes once the unit arrives.
   - Wait instead for the unit to stand still: at rest for a few ticks, or whatever condition the other `sim_syndicate` tests use for a parked unit.
2. **Run what SCa didn't, and fix what they find:**
   - `cargo test -p sc_sim --lib`: the ruleset, the Shadebringer and the Scan's test;
   - the test programs with the sludge, vision and Shadebringer tests (`grep -lE 'sludge|smoke|vision|shadebringer' crates/sim/tests/sim_*.rs`);
   - the golden program. **Bless `syndicate_smoke` alone** (`SC_BLESS=1 cargo test --workspace --test sim_golden`). Check it shows what its brief asks: a wall hides a unit behind it, and once the smoke clears the unit is seen again. No other golden moves.
3. **The client:**
   - re-bless the panel snapshot (`SC_BLESS=1`): only the Shadebringer's F changes. Check the diff;
   - regenerate the controls doc (m6-common's checklist);
   - run `cargo test -p space_crystals`, with the 42 replays.
4. **Checks:** `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
5. **Perf:** run `smoke_perf` once. Its mean should be within 20% of `vision_perf`'s; record both, and its p99.
   - Don't build master's binary: the Director runs `vision_perf`'s A/B.
   - If `smoke_perf`'s mean is more than 20% over, report it, and the profile's top lines if you have budget.
6. **The placeholders:** the Director has filed SCa's two design questions as Q0212. Mark them in the code where the rules live; don't change the behaviour:
   - `Placeholder (Q0212 point 1)`: a Shadebringer is blind in its own smoke;
   - `Placeholder (Q0212 point 2)`: a unit at the smoke's edge is seen by a clear tile it stands on.

   A line that only grazes a disc counts as blocked: that is the Director's choice, not a placeholder.

## Commit
- **One commit,** with the new golden in it: amend SCa's WIP commit with your fixes, and give it the message `Shadebringer: Cover; smoke blocks sight (the sim)`, without the WIP note, keeping its trailer lines.
- Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Don't
- **SCb's parts:** the smoke's look and the fog's smoke shadow.
- **Read-only:** `vision/reveal.rs`, and R5's pool rules.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.

## Report
At most 8 lines:
- what the build, the test programs, the client tests and clippy found, and your fixes;
- the golden's final hash and tick;
- `smoke_perf`'s and `vision_perf`'s numbers;
- anything left;
- **a handoff for SCb,** if it changed from SCa's: to draw the smoke, read `sim.patches()` filtered on `PatchKind::Smoke`; the fog's shadow is the player's tiles that aren't Visible.
