# Task M8-4a: Disable's core: the state, the cast, one "can act" predicate, a held body (design changes 0567, 0572; a mechanic phase)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. Then the M8 plan, `/home/iv/dev/space_crystals/artifacts/director/m8-plan.md`: the adoption note, sections 1 (the "Shut-down-but-damageable" row), 2.3 and 6 (items 3 to 5, 8). Don't read `ARCHITECTURE.md` whole (grep it) or other briefs. **This is a mechanic phase**: generic, driven by def data, tested with a test def; the Psion gets it in M8-7. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step**, not after many. **Your context is limited**: when it nears its end the Director asks you to commit WIP; build and test as you go so what you commit compiles.

## Your first command
Your worktree starts at origin/master (M8-2 merged). Bring in M8-3 (a self-cast stasis on its own cooldown, one commit; the Director is gating it now: if the gate finds something, he tells you), seed your build cache from its worktree, then build, in the background:
`git cherry-pick 819ee859 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a849c034e1625ebd0/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design
- `systems/mechanics/disable.md > Rules` (all of it) and `factions/colonists/units/psion.md > Disable` with its placeholder line (cast range 5 GU, 80 frames, leash 8 GU edge to edge, cooldown 320 frames, no energy).
- **0572** (`artifacts/designer/changes/0572-a-disabled-vehicle-cant-be-pushed.md`): a disabled vehicle is **held**, an obstacle that doesn't yield, as a unit in stasis.
- **Not Shift-queueable** (the M8 plan's adoption note, item 2). Otherwise Disable is cast as the Stasis Shield is (out of range it is an order: approach, cast, stand). Today every targeted unit cast may be Shift-queued: the client sends a Shift-click as a `Command::Order` with `OrderKind::CastOn` and `queue: true` (its command table marks each `.queues()`).

## As built
- **Targeted unit casts:** `SpellDef::OnUnit(OnUnitDef)`, `OnUnitEffect` (Mark, Transport, Overcharge, Stasis), `CastTargets` (Own, Any), `sim/cast_on.rs` (`check_cast_on`, `may_cast_on`, `cast_on`, `step_casts`); M8-2's cooldowns (`CastCost::Free`, `OnUnitDef::cooldown`, `ability_cooldown::{ready,start}`).
- **The six "can't act" sites:** `orders.rs:254` (`holds_orders`), `orders/run.rs:62`, `movement.rs:233`, `movement/air.rs:90`, `combat/step.rs:111`, `sim/gate/orders.rs:613` (each a hand-written mix of `paradrop::falling`, `transport::in_delay`, `stasis::holds`).
- **A unit stopped dead:** `Sim::freeze` (`sim/transport.rs:24`: stops the mover, momentum 0, abandons the attack but keeps Cooldown and Reload).
- **Stasis's held body:** `movement::scratch::body_of`, `movement::yielding::can_yield` (no push, no sidestep, not crushable). `crate::stasis`' module docs map every stasis hook; read the "Frozen in place" and "Nothing moves it" bullets only.
- **Unit bases:** `defs::units::bases::UnitBase` (`WheeledVehicle`, `TrackedVehicle`, `DrillUnit`, `HoverVehicle`, `Mech`, ...); underground: `crate::underground`.
- **Self-casts (M8-3):** `SpellDef::OnSelf`, `Ability::CastSelf`, `sim/cast_self.rs`; `SpellDef::is_free` covers both kinds for `Ruleset::check`.
- **Hash tags:** `sim/capabilities.rs` (`tagged`; the test there demands the next free number: 45 if none was taken since).

## Goal
1. **The data:** `OnUnitEffect::Disable`; the target filter, generic: enemy units only (`CastTargets::Enemy`, new) of listed unit bases (a field on `OnUnitDef`, empty meaning any; every existing literal updated); a leash in grid units (an optional field on `OnUnitDef`, edge to edge); whether it may be Shift-queued (a `bool` on `OnUnitDef`: true for the three existing casts, so nothing changes, false for a Disable), the gate refusing a queued `OrderKind::CastOn` of one that may not (the client's Shift-click is M8-6a's). `Ruleset::check`: a Disable has a time above 0 and a leash longer than its range; and, missing today, a type has at most one cast of each effect, `OnUnit` and `OnSelf` alike (the spells' docs say so; nothing checks it). Exported as data and checked (the checklist).
2. **The state:** `Object::disabled: Option<Disabled { caster: ObjectId, until: Tick }>` in a new module `crate::disable` (never "tether" in names: `crate::tether` is the Drone Operator's), saved and hashed only while set (a new tag), so no golden moves.
3. **The cast** (`Sim::disable` or in `cast_on`'s effect match): refused, nothing spent, for a building, an own unit, a unit of an unlisted base, a DrillUnit underground, one already disabled (a new `Reject`), one in stasis (existing). At the cast the target stops dead where it is (as `Sim::freeze` does, its attack abandoned, Cooldown and Reload kept), **its orders kept**; its `until` is the cast's tick plus the time; an event `SimEvent::Disabled`; the caster's cooldown starts (M8-2's path).
4. **One predicate**, `can_act(o)` (falling, a Transport's delay, stasis, disabled: none of them), used at the six sites, replacing each hand-written mix where its meaning is the same; keep `stasis::untouched` apart (a disabled unit is damaged, buffed, cast on). Where a site's mix differs (`movement.rs:233` has no stasis; `combat/step.rs:111` no stasis or falling), say why in your report rather than force it. `holds_orders` learns `disabled`: orders given meanwhile are held, and its own resume after. A press of an ability on it is refused (a new `Reject`, or the existing one if it fits).
5. **Held (0572):** its body doesn't yield while disabled, as stasis's (`body_of`, `can_yield`); its turret doesn't turn (find where turrets slew: if phase 5e's skip already covers it, a test shows it).
6. **The end, minimal:** released at `until` (the tick after its last), its orders resuming. The leash, the caster's death, stasis ending it, the removal path and the paused processes are **M8-4b's**; leave no marker for them in the code: write the end step so the other reasons slot in beside `until`.
7. **The client and the AI** compile (a stub where an exhaustive match on `OnUnitEffect`, `Reject` or `SimEvent` forces it; the look and the button are M8-6's).

## Tests
Beside the mechanic, with a test caster def (an `OnUnit` Disable, free, on its own cooldown) and existing vehicle defs:
- a tank moving and firing is disabled: it stops dead at once, fires and moves at nothing, its turret doesn't turn, for exactly the time; it still takes damage;
- infantry, an aircraft, a building, an own vehicle, an underground DrillUnit: refused, nothing spent, no cooldown started; a DrillUnit on the surface is taken;
- a second Disable on it is refused; a target in stasis is refused; a Shift-queued Disable is refused;
- its orders (a move) resume after; an order given meanwhile is held and runs after; an ability pressed on it is refused;
- units sent through it path around it and it doesn't budge (0572's Verification);
- the save round trip while disabled; the caster's cooldown runs and refuses a recast;
- no golden moves.
- **The docs:** `docs/architecture/combat.md` (a Disable entry beside Stasis's), `crate::disable`'s module docs (cite the design, don't quote it).

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals data::` and the tuning test program. Not the seed sweep, `ai_games` or perf.

## Running beside you
- **M9-U1, then M9-C1** (the menus: `crates/game/src/front_end*`), and M9-S1's setup roll (`crates/sim/src/scenario/`, being merged). Keep out of those.

## Commit
One commit, `M8-4a: Disable's core: the state, the cast, one can-act predicate, a held body (0567, 0572)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The Psion's def:** give it nothing yet (M8-7).
- **M8-4b's part:** the leash, the other ends, the paused processes (0571), the removal path, invariants.
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset --hard`, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the data and its check; the state and its tag; the cast and its refusals; `can_act` at each of the six sites (replaced, or kept and why); held and the turret; the end; the tests and checks; anything left. Then **Handoff**, at most 6 lines, for M8-4b (where the end step is, how the other reasons slot in) and M8-6 (the event, the `Reject`s, what the client reads).
