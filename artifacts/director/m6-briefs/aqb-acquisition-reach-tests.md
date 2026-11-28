# Task AQb: Bring AQ's acquisition reach to green: the failing tests and goldens, then the gate, perf and AI games

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 120 tool calls, a hard limit.** Each call carries everything read so far, so find lines with `grep -n` and read only those.

## Start
Your worktree is on a branch from master. First merge AQ's branch into it: `git merge -F <message file> worktree-agent-a1d150edc93487015`. Write the message with the Write tool, ending with the two attribution lines. The merge has no conflicts.

## Where things stand
- **AQ** (`16431dcb`) built the acquisition reach (`systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle`, the **Acquisition reach** paragraph; change entries `artifacts/designer/changes/0490-acquisition-reach.md` and `0491-acquisition-radius-one-circle.md`).
  - **The reach** is `orders::world::scan::Acquisition` (`crates/sim/src/orders/world/scan.rs`). It is the larger of the unbuffed SightRange − 1 GU (tunable `tuning.orders.acquisition_sight_inset_gu`) and the weapon Range + half the Silhouette's shorter side, from the unit's centre to the target's edge.
  - **Its API:** `Acquisition::of(kind, attrs)`, with `.radius(source, target)`, `.reaches(at, source, view)` and `.widest()`. Elevation follows option (b), marked `Placeholder (Q0204)`.
  - **Where it is read:** `World::within` and `gap_within` for `Scan::Sight` (the idle keep in `engage.rs::idle`, the reject closure in `travel.rs`), and `World::pick` (the `acquire` scans in `travel.rs`, and idle's Watching).
  - **Its own tests,** in `crates/sim/src/orders/tests/scan.rs`, pass.
  - **15 goldens were re-blessed,** each moved by the reach.
- **It is not green.** `cargo test -p sc_sim` has 52 failures. 27 are scenario tests:
  - `attack_behind_friends` (7), `attack_move_own_movement` (4), `behaviours_idle` (4), `attack_move_reach` (3), `behaviours_travel` (2), `target_lost` (2);
  - one each in `attack_move_leash`, `attack_reveal`, `behaviours_soak`, `structures_vision` and `null_chamber::buff`. The last one's gap check still expects the old reach.
  
  10 goldens also fail after the re-bless: `cults_air`, `cults_altar`, `cults_mirage`, `cults_shrine`, `cults_shroud`, `cults_vehicles`, `cults_vs_syndicate`, `gdo_dragonflies`, `riot_shield` and `syndicate_vs_gdo`. The full workspace tests, the seed sweep, the perf check and the AI games have not run.

## Goal
1. **Sort each failing test into one of two kinds:**
   - **(a) Its setup encoded the old reach** (SightRange from the centre, 5 GU for Guards and Peacekeepers). Update its distances or ticks to the new reach, keeping what it checks.
   - **(b) A real regression.** Fix the code. Look at `behaviours_soak` (invariants) and `attack_reveal` first: AQ suspected they may be real.
   
   Never loosen an assertion just to pass. If a test's intent can't hold under the new rule, say so in your report.
2. **The 10 failing goldens:** find why each fails (a scenario check, or the hash). Fix them by the same rule, then re-bless each one whose hash moved, with a one-line reason.
3. **AttackMove's keep rule:** `orders/reach.rs` still keeps an AttackMove's target "within SightRange" through `World::in_sight_range`. Check it against `systems/controls/command_behaviors.md > AttackMovingToLocation` and 0490's rule: "an auto-acquired target is now dropped when it leaves the acquisition reach or is no longer seen". If that rule covers this target, apply the reach; if not, leave it and say why.
4. **The full gate:** `cargo test --workspace --no-fail-fast` to the end (the client exports the new tunable), fmt, clippy with `-D warnings`, and the seed sweep.
5. **Perf:** compare the scan's cost with master's binary, `/home/iv/dev/space_crystals/target/perf/af660c79`, using the perf tests named in `docs/architecture/` (`grep -rln movement_perf docs`).
6. **The AI games,** in the background: `cargo test -p sc_ai --release --test ai games::ai_games -- --ignored --nocapture`, with the output in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/aq_ai_games_after.txt`. The suite already fails on master, at its GDO mirror check (`games.rs:426`, "standard beats passive within 15 minutes"). That is a known stalemate, left for MQ; don't investigate it. Every game still plays and prints its result before the check fires. Compare the results with `aq_ai_games_before.txt` beside it, and say whether that check now passes.

## Don't
- Don't change the reach's rule; it is the design's. A question about it goes in your report.
- Don't change Hold Position, the turret scan, the structures' picks, the leash or the client.
- Don't edit anything under `artifacts/`.

## Report
At most 10 lines:
- the failing tests by kind, (a) and (b), with each regression found and its fix;
- AttackMove's keep rule;
- the goldens re-blessed, with their reasons;
- the perf numbers;
- the AI games' changes: pairing, map, winner and time, before and after.

Then **Handoff** for MQ, at most 3 lines.
