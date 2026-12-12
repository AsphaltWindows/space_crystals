# Task M8-5a: Anchored Teleport's first stage: a launched anchor in flight (design changes 0567, 0573; a mechanic phase)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. Then the M8 plan, `/home/iv/dev/space_crystals/artifacts/director/m8-plan.md`: section 2.4 and section 6 (items 6, 8). Don't read `ARCHITECTURE.md` whole (grep it) or other briefs. **This is a mechanic phase with one concern**: the launch and the flight; the teleport (Phase Shift) is M8-5b's. Generic, driven by def data, tested with a test def; the Psion gets it in M8-7. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.**

## Your first command
Your worktree starts at origin/master (M8-4b2 merged: what a Disable pauses). Seed your build cache, then build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a325e5a723822f9db/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design
- `systems/mechanics/anchored_teleport.md`: the intro, **Stage 1: launch** (all), and in Stage 2 the bullets **Not used before the flight ends** (it fizzles), **The caster dies during the flight** (it vanishes at once) and **The caster is moved during the flight** (it flies on unchanged); **Neither stage is Shift-queueable**.
- `factions/colonists/units/psion.md`, its placeholder line for Phase Anchor (16 SU a tick; MaxDistance 8 grid units, 512 SU, a full flight 32 ticks; cooldown 240 ticks; no energy).

## As built
- **Spells and cooldowns:** `defs/spells.rs` (`SpellDef::{OnUnit, OnSelf, ...}`, `SpellKey` with its hash sub-tags, `SpellDef::cooldown`, `CastCost::Free`, `SpellDef::is_free`); `crate::ability_cooldown` (`ready` at the gate, `start` at the cast); the self-cast's whole path as the model of an instant cast at once in the commands phase: `Ability::CastSelf`, `sim/cast_self.rs`, its hook in `sim/gate/orders.rs`, its cast in `use_ability` (`sim/modes.rs`).
- **Can act:** `crate::acts::can_act` (falling, a Transport's delay, stasis, disabled: none of them); `crate::acts::held` (stasis or disabled: a process's progress holds).
- **The removal path** (`sim/removal.rs`, `forget_references`: how a capability forgets a removed object); **capability tags** (`sim/capabilities.rs`: the next free number, 46 if none was taken since).

## Goal
1. **The data:** an anchor spell (`SpellDef::Anchor(AnchorDef { speed, max_distance, cooldown, cost })` or what fits the code), its `SpellKey` variant and cooldown arm; `Ruleset::check`: speed and max distance above 0, a free cast with a cooldown above 0; exported as data and checked (the checklist).
2. **The state:** `Object::anchor: Option<Anchor>` on the caster (from, to clamped to the max distance along the line, launched, lands at), its position at a tick derived (a lerp by elapsed ticks, deterministic integer or fixed-step arithmetic as the sim's other motion); saved and hashed only while set (a new tag), so no golden moves. One anchor per unit: a launch while one flies is refused (its cooldown would refuse it anyway; say which refusal comes first).
3. **The launch:** `Ability::PhaseAnchor { at }` (a point): refused unless the unit can act, has the spell and its cooldown is ready; at once in the commands phase, the caster's orders kept, a full-turn cast arc; its cooldown starts; `SimEvent::AnchorLaunched`. A Shift press casts at once as without Shift (as `CastSelf`; no order kind carries it).
4. **The flight's end:** at `lands_at` the anchor fizzles (cleared, `SimEvent::AnchorFizzled`), the cooldown staying spent. Its caster removed: the anchor goes with it at once (it is the caster's state). Its caster Transported: it flies on unchanged.
5. **A reader** for the client: `Sim::anchor_of(id)` (where it is now, where it lands, when). The client and the AI compile (a stub only where an exhaustive match forces it; the button and the drawing are M8-6's).

## Tests
Beside the mechanic, with a test caster def:
- a launch toward a point within range lands there after distance / speed ticks; toward a point past the max distance, clamped to it along the line (512 SU, 32 ticks with the Psion's numbers); the anchor's position mid-flight is on the line at the elapsed share;
- it fizzles at its end with its event, the cooldown still running; a second launch is refused while one flies and while cooling down;
- refused in stasis, disabled, in a Transport's delay; the caster's orders (a move) go on after a launch;
- the caster removed mid-flight: the anchor is gone that tick; the caster Transported mid-flight: the anchor flies on unchanged;
- the save round trip mid-flight; no golden moves.
- **The docs:** a module doc for the new module; an "Anchored Teleport" entry in `docs/architecture/combat.md` (or where casts are described: grep `Casts on itself`).

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals data::` and the tuning test program. Not the seed sweep, `ai_games` or perf.

## Running beside you
- **The M9 phases** (replays and menus: `crates/game/src/front_end*`, `crates/game/src/replay*`, `crates/sim/src/replay.rs`). Keep out of those.

## Commit
One commit, `M8-5a: Anchored Teleport's first stage: a launched anchor in flight (0567, 0573)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Phase Shift** (the teleport, the arrival, invariants): M8-5b's.
- **The Psion's def:** give it nothing yet (M8-7).
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the data, its `SpellKey` and check; the state, its tag and its arithmetic; the launch and its refusals; the fizzle, the caster's removal and Transport; the tests and checks; anything left. Then **Handoff**, at most 5 lines, for M8-5b (where the anchor's current position is read; how a shift should clear it) and M8-6 (what the client reads).
