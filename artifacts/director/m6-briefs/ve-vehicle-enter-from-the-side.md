# Task VE: a vehicle's Enter into a Tunnel from the side

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 45 tool calls, a hard limit.**

TE (the burrowed Transport's Enter, merged) found a likely bug while writing its tests:
- **What it saw:** a surfaced Subterranean Transport (72 × 48 su) that reached a Tunnel's Side A sideways got `SimEvent::EnterFailed` instead of going in. TE moved its test's layout to avoid it: the enemy Factory straight north of the Tunnel, not to its west.
- **The rule as built** (`crates/sim/src/sim/network/entries.rs`, `arrive_at_entry`): a unit goes in once it has walked into the entry path (`EntryPath::reached`), judged by its box as it lies, a vehicle's Silhouette turned with its facing. A walk that ends short of the path fails the Enter.
- **The suspicion:** a vehicle that drives along the Tunnel's face and stops at the entry path sideways has its box partly outside the path, so its walk ends short and the Enter fails. If so, this hits any vehicle that comes at Side A from the side, not only the Transport.

## Why
- **The design:** `factions/syndicate/tunnels.md > Tunnel Network > Walking in`, and the vehicles' movement rules in `systems/units.md` (which can turn in place, which can reverse).
- **As built:** `crates/sim/src/sim/network/entries.rs` and `crate::network`'s `EntryPath`; the Enter order's walk (`crates/sim/src/orders/enter.rs`, or wherever the walk's goal is set); the Transport's tests, `crates/sim/tests/transport/surfacing.rs`, and the network's entry tests.

## Goal
1. **Find out, by tests first:** an Enter into a Tunnel by Side A, approached:
   - head on;
   - from the side, driving along the Tunnel's face;
   - from behind the Tunnel, going round it.
   - Use a tracked vehicle (the Shadebringer, or the surfaced Transport), a wheeled one that can't turn in place (the Assault Bike), and an infantry unit as a check.
   - TE's west-side layout is one case: a Transport burrowed under an enemy Factory west of the Tunnel, surfacing on the way in.
2. **If an approach fails:** fix it so that each vehicle goes in, by its own movement rules.
   - For example, the walk's goal brings it into the entry path facing in, or it lines up in front of the path first.
   - A wheeled vehicle that can't turn in place loops round as it does for a Move.
   - Say what you chose, and why it is the simplest that works.
   - **If every approach works,** say so, and find what was different in TE's case.
3. **The hash:** if you add state, take the next tag above the highest in its namespace (`artifacts/director/hash-tags.md`, the rule since 2026-11-29), and name it in your report.

## Checks
- `cargo test -p sc_sim --lib`;
- the test programs with the network's, the Transport's and the vehicles' tests (`grep -lE 'network|transport|tunnel' crates/sim/tests/sim_*.rs`), and `cargo test -p sc_sim --test sim_game`;
- `cargo test --workspace --test sim_golden`: goldens with a vehicle going into a Tunnel may move. Re-bless only those the change explains, and say why each moved;
- `cargo test -p sc_ai`: if a row moves, say which and why;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- One commit: `VE: a vehicle goes into a Tunnel from any side`, or `VE: tests for a vehicle's Enter from every side` if nothing needed a fix. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit as each part goes green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **GO**, a glider's steering toward its target (the aircraft's code).
- **The Director's gate** on IA (the Cults' Inspire: `buffs.rs`, `combat/occupants.rs`).
Keep out of their files.

## Don't
- **As built:** the entry path's size, the descent of aircraft, and the pool buildings' entrances, unless the fix needs them. If it does, say so.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't leave cargo runs going when you report.

## Report
At most 6 lines:
- each approach and vehicle: entered or failed, before the fix;
- the cause and the fix, or why none was needed;
- the tests;
- the hash tag, and the goldens and `sc_ai` rows that moved, and why;
- anything left.
