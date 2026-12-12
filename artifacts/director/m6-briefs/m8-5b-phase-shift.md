# Task M8-5b: Anchored Teleport's second stage: Phase Shift, the teleport to the anchor (design changes 0567, 0573; a mechanic phase)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work": its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` (grep it if you must), the plans or other briefs. **This is a mechanic phase with one concern**: the teleport. Generic, driven by the anchor spell's data, tested with test defs; the Psion gets it in M8-7. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.** If the context message comes before the tests have run, hand off with everything written and the sim compiling: a finisher runs the tests and checks.

## Your first command
Your worktree starts at origin/master (M8-5a merged: the anchor's launch and flight). Seed your build cache, then build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a79a83588e555e661/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design
`systems/mechanics/anchored_teleport.md > Stage 2: teleport`, every bullet (available only while the anchor flies; pressed with no target click, the unit teleports at once to where the anchor is now, and the anchor is gone; the arrival as a Transport's: there if it can stand there, else the nearest free walkable spot, high ground and past walls included, no vision needed; a teleport isn't an order: the unit keeps its orders and carries them on from where it arrives; not while the unit can't act; a Transported caster can shift after it arrives while the anchor still flies; not Shift-queueable).

## As built
- **The anchor (M8-5a):** `crate::anchor::Anchor { from, to, launched, lands_at }` on `Object::anchor`; its position now `Anchor::at(tick)`; `Sim::anchor_of(id) -> Option<(Vec2, Anchor)>`; `SpellDef::Anchor` (`SpellKey::Anchor`); `Ability::PhaseAnchor { at }` through the gate (`sim/gate/orders.rs`, `Sim::check_anchor`) and `use_ability` (`sim/modes.rs`) to `Sim::launch_anchor` (`sim/anchor.rs`); `Sim::step_anchors` (the economy phase, after `step_disables`) fizzles anchors with `lands_at <= tick`, so a shift in the commands phase of tick `lands_at` still finds its anchor; the cooldown is spent at the launch. Its tests and test caster: `crates/sim/src/anchor/tests.rs`, `crates/sim/src/sim/anchor/tests.rs`.
- **The Transport's arrival** (`sim/transport.rs`): `Sim::arrival_spot` (the nearest spot where the unit fits, `nearest_spot` in `sim/holding/drops.rs` with `check_unit_fits_facing` in `sim/gate/debug.rs`) and how `step_transports` puts the unit there (its position, previous position, mover and spatial state): the model of a teleport.
- **Can act:** `crate::acts::can_act` (falling, a Transport's delay, stasis, disabled: none of them).
- **The Disable's leash:** `Sim::step_disables` (the economy phase) ends a Disable whose caster is past its leash (`disable::past_leash`).
- **Invariants:** `testing/invariants.rs`' `teleported()` lists the units that may move without a goal in a tick (a debug `SetPosition`, `SimEvent::Transported`).

## Goal
1. **The ability:** `Ability::PhaseShift` (no target): refused unless the unit can act and has an anchor in flight (`Reject::NoAnchor`, or what fits the code); at once in the commands phase; a Shift press casts at once as without Shift. No cost, no cooldown of its own.
2. **The teleport:** to the anchor's position at that tick, else (not walkable for it, a building, water, occupied) the nearest spot where it fits, through one arrival helper shared with the Transport's (`arrival_spot` refactored onto it, the Transport's behaviour unchanged: its tests and every golden as they were). Its position and previous position set (no slide drawn), its mover's path redone from there with its goal kept, its orders kept; the anchor cleared; `SimEvent::PhaseShifted { unit, from, to }` (or what fits the code).
3. **Meets:** a Disable whose caster shifts past its leash ends that tick, in `step_disables` (a test); a shifted unit is in `teleported()`.
4. **The client and the AI compile:** the event's viewer arm (`crates/game/src/viewer_events.rs`) and its row in `crates/game/src/viewer_events/tests/table.rs` (as `Transported`'s), the exhaustive match in `crates/sim/tests/robustness.rs`. The button and the drawing are M8-6's.

## Tests
Beside M8-5a's, with its test caster (give it the anchor spell if it lacks it):
- a shift mid-flight lands where the anchor is that tick (on the line at the elapsed share); onto high ground past a cliff; an anchor over a building or water: the nearest spot where it fits;
- the boundary: a shift at tick `lands_at` works; a tick later it's refused (the anchor fizzled); refused with none in flight;
- refused in stasis, disabled, in a Transport's delay; after the Transport's arrival, with the anchor still in flight, it works;
- orders go on: an attack-move goes on from where it arrives (its goal kept, a new path); the anchor gone, its event once, the cooldown still running;
- a caster that disabled a vehicle shifts past the leash: the Disable ends that tick (its `DisableEnded` with the leash's reason);
- the invariants checked over a tick with a shift (the movement checks don't fire);
- no golden moves.
- **The docs:** the module docs and `docs/architecture/combat.md`' "Anchored Teleport" entry: the second stage.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`. Not the seed sweep, `ai_games` or perf.

## Running beside you
- **The M9 phases** (the replay list and viewer: `crates/game/src/front_end*`, `crates/game/src/replay*`, `crates/game/src/lib.rs`' `AppConfig`). Keep out of those.

## Commit
One commit, `M8-5b: Anchored Teleport's second stage: Phase Shift, the teleport to the anchor (0567, 0573)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The Psion's def** (M8-7), **the client's button, hotkey and drawing** (M8-6), **new invariants** (MQ8a; only `teleported()`'s list here).
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the ability and its refusals; the arrival helper and the Transport's unchanged behaviour; the boundary tick; the leash and the invariants; the tests and checks; anything left. Then **Handoff**, at most 5 lines, for M8-6 (what the client reads and sends) and MQ8a (what an invariant should check).
