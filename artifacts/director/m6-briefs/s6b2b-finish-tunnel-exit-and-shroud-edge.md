# Task S6b2b: Finish S6b2: the moved golden, the Hornet's test, the Shroud cloud's edge

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 45 tool calls, a hard limit.**

S6b2 built most of its brief and stopped at its budget with a WIP commit: two tests failing, and its Part 3 not started. Its brief is `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/s6b2-tunnel-exit-marks-shroud-edge.md`: its parts, acceptance and checks still stand. You finish it.

## Start
- **Take S6b2's work:** your worktree is fresh from master, so `git reset --hard worktree-agent-ae7dbc5f8776bbffc`. That branch is master plus S6b2's one WIP commit, rebased by the Director with no conflict.

## What S6b2 built
- **0459:**
  - with no order, an ejected wheeled or tracked vehicle drives to `Paths::vehicle_stop` (`network/paths.rs`): the end of the walk out, plus the new tunable `tuning.tunnel.vehicle_clear_gu`, 3.0, marked a placeholder. See `drives_clear` and the no-order branch in `eject_next` (`sim/network/ejects.rs`);
  - the parking is shared: `park` calls a new `Sim::park_by(unit, outward, middle)` (`sim/producers/park.rs`), so the producers' doorways and the Tunnel's exit use one search;
  - **one general change there, in `Parking::reaches`:** when checking the way to a spot, the owner's own vehicle that is still driving to its claimed spot no longer blocks the lane. Without it, five Bikes lined up nose to tail;
  - Q0183's stall pin is rewritten as `five_bikes_ejected_with_no_order_drive_clear_of_the_exit_path`. The 1 GU checks in `vehicle_assembly/exit.rs` and `sim/network/tests.rs` now expect 4 GU.
- **0456 and 0457:** every Q0181 and Q0182 mark is replaced; every value matched.
- **Passing:** the lib tests, `sim_construction`, `sim_cults`, `sim_gdo_colonists`, `sim_syndicate`, and clippy.

## Goal
1. **The golden `syndicate_lasers`** diverges at tick 416.
   - Find out which change moved it:
     - 0459: a vehicle ejected from a Tunnel with no order;
     - or the lane change in `Parking::reaches`, which reaches the producers' exits too.
   - **If 0459 explains it,** re-bless it.
   - **If the lane change does,** look at what changed at tick 416:
     - if the new behaviour is right (vehicles park where they stalled before), re-bless it and say so;
     - if it is wrong, narrow the lane change to the Tunnel's exit, so the producers behave as before.
   - Run every golden: no other may move without its explanation.
2. **The Hornet in 0456's Verification test:** `air::separation::two_of_each_air_kind_flown_onto_one_spot_end_about_their_radius_apart` fails on the Hornet's "onto one spot" check, at 38 su apart. The Hornet is a Glider and circles. Fit that check to a glider: for example, check a glider only once it circles. Then run the five kinds' final-distance check, and make it pass without loosening it.
3. **S6b2's Part 3,** the Shroud cloud's edge, as its brief has it: the bounds in `Area::of` (`crates/game/src/shroud_view.rs`), and the client test. **No QA shot:** a later QA pass takes it.
4. **The checks S6b2 didn't run:**
   - `cargo test -p sc_ai`: if a row moves, say which and why;
   - `cargo test -p space_crystals`;
   - `cargo test --workspace --test sim_golden`;
   - the test programs with the network, Tunnel, ejection, parking, producer and air tests (`grep -lE 'network|tunnel|eject|park|produc|air' crates/sim/tests/sim_*.rs`);
   - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- **Squash** S6b2's WIP and your work into one commit: `S6b2: vehicles drive clear of a Tunnel's exit (0459); the 0456 and 0457 marks; a Shroud cloud's edge`.
- Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- **Commit early:** once it is green, commit, and amend as you go. If the budget message comes before then, commit as WIP anyway.

## Running beside you
- **In the Director's gate,** stacked; your branch doesn't hold them:
  - a fix to the debug gate's spawn checks: `in_layer` (`sim/gate/debug.rs`) now sees a surfacing unit's reserved spot;
  - R9, one garrison holder: `defs/hold.rs`, `combat/occupants.rs`, `holding.rs`, the Bastion;
  - S6b1, attack speed and Mirage: `combat/attack_speed.rs`, `buffs.rs`, `orders/mirage.rs`.
- **GB** (the Field Engineer builds the Bunker and the First Aid Tent): the GDO's defs for those three, the client's GDO templates, the panel snapshot and the controls doc.

## Don't
- **S6b1's parts,** and R9's.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.

## Report
At most 6 lines:
- the golden: which change moved it, what changed at tick 416, and the decision;
- the Hornet's test;
- the Shroud cloud's edge: the fix and its test;
- the other goldens, and the `sc_ai` rows;
- anything left.
