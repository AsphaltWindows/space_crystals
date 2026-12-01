# Task VX: vehicles whose moves fail at once, and the structure corner's open test

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 45 tool calls, a hard limit.**

## Why
- **The user, after the M6 playtest:** "sometimes vehicles get stuck against walls permanently and don't just slowly scrape their way out of them".
- **VW** (on master: `World::back_off` and `World::back_off_turn` in `crates/sim/src/movement/collide/turn.rs`) fixed the two cases found in the user's replays. In both, a vehicle stayed pressed against cliffs while Moving. Its escape is a last resort: it applies only to a vehicle that is stuck (`Mover::is_stuck`) and whose turn is cut by tiles or a structure. Tracked vehicles back off only the way they came.
- **A second form VW's probe didn't look for:** a vehicle whose every Move ends Failed at once. It never moves, so to the player it is stuck for good.
- **One such case is known:** the `#[ignore]`d test `ground_vehicles_scrape_round_a_structures_corner` in `crates/sim/tests/vehicles/scrape.rs`. Its doc comment gives the first failing run: a Seeker beside a Machine Shop's corner, whose move ends Failed at once, 462 su short, without moving.

## The design
- `systems/units.md > UnitCollision > Collision Response (Un-sticking)`;
- `systems/controls/command_behaviors.md > MovingToLocation`, its stuck rule (re-route, then give up after about 7 s, not at once).

## Goal
1. **The open test:** find why that move fails at once.
   - **If the test's setup is wrong** (the Seeker placed overlapping the shop, or a wrong id): fix the setup, un-ignore the test, and make all its runs pass.
   - **If the game is at fault:** fix it in the movement or the navigation code, per the design, with the case as its test. A few likely places are:
     - `nav::find_path` refusing a start (`PathFail::StartBlocked`, `crates/sim/src/nav/serve.rs`);
     - the mover's handling of a failed path (`crates/sim/src/mover.rs`, `movement/stuck.rs`).
2. **The replays:** look for the same form in the user's games.
   - **The games:** `/home/iv/dev/space_crystals/replays/`, read-only. All eleven play back on master; `Replay` is in `crates/sim/src/replay.rs` (`start`, `step`, `verify`).
   - **The probe:** VW's throwaway is at `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/vw_probe.rs`. To use it, put it in your worktree as `crates/sim/examples/vw_probe.rs` and build with `--release --example vw_probe`. Keep it out of your commit.
   - **What to flag:** each ground vehicle whose Move, or other order that moves it, ends Failed within 16 ticks of being given, without the vehicle moving.
   - **What to report:** for each distinct case, the replay, tick, kind, position, facing, goal, and why it failed.
   - **What to fix:** any case with the same cause as item 1. A case with another cause is a report, not an edit.

## Behaviour and goldens
- Change only what makes such a move fail. A move that works today works the same.
- **Goldens:** if one moves, find the first tick that differs and the unit, and confirm it is a move that failed at once and now doesn't. Re-bless only those, and list them. For anything else, stop and report.

## Checks
- **While you work:** `cargo test --workspace --test sim_movement`, and `cargo test --workspace --lib -- nav::` if you touch the navigation code.
- **At the end, once each:**
  - `cargo test --workspace --test sim_golden`;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- **At the very end:** `cargo test --workspace --no-fail-fast` to the end, the whole suite: a movement change can break tests in any program.
- **Not run by you:** the seed sweep and the perf A/Bs. The Director gates at the merge.
- One cargo command at a time. The first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Commits
- **One commit:** `VX: <what you fixed>`. If nothing in the game needed fixing, `VX: the structure corner's scrape test set up right`. The message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **VW's back-off:** don't change it (`turn.rs`, and the back-off in `wheeled.rs` and `tracked.rs`). A change you find needed is a report, not an edit.
- **The design:** don't change its rules or numbers.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the open test: its cause, and what you did;
- the replays: the cases found, by kind and cause;
- the fix, if any, and where;
- the tests, and any goldens re-blessed;
- the checks;
- anything left.
