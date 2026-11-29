# Task R7b: Finish the targeted deploy

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 40 tool calls, a hard limit.**

R7 built Deploy's targeted form and the deploy into a structure, and stopped near its budget with two tests ignored and its checks not run. Its brief is `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/r7-targeted-deploy-into-a-structure.md`: its Goal and Tests still stand. You finish it.

## Start
- **Take R7's work:** your worktree is fresh from master, so `git reset --hard worktree-agent-a122a2281727feb4a`.
- That branch has two commits, rebased on master by the Director: R7's, and the Director's placeholder client row for the new order (`command_ui/orders.rs`), which the client's two order-table tests need.
- **Master moved under it.** The rebase was clean. It now has OD's one `Object` constructor (`Object::new`), R6's Network base and GMa's mines.

## What R7 built
- **The shape:**
  - `VehicleDeploy::targeted: bool`; the four live rows set it to false;
  - `OrderKind::VehicleDeployAt { into, origin }` (tag 49), a move.
- **The gate:** `Sim::check_deploy_at` takes one unit exactly, and checks the site through `Sim::vehicle_deploy_check`, by what the player knows.
- **The walk:** the Drone's build walk.
- **On arrival:** `Sim::arrive_to_deploy` runs the truth check with the unit left out, then becomes the in-place deploy. On a failure the unit stops and idles, with `SimEvent::BuildFailed`.
- **The reservation:** `build_site` covers the order, so `pending_builds` reserves its site.
- **Completion:** `complete_deploy_at`: `change_kind` with the site, HP at the structure's MaxHP minus the damage, and every held order dropped with `OrderDropped`.
- **Blocking while it deploys:** `paths::blocking` returns the site's footprint for a unit deploying at its site (`vehicle_deploy::site_under_way`), and the invariant I2 exempts that unit.
- **The tests** are in `crates/sim/src/sim/tests/deploy_at.rs`: 98 pass, and 2 are ignored, each marked `Placeholder (not finished: …)`.

## Goal
1. **The two ignored tests:** fix their setups and un-ignore them.
   - **"Remembered clear, blocked now, fails on arrival":** the hidden enemy Peacekeeper walks off the site before the Prospector arrives, so the deploy succeeds. Keep it there, for example with a Hold Position order, or with a unit that can't move.
   - **"Unbuildable or sloped site":** the slope map gives no NotFlat at its origin. Build a footprint that really slopes (see how the placement tests make NotFlat: `grep -rn NotFlat crates/sim/src`), and check the Buildable half too.
2. **A deploying site blocks placement,** as it blocks movement (Q0211 option 1): while a unit deploys at its site, no player can place or start a structure overlapping the footprint. That covers a builder working from outside, a Drone's Deploy and a Warp In. Today the placement checks see only the unit's box.
   - Put it where the placement checks find what occupies the ground (`placement.rs`), through `vehicle_deploy::site_under_way`.
   - Test: another player's build over the empty part of the footprint is refused while the deploy runs, and allowed once the structure stands in its place, by the structure itself.
3. **Run what R7 didn't, and fix what they find:**
   - `cargo test -p sc_sim --lib`;
   - the deploy test programs (`grep -lE 'deploy' crates/sim/tests/sim_*.rs`);
   - the goldens (`cargo test --workspace --test sim_golden`): none moves;
   - `cargo test -p space_crystals`: the client, with its two order-table tests now that the row is in;
   - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- **Squash** R7's commit, the Director's row and your fixes into one, with R7's message `Deploy: the targeted form, and a deploy into a structure` and its trailer lines. Its body names the placeholders (Q0211, and the client row's).
- Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Don't
- **GP's parts:** the Prospector's and the Outpost's live rows, the Factory's E recipe, the client beyond the row, and the golden `gdo_outpost`.
- **The rules R7 kept:** the Drone's Deploy, and the deploy in place.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.

## Report
At most 6 lines:
- the two tests: what their setups needed;
- the placement block: where, and its test;
- what the checks found, and your fixes;
- anything left.
