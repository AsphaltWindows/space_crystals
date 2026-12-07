# Task M5b-2: finish the Transport (design changes 0536, 0537, 0552): a bug, two tests to fix, the tests left, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments and budget apply. **Your budget is 55 tool calls, a hard limit.** Keep tool output short (head, grep, cut, `-q`).

## Your starting point
Your worktree starts at origin/master (743e9818). Bring in the work: `git merge --ff-only worktree-agent-a163c7564c02ed841` (one WIP commit, `5edd80a8`, on 743e9818): M5b, the Transport, a targeted unit cast that freezes its target and brings it to the caster. Its brief, for what it was to build and test: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m5b-transport.md`. The design: `factions/colonists/units/transporter.md > Transport`.

## What the WIP commit has (its author's report)
- `OnUnitEffect::Transport` (hash tag 1; `Mark` kept); `OnUnitDef::delay: u32` (ticks, 0 for `Mark`).
- `crates/sim/src/transport.rs`: `Transport { caster, arrives }` on `Object::transport` (a capability, tag 41, saved and hashed only while set); `in_delay(o)`; `takes(caster, target)` (refuses the caster, a unit already in a delay, a unit with a vehicle deploy under way; a Drone deploying into a Beacon is a structure at once). `Sim::transport_of(id)` for the client.
- `crates/sim/src/sim/transport.rs`: `Sim::freeze` at the cast (orders end, the mover stops, an attack sequence is cancelled unless in Cooldown or Reloading); held as a falling unit is (`Object::holds_orders`, `orders/run.rs`, `movement.rs`, `may_attack` in `combat/step.rs`, `check_ability` in `sim/gate/orders.rs`); arrivals collected in `step_falls`'s scan (`sim/holding/drops.rs`) and placed by `Sim::step_transports` (an aircraft beside the caster; a ground unit below it or at `nearest_spot`); `SimEvent::Transported { unit, caster }`; the caster's capability `forget` meant to free the unit in place.
- `Ruleset::check` refuses a delay of 0. Docs: `docs/architecture/combat.md` > "The Transport".
- **Tests** `crates/sim/src/sim/transport/tests.rs` (a Hornet `TestDef` caster on the Transporter's numbers): 6 pass, 2 fail.

## Goal
1. **The bug:** `the_caster_gone…` fails at about line 182: after `DebugCommand::Remove` of the caster, `Sim::transport_of(DRONE)` is still set. The design: the caster destroyed during the delay, the transport fails and the unit stays where it is, unfrozen and idle. Make every way a caster leaves the game free its transported units, without scanning every object on each removal (a check of the caster in the arrivals' scan each tick is enough: a one-tick lag is invisible). Death, `Remove`, and anything else that takes an object out of the game.
2. **The test** `queued_transports…`: its energy is too low for its second step. Set it up so that it tests 0537's Verification (`artifacts/designer/changes/0537-transport-shift-queueable.md`): Move, Transport A, Transport B, Move, both paid at their turns, the caster flying on at once; and, separately, a step skipped for too little energy at its turn, with the next step running; a target dead before its turn, skipped.
3. **The tests left** (beside the others): a caster over a cliff, the unit put at the nearest walkable spot; a ground unit into a crowded spot, put at the nearest free one; a frozen unit damaged and killed (the transport ends); 0552's (`artifacts/designer/changes/0552-stasis-transport-edge-cases.md`, items 5 and 6): a unit converting when transported finishes its conversion, and a weapon reloading at the cast fires at once on arrival if its reload ran out meanwhile; a Drone that has started deploying refused; `Ruleset::check`'s refusal of a delay of 0.
4. **The invariants:** run `t.check_invariants(true)` (or the scenario tests' equivalent) through an arrival; if an invariant flags the arrival's jump, teach the invariant about it (`crates/sim/src/testing/invariants*`), don't weaken it otherwise.
5. **Not to handle:** an aircraft on an Airfield slot transported: no Colonists unit lands on an Airfield, so a game can't reach it; leave it.
6. **The commit:** amend into one commit named `M5b: the Transport (0536, 0537, 0552)`, with a body of a few lines, ending with:
   Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
   Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Checks
- **While you work:** `cargo test -p sc_sim --lib -- transport` and `cargo test -p sc_sim --lib -- cast_on`.
- **At the end, once each** (start them by about 42 of your calls): `cargo test --workspace --no-fail-fast` to the end (no golden may move: one that does is a finding, report it, don't re-bless); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`. One cargo command at a time. Not the seed sweep or the perf A/Bs.

## Running beside you
- **E3** (the Heavy Portal) adds a Colonists structure and the Bio Portal's upgrade: `crates/sim/src/defs/colonists/`, `kind_registry!`, the client's `kinds/`, `templates/`, `hud/info_panel.rs`, the panel snapshot. Keep out of those.

## Don't
- Change no rule or number of the design; re-bless no golden.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 7 lines: the bug and its fix; the two tests; the tests added; the invariants; the checks; anything left; the handoff for the Transporter's phase (E8) if it changed.
