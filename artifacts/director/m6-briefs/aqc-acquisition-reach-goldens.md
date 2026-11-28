# Task AQc: The ten goldens that the acquisition reach breaks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 100 tool calls, a hard limit.** Each call carries everything read so far, so find lines with `grep -n` and read only those.

## Start
Your worktree is on a branch from master. First merge AQb's branch into it: `git merge -F <message file> worktree-agent-a2a3498b20db2e6fb`. Write the message with the Write tool, ending with the two attribution lines. The branch holds AQ's work and AQb's, and the merge has no conflicts.

## Where things stand
- **AQ** built the acquisition reach (`systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle`, the **Acquisition reach** paragraph).
  - **The reach** is `orders::world::scan::Acquisition` (`crates/sim/src/orders/world/scan.rs`): the larger of the unbuffed SightRange − 1 GU and the weapon Range + half the Silhouette's shorter side. It runs from the unit's centre to the target's edge.
  - **Before AQ,** idle and attack-moving units acquired within their SightRange from the centre: 5 GU for Guards and Peacekeepers.
  - **AQ re-blessed 15 goldens.**
- **AQb found the pattern:** a Peacekeeper's reach is its Range + 12 su, so it acquires nothing out of Range. A Guard's reach is 256 su, more than its Range, so a Guard still chases.
  - AQb fixed 22 scenario tests that had encoded the old reach, and found no regression in the code.
- **Ten goldens still fail, each on a scene check, not on the hash.** AQb's notes on each:
  - `cults_air`: a Sparrow survives (`golden/air.rs`).
  - `cults_altar`: `altar.rs:155`.
  - `cults_mirage`: the Disciple survives (`mirage.rs`).
  - `cults_shrine`: a third unit leaves (`shrine.rs`).
  - `cults_shroud`: #4 also falls (`shroud.rs`).
  - `cults_vehicles`: a second Seeker dies (`vehicles.rs`).
  - `cults_vs_syndicate`: the Tunnel survives.
  - `gdo_dragonflies`: 3 events, not 4 (`dragonflies.rs`).
  - `riot_shield`: `main.rs:172`.
  - `syndicate_vs_gdo`: `syndicate.rs:341`.
- **The re-bless switch:** find it with `grep -rn 'env::var' crates/sim/tests/golden crates/sim/src/testing`.
- **Another phase, AQd, owns the 8 scenario tests AQb left red:** `attack_move_reach` (2) and `attack_behind_friends` (6). They fail on your branch too. Leave them alone.

## Goal
1. **Find why each golden's check fails.** Usually a unit no longer acquires an enemy beyond its new reach.
2. **Re-tune each scene so that it plays out as its check and its comments describe.** Move units, give an explicit order where the scene relied on a far auto-acquire, or run it longer.
   - Never weaken a check just to pass.
   - If a check can't hold under the reach, say so in your report.
   - If a failure is a regression in the code, fix the code and say so.
3. **Re-bless each golden whose hash moved,** with a one-line reason each. The golden count in `crates/game/tests/replay.rs` stays 38.

## Tests
- `cargo test -p sc_sim --test golden`, and the client's replay of the goldens: `cargo test -p space_crystals --test replay`.
- **The full gate by 60% of your budget:**
  - fmt;
  - clippy with `-D warnings`;
  - `cargo test --workspace --no-fail-fast` to the end;
  - the seed sweep.
  
  Only AQd's 8 scenario tests may fail.

## Don't
- Don't change the reach's rule. A question about it goes in your report.
- Don't change the scenario tests outside `crates/sim/tests/golden/`: they are AQd's.
- Don't build 0497's effective Range (a garrison's +1 GU in the reach). That is phase AQe.
- Don't edit anything under `artifacts/`.

## Report
At most 12 lines:
- one line per golden: its cause, its fix, and whether it was re-blessed;
- any code regression found;
- the gate's result.
