# Task S6b2: Vehicles drive clear of a Tunnel's exit (0459); the 0456 and 0457 marks; a Shroud cloud's clipped edge

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work", "M6 in the ruleset's form (T101): your checklist" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 60 tool calls, a hard limit.**

- **This is the second half of the plan's S6b,** the second answer sweep (`artifacts/director/plan.md`: the queue's S6b line, and the change table's rows 0456, 0457 and 0459). S6b1 did 0455 and 0464.
- **Three parts,** independent. Commit each as its own finished step, Part 1 first. Parts 2 and 3 are small.

## Part 1. Design change 0459 (answers Q0183): vehicles ejected from a Tunnel drive clear of the exit
Read `artifacts/designer/changes/0459-tunnel-exits-vehicles-drive-clear.md`, and `factions/syndicate/tunnels.md > Tunnel Structure Sides > Side A` ("Vehicles clear the exit").

**What changes:**
- **An ejected wheeled or tracked vehicle with nowhere to go** (no rally point, no order) no longer stops at the end of the exit path. It drives to a stop point **3 GU straight out from the end of the exit path** (a placeholder).
- **If that point is taken,** it parks at the nearest free spot around it, by 0451's rule. Idle vehicles don't yield (0440), so this keeps the exit path clear, and every ejected vehicle gets out.
- **Unchanged:**
  - auto-ejected units, which still go to their rally point, parking around it when it is taken (0451; M6-GF built it for the pool's vehicles, `sim/holding.rs`);
  - infantry, which stop at the end of the path and step aside;
  - aircraft at the Tier 3 doors.
- **Not a rally point:** the player can't set it. Tunnels' rally points stay on production expansions.

**Where** (the refactors may have moved these: find them by name):
- the ejection: `sim/network/ejects.rs` (M6-SN changed it; read its Built entry), and the exit path's end in the network's paths;
- the parking: reuse M6-GF's parking (`park_out_of`, `parking_spot`) rather than a second search. You may widen it for a Tunnel's exit;
- the 3 GU: a tunable, with 0459's citation, by m6-common's checklist (T101);
- **Q0183's pins:** M6-SV pinned the stall (of five Bikes ejected with no order, two come out). Rewrite them to 0459.

**Acceptance (0459's Verification):**
1. Five Assault Bikes in the network, ejected from a Tier 2 Tunnel with no orders: all five come out and cluster about 3 GU out from the exit path. None stays inside.
2. Five infantry (Guards, say) ejected the same way stop at the end of the path and step aside, as before.
- A golden in which a vehicle is ejected with no order may move. Check that only 0459 moved it, and re-bless it. If any of the computer players' test rows (`sc_ai`) moves, say which and why.

## Part 2. Design changes 0456 (answers Q0181) and 0457 (Q0182): the marks
Read `artifacts/designer/changes/0456-air-separation-radii.md`.
- **The values already match:** M6-GK and M6-SK registered them as the Silhouette's side + 8 su (the Hornet 56, the Supply Chopper 68, the drone 32, the Phantom 52, the Prism 48).
- **Replace the "Placeholder (Q0181)" marks** in their def modules and tests with 0456's citation. The files are the GDO's Hornet, Supply Chopper and Drone Operator, and the Syndicate's Phantom and Prism (their def modules). Grep for Q0181 across the workspace for any others.
- The values stay placeholders for the numbers pass, as 0456 says. Keep the word "placeholder" with the 0456 citation.
- **0456's Verification,** if no test covers it yet: two of each of the five, flown onto one spot, push apart until their centres are about the radius apart. One test over the five kinds is enough.
- **0457 (Q0182 parts 1 and 4) confirms two more of M6-GK's numbers.** Read `artifacts/designer/changes/0457-gdo-numbers-chopper-outpost-mine.md`, and replace their marks with 0457's citation:
  - the Supply Chopper's UnitControlCost, 2 (`defs/gdo/units/supply_chopper.rs`); it stays a designer placeholder;
  - the Raptor's TargetType, SingleTarget (`defs/gdo/units/raptor.rs`).
  - **Every other Q0182 mark left:** the slices that owned them (GM, GH2, GP, GL) are merged. Grep the workspace for `Q0182` and `Q0181`, and replace each mark with its change's citation, keeping the value; a value that doesn't match 0457 is a bug to report, not to fix.

## Part 3. A client bug: a Shroud cloud's soft edge is clipped on its west and north sides
M6-CM found it, and left it: `crates/game/src/shroud_view.rs`'s `Area::of` floors both `at − r` and `at + r`. When a circle's edge lies on a tile line, the cloud's soft edge is clipped flat on its west and north sides.
- **Fix the bounds** so that the area covers the whole circle and its soft edge on every side. Round the low bound down and the high bound up, or add the soft edge's margin; your call.
- **A client test** with a circle whose edge lies exactly on a tile line, west and north: the area covers it.
- **A QA screenshot,** after the fix, of a cloud whose edge lies on a tile line (`docs/architecture/qa-mode.md > QA mode`), into `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6s6b2/`. Look at it with the Read tool.

## Hash tags
State that is hashed must hash the same as before; new state hashes only while present. A new tag takes the next above the highest in its namespace, as you find it in the code; name it in your report.

## Don't
- **S6b1's parts:** Metabolism, Inspire, the attack-speed rule, and Mirage.
- **Values:** Part 2 changes marks only.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- **Commit early:** once a part's tests pass, commit, and amend as you go. If the budget message comes before anything is green, commit as WIP anyway.

## Checks
- `cargo test -p sc_sim --lib`;
- the test programs with the network, Tunnel, ejection and parking tests (`grep -lE 'network|tunnel|eject|park' crates/sim/tests/sim_*.rs`);
- `cargo test --workspace --test sim_golden`, `cargo test -p sc_ai`, and `cargo test -p space_crystals` (the Shroud's area);
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Report
At most 6 lines:
- 0459: the stop point, the parking around it, and what moved;
- 0456 and 0457: the marks replaced, any value that doesn't match, and the Verification test;
- the Shroud cloud's edge: the fix, and the shot;
- placeholders for the Director to file as questions, and anything left.

Commit in your worktree: `S6b2: vehicles drive clear of a Tunnel's exit (0459); the 0456 and 0457 marks; a Shroud cloud's edge` (or one commit per part). Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
