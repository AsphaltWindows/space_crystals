# Task VW: vehicles that stay stuck against walls (a bug from the user's playtest)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 100 tool calls, a hard limit.**

## The bug
The user, after the M6 playtest: "sometimes vehicles get stuck against walls permanently and don't just slowly scrape their way out of them". That is all we know. Which vehicles, which walls and why are for you to find.

## The design
- `systems/units.md > UnitCollision > Collision Response (Un-sticking)`: a blocked ground unit creeps and keeps turning, with the blocked part of each step dropped, until it scrapes free. A rotation's own overlap is handled the same way, and the unit never overlaps. The geometric method is a technical choice, and so yours.
- `systems/units.md > UnitCollision > Ground Collision`, its bullet on vehicles: a vehicle reverses only on the Reverse order, never by itself. WheeledVehicles turn and graze round an obstacle.
- `systems/controls/command_behaviors.md > MovingToLocation`: the stuck rule (re-route, then give up). It stays as it is.

## As built
- **WheeledVehicle:** `crates/sim/src/movement/wheeled.rs`, its module docs, steps 1 to 4. A blocked vehicle restarts from rest and creeps. A turn cut by what it is pressed against is made anyway, by backing off by what its corners sweep (`World::back_off`), so nose first against a straight wall it pivots about the touching corner.
- **TrackedVehicle:** `crates/sim/src/movement/tracked.rs`, with the same back-off, capped by the tick's travel.
- **The turn and the back-off:** `crates/sim/src/movement/collide/turn.rs` (`World::turn`, `World::back_off`). The sweep and the slides: `collide.rs` (`World::resolve`, `along_axis`, `shuffle`). The stuck rule: `movement/stuck.rs`.
- **Docs:** `docs/architecture/movement-and-collision.md` and `docs/movement.md`. Grep them for your keyword; don't read them whole.
- Nose first into a straight wall already works, so the user's cases are something else.

## The user's games
- **The replays** are in `/home/iv/dev/space_crystals/replays/` (read-only for you; copy what you need into your worktree, outside git).
  - The evening's six games, `2026-11-30_23-51-16_playtest.json` to `2026-12-01_01-09-36_playtest.json`, were recorded at `b7056c39`. Since then only the Specter's Return to Base changed the sim's behaviour, so they should play back on master. `Replay::verify` tells you if one doesn't; play that one at `b7056c39`, in a detached checkout in your worktree.
  - The afternoon's games, `2026-11-30_17-38-21` to `2026-11-30_20-29-19`: use those that play back on master without a desync, and skip the rest.
- **Reading them:** each file is the sim's `Replay` as JSON (`crates/sim/src/replay.rs`: `start`, `step`, `verify`).
- **The probe:** write it as a throwaway, in release if debug is too slow, and keep it out of your commit.

## Goal
1. **Find the cases.** Play the replays back and flag each episode in which a ground vehicle with a movement order stays pressed against tiles or a structure for 3 s or more without getting free. The vehicles are WheeledVehicle, TrackedVehicle, a DrillUnit above ground, and HoverVehicle.
   - For each distinct case, note: the replay and tick, the kind, its position and facing, its goal or next waypoint, what it is pressed against, and how the episode ended (freed, its order Failed, or a new order).
2. **Reproduce** each distinct case in a minimal sim test on master: a small scenario with the tiles round it, failing today.
3. **Find why** the creep and the back-off don't free it, and **fix it** in the movement models, per the design:
   - it creeps and keeps turning, the blocked part is dropped, it never overlaps, and it scrapes free;
   - it never reverses by itself; a back-off stays a collision response of a few su a tick;
   - if a case can't be freed without breaking a design rule (a pocket that only a reverse gets out of, say), don't invent a rule: report it with the case.
4. **A sweep test** beside the movement tests, a few seconds at most. Run each ground vehicle kind against:
   - a straight cliff, approached at 0° to 80° from its normal in 10° steps;
   - an inside corner;
   - a cliff's outside corner, as at a ramp's edge;
   - a structure's corner.
   Give each run a goal that needs it to turn along or away from the wall. Every run frees itself and arrives, or reaches the stuck rule's arrival, within a bound you set.
5. **The docs:** the module docs of what you change, and the paragraph in `docs/architecture/movement-and-collision.md` on the vehicles' un-sticking.

## Behaviour, goldens, perf
- **What changes:** change only what a blocked vehicle does. A vehicle that isn't blocked moves exactly as now, and infantry is untouched.
- **Goldens:** one may move where a vehicle in it was pressed against a wall. For each golden that moves, find the first tick that differs and the unit, and confirm it is a blocked vehicle that the fix frees.
  - Re-bless only those, and list them in the report.
  - For anything else, stop and report.
- **Perf:** keep the unblocked path as it is. The Director A/Bs `movement_perf` and `vehicles_perf` at the merge.

## Checks
- As "How you work" says, plus `cargo test --workspace --test sim_golden`.
- One cargo command at a time. The first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Commits
- **One commit:** `VW: vehicles scrape free of walls (the playtest's stuck vehicles)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the first case's test is green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **The design:** don't change its rules or numbers.
- **Your commit:** keep the replays and the probe out of it.
- **Paths:** don't write into the main checkout, `/home/iv/dev/space_crystals`. Don't edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the cases found: how many, by kind and by what they were against;
- why each stuck;
- the fix, and where;
- the tests;
- the goldens re-blessed, and why;
- the checks;
- anything left, and any case the design's rules keep stuck.
