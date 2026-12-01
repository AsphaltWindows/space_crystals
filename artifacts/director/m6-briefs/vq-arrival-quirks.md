# Task VQ: two movement quirks from the playtest's replays (arrival)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 70 tool calls, a hard limit.**

## The two quirks
Both turned up while fixing vehicles stuck against walls (VW and VX, on master).
1. **The forward loop falls short.** A wheeled Seeker sent to a point inside its turning circle loops round it, and the stuck rule ends its move Failed about 3.5 su short. Because of it, the sweep in `crates/sim/tests/vehicles/scrape.rs` asserts "within 8 su of the goal" rather than Arrived (its helper's doc, about line 41).
2. **Moving for good beside the goal.** LaserBattery 192 stood about 0.2 su from its goal for 8.8 s, still Moving, in the user's game `2026-11-30_17-39-07_playtest.json` (ticks 16807 to 16947). A unit that never finishes its move holds up the orders queued after it.

## The design
- `systems/units.md > UnitCollision > Ground Collision`, its bullet on vehicles: a point inside a vehicle's turning circle is reached by a forward loop.
- `systems/controls/command_behaviors.md > MovingToLocation`: arrival, the stuck rule and Failure.
- How close counts as arrived is technical where the design doesn't say. Keep any tolerance small, and say what you chose and why.

## As built
- **Arrival:** `crates/sim/src/movement/follow.rs`. A unit on its last waypoint within `ARRIVED_WITHIN` (0.001 su) of a point goal has Arrived.
- **The wheeled model and its braking:** `movement/wheeled.rs`, with `Wheeled::inside` for a point inside the turning circle. The tracked model: `movement/tracked.rs`.
- **The stuck rule:** `movement/stuck.rs`.
- **Docs:** `docs/architecture/movement-and-collision.md` and `docs/movement.md`. Grep them for your keyword; don't read them whole.

## The replays
- The user's games are in `/home/iv/dev/space_crystals/replays/`; they are read-only for you. They play back on master. `Replay` is in `crates/sim/src/replay.rs` (`start`, `step`, `verify`).
- **A probe** that plays a replay and dumps units is at `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/vw_probe.rs`. Put it in your worktree as `crates/sim/examples/vw_probe.rs` (the folder doesn't exist yet), build with `--release --example vw_probe`, and keep it out of your commit.
- **First check** that quirk 2 still happens on master: VX's arrival rule may have changed it.

## Goal
1. **Reproduce** each quirk in a minimal sim test that fails on master. If quirk 2 no longer happens on master, say so and skip it.
2. **Find why, and fix it** in the movement code, per the design. The forward loop reaches the point and the move ends Arrived. A unit beside its goal finishes its move.
3. **The sweep:** tighten `scrape.rs`'s "within 8 su" to Arrived where the fix allows it.
4. **The docs:** the module docs of what you change, and the paragraph in `docs/architecture/movement-and-collision.md` on arrival.

## Behaviour, goldens, perf
- **Scope:** change only how a unit arrives, for the units the quirks are about. Any other move stays as on master.
- **Goldens:** for each one that moves, find the first tick that differs and the unit, and confirm it is a unit that now arrives where it fell short or stood Moving. Re-bless only those, and list them. For anything else, stop and report.
- **Perf:** keep the per-tick cost as it is. The Director A/Bs `movement_perf`, `behaviours_perf` and `vehicles_perf` at the merge.

## Checks
- **While you work:** `cargo test --workspace --test sim_movement`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end: the whole suite, since a movement change can break tests in any program;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time. The first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Running beside you
**MH** is building a combat mechanic in `crates/sim/src/combat/`, `defs` and `ruleset/check.rs`. Keep out of those.

## Commits
- **One commit:** `VQ: <what you fixed>`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the first quirk's test is green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **VW's and VX's rules:** don't change them (the escape in `collide/turn.rs`, `SCRAPE_GAIN`), beyond what arrival needs. A change you find needed is a report, not an edit.
- **The design:** don't change its rules or numbers.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- each quirk: its cause and the fix, and where;
- any tolerance chosen, and why;
- the tests, and the sweep's assertion;
- the goldens re-blessed, and why;
- the checks;
- anything left.
