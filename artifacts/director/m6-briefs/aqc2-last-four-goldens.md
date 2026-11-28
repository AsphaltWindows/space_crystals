# Task AQc2: The last four goldens that the acquisition reach breaks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 60 tool calls, a hard limit.** Each call carries everything read so far, so find lines with `grep -n` and read only those.

## Start
Your worktree is on a branch from master. First merge AQc's branch into it: `git merge -F <message file> worktree-agent-a6101e486a91808cb`. Write the message with the Write tool, ending with the two attribution lines. That branch holds the work of AQ, AQb and AQc.

## Where things stand
- **The acquisition reach** (`systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle`, the **Acquisition reach** paragraph; `orders::world::scan::Acquisition`):
  - the reach is the larger of the unbuffed SightRange − 1 GU and the weapon Range + half the Silhouette's shorter side, from the unit's centre to the target's edge;
  - before it, units acquired within their SightRange from the centre (5 GU for Guards and Peacekeepers);
  - a Peacekeeper now acquires nothing out of its Range. A Guard's reach is 256 su, more than its Range.
- **AQc re-tuned 6 goldens** (`57af28da`), and found no regression in the code.
  - **The cause, each time:** a unit no longer reached the enemy the scene meant it to take, or took the one ahead of it.
  - **The fix, each time:** move a unit, or give an `Attack` or a `Move` at a named tick. An `Attack` on an unseen target is dropped. Order it only once the target is in sight, or Move the unit to where the target is in its reach.
- **The 4 goldens left:**
  - **`riot_shield`** (`golden/main.rs:150`): AQc found that the Guard at (11,5) − 18 su no longer reaches the Peacekeepers walking at half speed to (8,5) before `SHIELDS_DOWN` (120). The likely fix is to bring the Guard, or that point, nearer, then check that #2 still dies.
  - **`gdo_dragonflies`** (`dragonflies.rs`): 3 deaths, not 4.
  - **`cults_vs_syndicate`** (`cults.rs:278`): the Tunnel survives.
  - **`syndicate_vs_gdo`** (`syndicate.rs:341`): no Guard or Peacekeeper dies.
- **Running them:** goldens run in the `sim` test target, as `cargo test -p sc_sim --test sim golden::<name>`. To re-bless one, put `SC_BLESS=1` in front, with the test names after `--`.
- **AQc's way to diagnose:** a throwaway dump in `golden/harness.rs` `record()` after `sim.step`. It prints each tick's first `SimEvent::Attacked` per attacker and target, each `Died`, and positions at chosen ticks. Don't commit it.
- **Another phase, AQd, runs beside you.** It owns the 8 scenario tests in `attack_move_reach.rs` and `attack_behind_friends/`, which fail on your branch too. Leave them alone.

## Goal
1. **For each of the 4 goldens:**
   - find why its check fails;
   - re-tune its scene, the way AQc did, so that it plays out as its check and its comments describe;
   - re-bless it, with a one-line reason.
   
   Never weaken a check just to pass. If a check can't hold under the reach, say so. If a failure is a regression in the code, fix the code and say so.
2. **The client's replay of the goldens,** `cargo test -p space_crystals --test replay`, passes once all of them are re-blessed. The golden count stays 38.

## Tests
By 60% of your budget, run the full gate:
- fmt;
- clippy with `-D warnings`;
- `cargo test --workspace --no-fail-fast` to the end;
- the seed sweep.

Only AQd's 8 scenario tests may fail.

## Don't
- Don't change the reach's rule.
- Don't change anything outside `crates/sim/tests/golden/` unless you find a regression in the code.
- Don't edit anything under `artifacts/`.

## Report
At most 8 lines:
- one line per golden: its cause, its fix, and its re-bless;
- any code regression found;
- the gate's result.
