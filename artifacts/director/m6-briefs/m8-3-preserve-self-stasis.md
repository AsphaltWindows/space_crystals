# Task M8-3: a self-cast stasis on its own cooldown (the Psion's Preserve; design change 0567; a mechanic phase)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. Then the M8 plan, `/home/iv/dev/space_crystals/artifacts/director/m8-plan.md`: the adoption note, sections 2.2 and 6, and M8-3 in 3. Don't read `ARCHITECTURE.md` whole (grep it) or other briefs. **This is a mechanic phase**: generic, driven by def data, tested with a test def; the Psion gets it in M8-7. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A5 | head -40`). Start no timers or sleeps of your own. **Compile after each step**, not after many.

## Your first command
Bring in M8-2 (ability cooldowns; the Director is gating it now: if the gate finds something, he tells you), seed your build cache, then build, in the background:
`git merge --ff-only worktree-agent-aa078761067cb2a1e && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a442fd70ba58a3e02/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design
- `factions/colonists/units/psion.md > Preserve` and its placeholder line (D: 48 frames of stasis, cooldown 480 frames): the unit puts **itself** in stasis, the same stasis as the Shield Battery's Stasis Shield; instant, no target; **no early release**.
- `systems/mechanics/stasis.md` (the mechanic, as built in M7) and `systems/mechanics/ability_cooldowns.md`.
- **Not Shift-queueable** (the M8 plan's adoption note, item 2).
- **Preserve's own cooldown pauses in its own stasis** (design change `artifacts/designer/changes/0573-psion-anchor-edge-cases-and-preserve-cooldown.md`, answering Q0247: no exception), so it is ready again `cooldown + time` after the cast (33 s with the placeholders). M8-2's step already gives this.

## As built
- **Stasis:** `crate::stasis` and `sim/stasis.rs` (`Sim::stasis(target, time)`, `stasis::takes`, `stasis::holds`, `stasis::untouched`, the pause points); the Stasis Shield's cast is a targeted unit cast (`sim/cast_on.rs`).
- **Cooldowns (M8-2):** `crate::ability_cooldown` (`ready`, `start`, `step`, which skips a unit in stasis), `SpellKey` from `SpellDef::key()` with `SpellDef::cooldown()`, `CastCost::Free` (needs a cooldown above 0: `Ruleset::check`), `Sim::ability_cooldown`. Its handoff: a spell kind that isn't `OnUnit` needs a `SpellKey` variant (its own hash sub-tag) and arms in `key()` and `cooldown()`; its cast path calls `ability_cooldown::ready(o, key)?` at the gate and `start` only once the cast happens.
- **Instant casts:** check whether the code already has an instant (no target) cast archetype, and build on it if it fits, rather than a parallel one; else a new archetype (the plan: `SpellDef::OnSelf`, `Ability::CastSelf { spell }`), generic, with stasis its first effect.
- **The frozen invariant X1** (`crates/sim/src/testing/invariants/frozen.rs`) bounds a stasis by the longest Stasis Shield's time.

## Goal
1. **A self-cast** archetype or effect: def data (the effect, its time, the cost `Free`, the cooldown), exported as data and checked (the checklist).
2. **The cast:** refused unless the unit can act and its cooldown is ready (`Reject::CoolingDown`); cast at once in the commands phase; the unit is put in stasis for its time, with no early release; its orders are kept and resume after (as a Stasis Shield's target's are); its cooldown starts at the cast.
3. **Not Shift-queueable:** a Shift-queued use is refused (or never becomes an order step).
4. **X1's bound** becomes the longest stasis of every source.
5. **The client** compiles (a stub mapping only where an exhaustive match forces it; the button is M8-6a's).

## Tests
Beside the mechanic, with a test def:
- cast at t: in stasis from t for exactly its time; an attack on it does nothing; released on time, its orders resume;
- refused while cooling down; ready again at t + cooldown + time;
- cast by a unit with no energy pool, spending nothing;
- a Shift-queued use is refused;
- the save round trip with it in stasis and cooling down; no golden moves;
- X1 passes with a self-stasis longer than any Stasis Shield's (a test def's).
- **The docs:** `docs/architecture/combat.md` (or where casts are described) and the stasis module's docs: the new source.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations` (cite, don't quote); `cargo test -p space_crystals data::` and the tuning test program. Not the seed sweep, `ai_games` or perf.

## Running beside you
- **M9-S1** (the setup roll): `crates/sim/src/scenario/`; **M9-U1** after it (the client's menus: `crates/game/src/front_end*`). Keep out of those.

## Commit
One commit, `M8-3: a self-cast stasis on its own cooldown (the Psion's Preserve; 0567)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The Psion's def:** give it nothing yet (M8-7).
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset --hard`, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the archetype (new or built on what), its data and `SpellKey`; the cast and its refusals; queueing; X1; the tests and checks; anything left. Then **Handoff**, at most 6 lines, for M8-4a (Disable) and M8-7 (the Psion's abilities).
