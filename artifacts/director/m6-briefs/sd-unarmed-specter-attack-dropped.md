# Task SD: an unarmed Specter's Attack with no Tier 3 Tunnel is taken, then dropped (design change 0514)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 40 tool calls, a hard limit.**

Design change 0514 (`artifacts/designer/changes/0514-unarmed-specter-no-tunnel-taken-then-dropped.md`, answering Q0225; it voids 0513) covers an unarmed Specter with no Tier 3 Tunnel to re-arm in:
- **Taken:** its Attack or Attack Ground is taken like any order. A plain one replaces its orders, and a Shift-queued one is added.
- **Dropped:** when its turn comes, the order is dropped, with the no-ammo feedback at that moment, and the Specter goes on to its next order. With nothing queued, it circles where it is.

## Why
- **The design:** `factions/syndicate/units/specter.md > Attack`, the bullet "With no Tier 3 Tunnel".
- **As built (SU, merged):**
  - `Sim::takes_attack_for_ammo` (`crates/sim/src/sim/aircraft.rs`) is true for an aircraft that is armed, or that re-arms in its network with a Tier 3 Tunnel.
  - **The gate** (`crates/sim/src/sim/gate/orders.rs`, `armed_among`) refuses an Attack or Attack Ground that no unit can take by that rule, with `Reject::OutOfAmmo`. The per-unit check, `vehicle_deploy::can_take`, uses the same rule.
  - **A queued one** reached with no Tunnel is dropped when its turn comes (`SimEvent::OrderDropped`).
  - **The client:** `Modes::of` (`crates/game/src/command_ui/interface/conditions/modes.rs`) greys A and D by the same rule, with the text `OUT_OF_AMMO_TEXT`.
  - **Its tests:** `crates/sim/tests/air_doors/specter.rs` (the no-Tier-3 test checks that both are refused) and `crates/sim/src/sim/aircraft/tests.rs`.

## Goal
1. **The gate takes the order:** an unarmed aircraft that re-arms in its network (the Specter) takes an Attack or Attack Ground whether or not it has a Tier 3 Tunnel.
   - Aircraft that re-arm at an Airfield (the Hornet, the Dragonfly) keep the refusal, by their docs. Tell them apart by how they re-arm, not by kind, if the code allows.
2. **The order's turn:** when the order starts and the Specter is unarmed with no Tier 3 Tunnel to re-arm in:
   - it is dropped, with the no-ammo feedback at that moment;
   - the Specter goes on to its next queued order, and with nothing queued it circles where it is (the Glider's idle);
   - find how the client shows a dropped order, and give this drop the no-ammo reason, so that the player sees "Out of ammo".
   - **With a Tier 3 Tunnel** when its turn comes: as SU built, it flies home to re-arm, and going in wipes its orders. **Armed:** as before.
3. **The client:**
   - an unarmed Specter's A and D are live whether or not it has a Tier 3 Tunnel, since the gate takes the order;
   - the Hornet's stay greyed (`a_hornet_out_of_ammo_has_no_attack`).
   - **Write the client test SU left:** with a real `Sim` (`ScenarioBuilder`, as `field_of` in `crates/game/src/command_ui/interface/tests/airfield.rs`; `crates/sim/tests/air_doors/specter.rs` shows how to unarm one), an unarmed Specter has A and D live, with a Tier 3 Tunnel and without one.
4. **Tests,** by 0514's Verification:
   - **plain order:** with no Tier 3 Tunnel, an unarmed, moving Specter given an Attack stops its move, the no-ammo feedback comes, and it circles;
   - **queued:** an Attack Shift-queued behind a Move. It finishes the Move, then drops the Attack, with the feedback;
   - update SU's no-Tier-3 test, which checks for the refusal.
- **The hash:** likely nothing new. If you add state, take the next tag above the highest in its namespace (`artifacts/director/hash-tags.md`, the rule since 2026-11-29), and name it in your report.

## Checks
- `cargo test -p sc_sim --lib`, `cargo test -p sc_sim --test sim_air` and `cargo test -p sc_sim --test sim_game`;
- `cargo test --workspace --test sim_golden`: if `syndicate_specter` moves, say why, and re-bless it only if the change explains it;
- `cargo test -p sc_ai`: if a row moves, say which and why;
- the client: `cargo test -p space_crystals --lib airfield`, and the `game` target's tests of the feedback if you touch it;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- One commit: `SD: an unarmed Specter's Attack with no Tier 3 Tunnel is taken, then dropped (0514)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit as each part goes green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **GO**, a glider's steering toward its target: `crates/sim/src/movement/glider.rs` and its tests, three goldens with air strikes (`cults_air`, `gdo_defense`, `syndicate_air`), and the ignored `a_target_inside_its_turning_circle_is_bombed` in `crates/sim/tests/air_doors/specter.rs`. Keep out of them; in `specter.rs`, edit only the tests your goal names. If your change moves one of those three goldens, say so rather than re-blessing it.
- **The Director's gate** on VE (a vehicle's Enter into a Tunnel: `crates/sim/src/sim/network/entries.rs`).

## Don't
- **As built:** the re-arm with a Tier 3 Tunnel, the eject with no Vault, and the Out of ammo rule after a bomb.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't kill processes, and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the gate and the order's turn, as built;
- how the drop's feedback reaches the player;
- the client and its test;
- the tests;
- the goldens and `sc_ai` rows that moved, and why;
- anything left.
